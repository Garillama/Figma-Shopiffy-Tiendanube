//! Escritor ZIP mínimo (método store, sin compresión) para exportar temas sin dependencias externas.

use std::fs;
use std::path::Path;

use crate::error::AppError;

const LOCAL_SIG: u32 = 0x0403_4b50;
const CENTRAL_SIG: u32 = 0x0201_4b50;
const EOCD_SIG: u32 = 0x0605_4b50;
const FLAGS_UTF8: u16 = 0x0800;
const VERSION: u16 = 20;
const DOS_DATE: u16 = 0x0021;

struct CentralEntry {
    name: Vec<u8>,
    crc: u32,
    size: u32,
    offset: u32,
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = if crc & 1 != 0 { 0xEDB8_8320 } else { 0 };
            crc = (crc >> 1) ^ mask;
        }
    }
    !crc
}

fn push_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn push_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn collect_files(
    dir: &Path,
    base: &Path,
    out: &mut Vec<(String, Vec<u8>)>,
) -> Result<(), AppError> {
    let entries = fs::read_dir(dir)
        .map_err(|_| AppError::validation("No se pudo leer la carpeta a comprimir en ZIP."))?;
    for entry in entries {
        let entry =
            entry.map_err(|_| AppError::validation("No se pudo leer un archivo para el ZIP."))?;
        let path = entry.path();
        let meta = entry
            .metadata()
            .map_err(|_| AppError::validation("No se pudo leer un archivo para el ZIP."))?;
        if meta.is_dir() {
            collect_files(&path, base, out)?;
        } else if meta.is_file() {
            let rel = path
                .strip_prefix(base)
                .map_err(|_| AppError::validation("No se pudo calcular la ruta dentro del ZIP."))?;
            let name = rel.to_string_lossy().replace('\\', "/");
            let data = fs::read(&path)
                .map_err(|_| AppError::validation("No se pudo leer un archivo para el ZIP."))?;
            out.push((name, data));
        }
    }
    Ok(())
}

pub fn create_zip_from_dir(source_dir: &Path, zip_path: &Path) -> Result<usize, AppError> {
    let mut files = Vec::new();
    collect_files(source_dir, source_dir, &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut out: Vec<u8> = Vec::new();
    let mut central: Vec<CentralEntry> = Vec::new();

    for (name, data) in &files {
        let name_bytes = name.as_bytes().to_vec();
        let crc = crc32(data);
        let size = data.len() as u32;
        let offset = out.len() as u32;

        push_u32(&mut out, LOCAL_SIG);
        push_u16(&mut out, VERSION);
        push_u16(&mut out, FLAGS_UTF8);
        push_u16(&mut out, 0);
        push_u16(&mut out, 0);
        push_u16(&mut out, DOS_DATE);
        push_u32(&mut out, crc);
        push_u32(&mut out, size);
        push_u32(&mut out, size);
        push_u16(&mut out, name_bytes.len() as u16);
        push_u16(&mut out, 0);
        out.extend_from_slice(&name_bytes);
        out.extend_from_slice(data);

        central.push(CentralEntry {
            name: name_bytes,
            crc,
            size,
            offset,
        });
    }

    let central_offset = out.len() as u32;
    for entry in &central {
        push_u32(&mut out, CENTRAL_SIG);
        push_u16(&mut out, VERSION);
        push_u16(&mut out, VERSION);
        push_u16(&mut out, FLAGS_UTF8);
        push_u16(&mut out, 0);
        push_u16(&mut out, 0);
        push_u16(&mut out, DOS_DATE);
        push_u32(&mut out, entry.crc);
        push_u32(&mut out, entry.size);
        push_u32(&mut out, entry.size);
        push_u16(&mut out, entry.name.len() as u16);
        push_u16(&mut out, 0);
        push_u16(&mut out, 0);
        push_u16(&mut out, 0);
        push_u16(&mut out, 0);
        push_u32(&mut out, 0);
        push_u32(&mut out, entry.offset);
        out.extend_from_slice(&entry.name);
    }
    let central_size = out.len() as u32 - central_offset;

    push_u32(&mut out, EOCD_SIG);
    push_u16(&mut out, 0);
    push_u16(&mut out, 0);
    push_u16(&mut out, central.len() as u16);
    push_u16(&mut out, central.len() as u16);
    push_u32(&mut out, central_size);
    push_u32(&mut out, central_offset);
    push_u16(&mut out, 0);

    fs::write(zip_path, out)
        .map_err(|_| AppError::validation("No se pudo escribir el archivo ZIP."))?;
    Ok(files.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn creates_valid_minimal_zip_signatures_and_crc() {
        let dir = tempdir().unwrap();
        let src = dir.path().join("tmp-export");
        fs::create_dir_all(src.join("assets")).unwrap();
        fs::write(src.join("assets/hello.txt"), "hola mundo").unwrap();
        let zip = dir.path().join("salida.zip");
        let count = create_zip_from_dir(&src, &zip).unwrap();
        assert_eq!(count, 1);
        let bytes = fs::read(&zip).unwrap();
        assert_eq!(&bytes[..4], &LOCAL_SIG.to_le_bytes());
        assert!(bytes.windows(4).any(|w| w == EOCD_SIG.to_le_bytes()));
        assert!(bytes.windows(4).any(|w| w == CENTRAL_SIG.to_le_bytes()));
        assert_eq!(crc32(b"hola mundo"), 0xacdf_4206);
        assert!(bytes.windows(12).any(|w| w == b"assets/hello"));
    }
}
