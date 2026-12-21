//! Vista previa real de Shopify mediante `shopify theme dev`.
//!
//! Lanza un proceso hijo local (sin shell), guarda su log temporal y expone el
//! estado del servidor local para embeberlo en un iframe.

use std::fs::{self, File};
use std::io::Read;
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::{SecondsFormat, Utc};
use serde::{Deserialize, Serialize};

use crate::db::preview_repo::{self, PreviewSettingsRecord};
use crate::db::projects_repo::{self, Platform, ProjectDto};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::preview_proxy;

const DEFAULT_PORT: u16 = 9292;
const MIN_PORT: u16 = 1024;
const MAX_PORT: u16 = 65535;

struct PreviewProcess {
    child: Child,
    project_id: String,
    store: String,
    theme_id: Option<String>,
    port: u16,
    proxy_port: u16,
    proxy_shutdown: Arc<AtomicBool>,
    log_path: PathBuf,
}

#[derive(Default)]
pub struct PreviewManager {
    inner: Mutex<Option<PreviewProcess>>,
}

impl Drop for PreviewManager {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.inner.lock() {
            if let Some(mut process) = guard.take() {
                process.proxy_shutdown.store(true, Ordering::Relaxed);
                let _ = process.child.kill();
                let _ = process.child.wait();
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StorefrontPreviewStateDto {
    pub project_id: String,
    pub store: Option<String>,
    pub theme_id: Option<String>,
    pub port: u16,
    pub running: bool,
    pub ready: bool,
    pub url: Option<String>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartStorefrontPreviewInput {
    pub project_id: String,
    pub store: String,
    pub theme_id: Option<String>,
    pub port: Option<u16>,
}

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn load_project(db: &AppDatabase, project_id: &str) -> Result<ProjectDto, AppError> {
    db.with_conn(|conn| projects_repo::find_by_id(conn, project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))
}

fn require_shopify(project: &ProjectDto) -> Result<(), AppError> {
    if project.platform != Platform::Shopify {
        return Err(AppError::validation(
            "La vista previa real con Shopify CLI solo aplica a proyectos Shopify.",
        ));
    }
    if !Path::new(&project.theme_path).is_dir() {
        return Err(AppError::folder_not_found(
            "La carpeta del tema ya no existe en esa ubicación.",
        ));
    }
    Ok(())
}

pub fn resolve_shopify_cli_from(
    env_value: Option<&str>,
    find_on_path: impl Fn(&str) -> Option<PathBuf>,
) -> Result<PathBuf, AppError> {
    if let Some(raw) = env_value.map(str::trim).filter(|v| !v.is_empty()) {
        let path = Path::new(raw);
        if raw.contains('/') || raw.contains('\\') || path.is_file() {
            if path.is_file() {
                return Ok(path.to_path_buf());
            }
            return Err(AppError::shopify_cli_not_found(format!(
                "No se encontró el ejecutable de Shopify CLI en '{raw}'."
            )));
        }
        return find_on_path(raw).ok_or_else(|| {
            AppError::shopify_cli_not_found(format!(
                "No se encontró el comando '{raw}' definido en SHOPIFY_CLI_COMMAND."
            ))
        });
    }
    find_on_path("shopify").ok_or_else(|| {
        AppError::shopify_cli_not_found(
            "No se encontró Shopify CLI. Instálalo o define SHOPIFY_CLI_COMMAND.",
        )
    })
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

pub fn resolve_shopify_cli() -> Result<PathBuf, AppError> {
    let env = std::env::var("SHOPIFY_CLI_COMMAND").ok();
    resolve_shopify_cli_from(env.as_deref(), find_in_path)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct NormalizedInput {
    store: String,
    theme_id: Option<String>,
    port: u16,
}

fn normalize_store(raw: &str) -> Result<String, AppError> {
    let mut value = raw.trim();
    if let Some(rest) = value.strip_prefix("https://") {
        value = rest;
    } else if let Some(rest) = value.strip_prefix("http://") {
        value = rest;
    }
    let value = value.trim_end_matches('/');
    if value.is_empty() {
        return Err(AppError::validation("Debes indicar la tienda de Shopify."));
    }
    if value.chars().count() > 200
        || !value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
    {
        return Err(AppError::validation(
            "La tienda debe ser un dominio o prefijo válido, por ejemplo ahkimpech.myshopify.com.",
        ));
    }
    Ok(value.to_string())
}

fn normalize_theme_id(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(value) = raw.map(str::trim).filter(|v| !v.is_empty()) else {
        return Ok(None);
    };
    if value.chars().count() > 30 || !value.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::validation(
            "El Theme ID debe contener solo números.",
        ));
    }
    Ok(Some(value.to_string()))
}

fn normalize_port(raw: Option<u16>) -> Result<u16, AppError> {
    let port = raw.unwrap_or(DEFAULT_PORT);
    if !(MIN_PORT..=MAX_PORT).contains(&port) {
        return Err(AppError::validation(format!(
            "El puerto debe estar entre {MIN_PORT} y {MAX_PORT}."
        )));
    }
    Ok(port)
}

fn normalize_input(input: &StartStorefrontPreviewInput) -> Result<NormalizedInput, AppError> {
    Ok(NormalizedInput {
        store: normalize_store(&input.store)?,
        theme_id: normalize_theme_id(input.theme_id.as_deref())?,
        port: normalize_port(input.port)?,
    })
}

/// Detecta tienda/theme previos desde `.shopify/dev/theme-dev-<store>-<themeId>-<pid>.jsonl`.
pub fn infer_dev_settings(theme_path: &Path) -> (Option<String>, Option<String>) {
    let dir = theme_path.join(".shopify").join("dev");
    let Ok(entries) = fs::read_dir(dir) else {
        return (None, None);
    };
    let mut files: Vec<(String, PathBuf)> = entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?.to_string();
            (path.is_file() && name.starts_with("theme-dev-") && name.ends_with(".jsonl"))
                .then_some((name, path))
        })
        .collect();
    files.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, path) in files.into_iter().rev() {
        let Some(rest) = name
            .strip_prefix("theme-dev-")
            .and_then(|s| s.strip_suffix(".jsonl"))
        else {
            continue;
        };
        let parts: Vec<&str> = rest.rsplitn(3, '-').collect();
        if parts.len() == 3
            && !parts[2].is_empty()
            && !parts[1].is_empty()
            && parts[1].chars().all(|c| c.is_ascii_digit())
        {
            let _ = path;
            return (Some(parts[2].to_string()), Some(parts[1].to_string()));
        }
    }
    (None, None)
}

fn is_port_open(port: u16) -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    TcpStream::connect_timeout(&addr, Duration::from_millis(250)).is_ok()
}

