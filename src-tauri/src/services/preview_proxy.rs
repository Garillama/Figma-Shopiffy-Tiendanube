//! Proxy HTTP local para la vista previa de Shopify.
//!
//! `shopify theme dev` responde con `X-Frame-Options: DENY`, por lo que el
//! WebView no permite embeberlo en un iframe. Este proxy reenvía las peticiones
//! al servidor local de Shopify y elimina únicamente las cabeceras que impiden
//! el framing, manteniendo el resto del contenido intacto.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use reqwest::blocking::Client;
use reqwest::header::HeaderMap;
use reqwest::Method;

use crate::error::AppError;

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

pub fn is_blocked_response_header(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "x-frame-options"
            | "content-security-policy"
            | "content-security-policy-report-only"
            | "content-length"
            | "transfer-encoding"
            | "connection"
            | "keep-alive"
    )
}

fn read_request(
    stream: &mut TcpStream,
) -> std::io::Result<Option<(String, String, Vec<(String, String)>, Vec<u8>)>> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    let header_end = loop {
        let n = stream.read(&mut tmp)?;
        if n == 0 {
            return Ok(None);
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = find_header_end(&buf) {
            break pos + 4;
        }
        if buf.len() > 64 * 1024 {
            return Ok(None);
        }
    };
    let head = String::from_utf8_lossy(&buf[..header_end - 4]);
    let mut lines = head.split("\r\n");
    let first = lines.next().unwrap_or("");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("GET").to_string();
    let target = parts.next().unwrap_or("/").to_string();
    let mut headers = Vec::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    let content_length = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body = buf[header_end..].to_vec();
    while body.len() < content_length {
        let n = stream.read(&mut tmp)?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&tmp[..n]);
    }
    body.truncate(content_length);
    Ok(Some((method, target, headers, body)))
}

fn proxy_target(path: &str, proxy_base: &str) -> String {
    if path.starts_with("http://") || path.starts_with("https://") {
        let rest = path.splitn(2, "://").nth(1).unwrap_or("");
        match rest.find('/') {
            Some(index) => rest[index..].to_string(),
            None => "/".to_string(),
        }
    } else if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    }
}

fn send_text(stream: &mut TcpStream, status: &str, body: &str) {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

fn handle_connection(mut stream: TcpStream, client: Client, upstream_port: u16) {
    let Ok(Some((method, target, headers, body))) = read_request(&mut stream) else {
        send_text(&mut stream, "400 Bad Request", "Solicitud inválida");
        return;
    };
    let Ok(reqwest_method) = Method::from_bytes(method.as_bytes()) else {
        send_text(&mut stream, "405 Method Not Allowed", "Método no soportado");
        return;
    };
    let upstream_url = format!(
        "http://127.0.0.1:{upstream_port}{}",
        proxy_target(&target, "")
    );
    let mut request = client.request(reqwest_method.clone(), &upstream_url);
    for (key, value) in &headers {
        let lower = key.to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "host"
                | "connection"
                | "content-length"
                | "accept-encoding"
                | "sec-fetch-site"
                | "origin"
                | "referer"
        ) {
            continue;
        }
        request = request.header(key, value);
    }
    if !body.is_empty() && reqwest_method != Method::HEAD {
        request = request.body(body);
    }
    let response = match request.send() {
        Ok(response) => response,
        Err(_) => {
            send_text(
                &mut stream,
                "502 Bad Gateway",
                "No se pudo conectar con el servidor local de Shopify.",
            );
            return;
        }
    };
    let status = response.status();
    let mut header_lines = String::new();
    let mut headers_copy: HeaderMap = HeaderMap::new();
    for (name, value) in response.headers() {
        let name_str = name.as_str().to_ascii_lowercase();
        if is_blocked_response_header(&name_str) {
            continue;
        }
        if name_str == "location" {
            if let Ok(text) = value.to_str() {
                let upstream_prefix = format!("http://127.0.0.1:{upstream_port}");
                let rewritten = text.replace(&upstream_prefix, "");
                headers_copy.insert(name.clone(), rewritten.parse().unwrap_or(value.clone()));
                continue;
            }
        }
        headers_copy.append(name.clone(), value.clone());
    }
    for (name, value) in &headers_copy {
        if let Ok(text) = value.to_str() {
            header_lines.push_str(&format!(
                "{}: {}\r\n",
                name.as_str(),
                text.replace(['\r', '\n'], " ")
            ));
        }
    }
    let response_body = if reqwest_method == Method::HEAD {
        Vec::new()
    } else {
        response.bytes().map(|b| b.to_vec()).unwrap_or_default()
    };
    let head = format!(
        "HTTP/1.1 {} {}\r\n{}Content-Length: {}\r\nConnection: close\r\n\r\n",
        status.as_u16(),
        status.canonical_reason().unwrap_or("OK"),
        header_lines,
        response_body.len()
    );
    if stream.write_all(head.as_bytes()).is_ok() {
        if reqwest_method != Method::HEAD {
            let _ = stream.write_all(&response_body);
        }
        let _ = stream.flush();
    }
}