fn read_log_tail(path: &Path) -> String {
    let Ok(mut file) = File::open(path) else {
        return String::new();
    };
    let mut content = String::new();
    let _ = file.read_to_string(&mut content);
    let trimmed = content.trim();
    let tail: String = trimmed
        .chars()
        .rev()
        .take(400)
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    tail.replace('\r', " ")
}

fn default_state(
    project_id: &str,
    store: Option<String>,
    theme_id: Option<String>,
    port: u16,
) -> StorefrontPreviewStateDto {
    StorefrontPreviewStateDto {
        project_id: project_id.to_string(),
        store,
        theme_id,
        port,
        running: false,
        ready: false,
        url: None,
        message: None,
    }
}

pub fn get_storefront_preview_state(
    db: &AppDatabase,
    manager: &PreviewManager,
    project_id: &str,
) -> Result<StorefrontPreviewStateDto, AppError> {
    let project = load_project(db, project_id)?;
    require_shopify(&project)?;
    let saved = db.with_conn(|conn| preview_repo::get_settings(conn, project_id))?;
    let (inferred_store, inferred_theme) = infer_dev_settings(Path::new(&project.theme_path));
    let store = saved
        .as_ref()
        .map(|s| s.shopify_store.clone())
        .or(inferred_store);
    let theme_id = saved
        .as_ref()
        .and_then(|s| s.shopify_theme_id.clone())
        .or(inferred_theme);
    let port = saved.as_ref().map_or(DEFAULT_PORT, |s| s.port);

    let mut guard = manager.inner.lock().map_err(|_| AppError::Storage)?;
    let mut exited_message: Option<String> = None;
    let mut stop_exited = false;
    let mut running_state: Option<StorefrontPreviewStateDto> = None;

    if let Some(process) = guard.as_mut() {
        if process.project_id == project_id {
            match process.child.try_wait() {
                Ok(Some(status)) => {
                    let mut detail = read_log_tail(&process.log_path);
                    if detail.is_empty() {
                        detail = format!("Código de salida: {:?}.", status.code());
                    }
                    exited_message = Some(format!(
                        "Shopify CLI terminó antes de iniciar la vista previa. {}",
                        detail
                    ));
                    stop_exited = true;
                }
                Ok(None) => {
                    let ready = is_port_open(process.port);
                    let url = format!("http://127.0.0.1:{}", process.proxy_port);
                    running_state = Some(StorefrontPreviewStateDto {
                        project_id: project_id.to_string(),
                        store: Some(process.store.clone()),
                        theme_id: process.theme_id.clone(),
                        port: process.port,
                        running: true,
                        ready,
                        url: Some(url),
                        message: (!ready).then(|| "Iniciando Shopify theme dev...".to_string()),
                    });
                }
                Err(_) => {
                    exited_message =
                        Some("No se pudo comprobar el proceso de Shopify CLI.".to_string());
                    stop_exited = true;
                }
            }
        }
    }
    if stop_exited {
        *guard = None;
    }
    if let Some(state) = running_state {
        return Ok(state);
    }
    let mut state = default_state(project_id, store, theme_id, port);
    state.message = exited_message;
    Ok(state)
}

pub fn start_storefront_preview(
    db: &AppDatabase,
    manager: &PreviewManager,
    input: StartStorefrontPreviewInput,
) -> Result<StorefrontPreviewStateDto, AppError> {
    let project = load_project(db, &input.project_id)?;
    require_shopify(&project)?;
    let normalized = normalize_input(&input)?;
    let cli = resolve_shopify_cli()?;

    {
        let mut guard = manager.inner.lock().map_err(|_| AppError::Storage)?;
        if let Some(mut previous) = guard.take() {
            previous.proxy_shutdown.store(true, Ordering::Relaxed);
            let _ = previous.child.kill();
            let _ = previous.child.wait();
        }
    }

    let mut normalized = normalized;
    let requested_port = normalized.port;
    let mut attempts = 0u16;
    while is_port_open(normalized.port) {
        attempts += 1;
        if attempts > 20 || normalized.port >= MAX_PORT {
            return Err(AppError::validation(format!(
                "El puerto {requested_port} y los siguientes están ocupados. Prueba con otro puerto."
            )));
        }
        normalized.port += 1;
    }

    let log_dir = std::env::temp_dir().join("theme-studio-preview");
    fs::create_dir_all(&log_dir).map_err(|_| {
        AppError::preview_start_failed("No se pudo crear la carpeta de logs de vista previa.")
    })?;
    let log_path = log_dir.join(format!("shopify-dev-{}.log", input.project_id));
    let stdout_file = File::create(&log_path)
        .map_err(|_| AppError::preview_start_failed("No se pudo crear el log de vista previa."))?;
    let stderr_file = stdout_file.try_clone().map_err(|_| {
        AppError::preview_start_failed("No se pudo preparar el log de vista previa.")
    })?;

    let mut command = Command::new(&cli);
    command
        .arg("theme")
        .arg("dev")
        .arg("--store")
        .arg(&normalized.store)
        .arg("--path")
        .arg(&project.theme_path)
        .arg("--port")
        .arg(normalized.port.to_string())
        .arg("--no-color")
        .arg("--no-input")
        .arg("--live-reload")
        .arg("hot-reload");
    if let Some(theme_id) = normalized.theme_id.as_deref() {
        command.arg("--theme").arg(theme_id);
    }
    command
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout_file))
        .stderr(Stdio::from(stderr_file));

    let child = command.spawn().map_err(|err| {
        if err.kind() == std::io::ErrorKind::NotFound {
            AppError::shopify_cli_not_found(format!(
                "No se pudo ejecutar Shopify CLI en {}.",
                cli.display()
            ))
        } else {
            AppError::preview_start_failed(format!("No se pudo iniciar Shopify theme dev: {err}"))
        }
    })?;

    let (proxy_port, proxy_shutdown) = match preview_proxy::start_preview_proxy(normalized.port) {
        Ok(value) => value,
        Err(error) => {
            let mut cleanup = child;
            let _ = cleanup.kill();
            let _ = cleanup.wait();
            return Err(error);
        }
    };

    let record = PreviewSettingsRecord {
        project_id: input.project_id.clone(),
        shopify_store: normalized.store.clone(),
        shopify_theme_id: normalized.theme_id.clone(),
        port: normalized.port,
        updated_at: now_iso(),
    };
    db.with_conn(|conn| preview_repo::save_settings(conn, &record))?;

    let mut guard = manager.inner.lock().map_err(|_| AppError::Storage)?;
    *guard = Some(PreviewProcess {
        child,
        project_id: input.project_id.clone(),
        store: normalized.store.clone(),
        theme_id: normalized.theme_id.clone(),
        port: normalized.port,
        proxy_port,
        proxy_shutdown,
        log_path,
    });

    Ok(StorefrontPreviewStateDto {
        project_id: input.project_id,
        store: Some(normalized.store),
        theme_id: normalized.theme_id,
        port: normalized.port,
        running: true,
        ready: false,
        url: Some(format!("http://127.0.0.1:{}", proxy_port)),
        message: Some("Iniciando Shopify theme dev...".to_string()),
    })
}