/// Inicia el proxy local y devuelve `(puerto, bandera_de_apagado)`.
pub fn start_preview_proxy(upstream_port: u16) -> Result<(u16, Arc<AtomicBool>), AppError> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|_| {
        AppError::preview_start_failed("No se pudo abrir el proxy local de vista previa.")
    })?;
    let port = listener
        .local_addr()
        .map_err(|_| {
            AppError::preview_start_failed("No se pudo obtener el puerto del proxy local.")
        })?
        .port();
    listener.set_nonblocking(true).map_err(|_| {
        AppError::preview_start_failed("No se pudo configurar el proxy local de vista previa.")
    })?;
    let shutdown = Arc::new(AtomicBool::new(false));
    let flag = shutdown.clone();
    thread::spawn(move || {
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(30))
            .build()
            .ok();
        while !flag.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _)) => {
                    if let Some(client) = client.clone() {
                        thread::spawn(move || handle_connection(stream, client, upstream_port));
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(20));
                }
                Err(_) => break,
            }
        }
    });
    Ok((port, shutdown))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn blocks_only_framing_and_transport_headers() {
        assert!(is_blocked_response_header("X-Frame-Options"));
        assert!(is_blocked_response_header("content-security-policy"));
        assert!(is_blocked_response_header("Content-Length"));
        assert!(!is_blocked_response_header("Content-Type"));
        assert!(!is_blocked_response_header("Set-Cookie"));
    }

    #[test]
    fn proxy_strips_x_frame_options_and_cross_site_headers() {
        let upstream = TcpListener::bind("127.0.0.1:0").unwrap();
        let upstream_port = upstream.local_addr().unwrap().port();
        let captured = Arc::new(Mutex::new(String::new()));
        let captured_clone = captured.clone();
        thread::spawn(move || {
            if let Ok((mut stream, _)) = upstream.accept() {
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                *captured_clone.lock().unwrap() = String::from_utf8_lossy(&buf[..n]).to_string();
                let body = b"hola tienda";
                let response = format!(
                    "HTTP/1.1 200 OK\r\nX-Frame-Options: DENY\r\nContent-Security-Policy: frame-ancestors 'none'\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.write_all(body);
                let _ = stream.flush();
            }
        });
        let (proxy_port, shutdown) = start_preview_proxy(upstream_port).unwrap();
        let mut stream = TcpStream::connect(("127.0.0.1", proxy_port)).unwrap();
        stream
            .write_all(
                b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nSec-Fetch-Site: cross-site\r\nOrigin: http://localhost:1421\r\nReferer: http://localhost:1421/\r\nConnection: close\r\n\r\n",
            )
            .unwrap();
        let mut raw = Vec::new();
        stream.read_to_end(&mut raw).unwrap();
        shutdown.store(true, Ordering::Relaxed);
        let text = String::from_utf8_lossy(&raw);
        assert!(text.starts_with("HTTP/1.1 200 OK"), "{text}");
        assert!(!text.to_ascii_lowercase().contains("x-frame-options"));
        assert!(!text.to_ascii_lowercase().contains("frame-ancestors"));
        assert!(text.ends_with("hola tienda"), "{text}");
        let upstream_request = captured.lock().unwrap().to_ascii_lowercase();
        assert!(!upstream_request.contains("sec-fetch-site"));
        assert!(!upstream_request.contains("origin:"));
        assert!(!upstream_request.contains("referer:"));
    }
}