pub fn stop_storefront_preview(
    db: &AppDatabase,
    manager: &PreviewManager,
    project_id: &str,
) -> Result<StorefrontPreviewStateDto, AppError> {
    let project = load_project(db, project_id)?;
    require_shopify(&project)?;
    let mut guard = manager.inner.lock().map_err(|_| AppError::Storage)?;
    if let Some(mut process) = guard.take() {
        if process.project_id == project_id {
            process.proxy_shutdown.store(true, Ordering::Relaxed);
            let _ = process.child.kill();
            let _ = process.child.wait();
        } else {
            *guard = Some(process);
        }
    }
    drop(guard);

    let saved = db.with_conn(|conn| preview_repo::get_settings(conn, project_id))?;
    let (inferred_store, inferred_theme) = infer_dev_settings(Path::new(&project.theme_path));
    let store = saved
        .as_ref()
        .map(|s| s.shopify_store.clone())
        .or(inferred_store);
    let theme_id = saved
        .as_ref()
        .and_then(|s| s.shopify_theme_id.clone())
        .or(inferred_theme);
    let port = saved.as_ref().map_or(DEFAULT_PORT, |s| s.port);
    let mut state = default_state(project_id, store, theme_id, port);
    state.message = Some("Vista previa detenida.".to_string());
    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::project_service::{self, CreateProjectInput};
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn infers_store_and_theme_from_shopify_dev_log() {
        let dir = tempdir().unwrap();
        let dev = dir.path().join(".shopify").join("dev");
        fs::create_dir_all(&dev).unwrap();
        fs::write(
            dev.join("theme-dev-ahkimpech.myshopify.com-191507464428-0733.jsonl"),
            "{}",
        )
        .unwrap();
        let (store, theme) = infer_dev_settings(dir.path());
        assert_eq!(store.as_deref(), Some("ahkimpech.myshopify.com"));
        assert_eq!(theme.as_deref(), Some("191507464428"));
    }

    #[test]
    fn normalizes_and_rejects_input() {
        let ok = normalize_input(&StartStorefrontPreviewInput {
            project_id: "p".into(),
            store: "https://ahkimpech.myshopify.com/".into(),
            theme_id: Some(" 12345 ".into()),
            port: Some(9393),
        })
        .unwrap();
        assert_eq!(ok.store, "ahkimpech.myshopify.com");
        assert_eq!(ok.theme_id.as_deref(), Some("12345"));
        assert_eq!(ok.port, 9393);

        assert!(normalize_input(&StartStorefrontPreviewInput {
            project_id: "p".into(),
            store: "  ".into(),
            theme_id: None,
            port: None,
        })
        .is_err());
        assert!(normalize_input(&StartStorefrontPreviewInput {
            project_id: "p".into(),
            store: "ahkimpech.myshopify.com".into(),
            theme_id: Some("abc".into()),
            port: None,
        })
        .is_err());
        assert!(normalize_input(&StartStorefrontPreviewInput {
            project_id: "p".into(),
            store: "ahkimpech.myshopify.com".into(),
            theme_id: None,
            port: Some(80),
        })
        .is_err());
    }

    #[test]
    fn resolves_cli_and_state_infers_defaults() {
        let dir = tempdir().unwrap();
        let dev = dir.path().join(".shopify/dev");
        fs::create_dir_all(&dev).unwrap();
        fs::write(
            dev.join("theme-dev-mi-tienda.myshopify.com-555-abc.jsonl"),
            "{}",
        )
        .unwrap();
        let db = AppDatabase::open_in_memory().unwrap();
        let p = project_service::create_project(
            &db,
            CreateProjectInput {
                name: "Tema".into(),
                description: None,
                platform: Platform::Shopify,
                theme_path: dir.path().to_string_lossy().to_string(),
            },
        )
        .unwrap();
        let manager = PreviewManager::default();
        let state = get_storefront_preview_state(&db, &manager, &p.id).unwrap();
        assert_eq!(state.store.as_deref(), Some("mi-tienda.myshopify.com"));
        assert_eq!(state.theme_id.as_deref(), Some("555"));
        assert!(!state.running);
        assert_eq!(state.port, 9292);

        let found = resolve_shopify_cli_from(Some("/tmp/shopify"), |_| None);
        assert!(found.is_err());
        let found = resolve_shopify_cli_from(Some("shopify"), |name| {
            (name == "shopify").then(|| PathBuf::from("/usr/local/bin/shopify"))
        })
        .unwrap();
        assert_eq!(found, PathBuf::from("/usr/local/bin/shopify"));
        assert!(resolve_shopify_cli_from(None, |_| None).is_err());
    }
}
