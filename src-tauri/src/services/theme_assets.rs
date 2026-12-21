//! Listado de assets locales del tema (Shopify `assets/`, Tiendanube `static/`).

use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::db::projects_repo::{self, Platform};
use crate::db::AppDatabase;
use crate::error::AppError;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ThemeAssetDto {
    pub path: String,
    pub name: String,
    pub kind: String,
    pub size_bytes: u64,
}

fn asset_kind(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    match ext {
        "css" | "scss" => "css",
        "js" | "mjs" | "cjs" => "js",
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "ico" | "avif" => "image",
        "woff" | "woff2" | "ttf" | "otf" | "eot" => "font",
        _ => "other",
    }
}

fn collect(dir: &Path, prefix: &str, out: &mut Vec<ThemeAssetDto>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let name = entry.file_name().to_string_lossy().to_string();
        let rel = format!("{prefix}/{name}");
        if meta.is_dir() {
            collect(&path, &rel, out);
        } else if meta.is_file() {
            out.push(ThemeAssetDto {
                path: rel,
                name: name.clone(),
                kind: asset_kind(&name).to_string(),
                size_bytes: meta.len(),
            });
        }
    }
}

pub fn list_theme_assets(
    db: &AppDatabase,
    project_id: &str,
) -> Result<Vec<ThemeAssetDto>, AppError> {
    let project = db
        .with_conn(|conn| projects_repo::find_by_id(conn, project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
    let root = Path::new(&project.theme_path);
    if !root.is_dir() {
        return Err(AppError::folder_not_found(
            "La carpeta del tema ya no existe en esa ubicación.",
        ));
    }
    let folder = match project.platform {
        Platform::Shopify => "assets",
        Platform::Tiendanube => "static",
    };
    let mut assets = Vec::new();
    collect(&root.join(folder), folder, &mut assets);
    assets.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(assets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::project_service::{self, CreateProjectInput};
    use tempfile::tempdir;

    fn write(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    #[test]
    fn lists_assets_with_kinds_and_sizes() {
        let dir = tempdir().unwrap();
        write(&dir.path().join("assets/app.js"), "console.log('hola');");
        write(&dir.path().join("assets/logo.png"), "png");
        write(&dir.path().join("assets/font.woff2"), "font");
        let db = AppDatabase::open_in_memory().unwrap();
        let p = project_service::create_project(
            &db,
            CreateProjectInput {
                name: "Shop".into(),
                description: None,
                platform: Platform::Shopify,
                theme_path: dir.path().to_string_lossy().to_string(),
            },
        )
        .unwrap();
        let assets = list_theme_assets(&db, &p.id).unwrap();
        assert_eq!(assets.len(), 3);
        assert!(assets
            .iter()
            .any(|a| a.path == "assets/app.js" && a.kind == "js"));
        assert!(assets
            .iter()
            .any(|a| a.path == "assets/logo.png" && a.kind == "image"));
        assert!(assets
            .iter()
            .any(|a| a.path == "assets/font.woff2" && a.kind == "font"));
    }

    #[test]
    fn lists_tiendanube_static_assets_and_missing_project() {
        let dir = tempdir().unwrap();
        write(&dir.path().join("static/css/base.css"), "body{}");
        let db = AppDatabase::open_in_memory().unwrap();
        let p = project_service::create_project(
            &db,
            CreateProjectInput {
                name: "TN".into(),
                description: None,
                platform: Platform::Tiendanube,
                theme_path: dir.path().to_string_lossy().to_string(),
            },
        )
        .unwrap();
        let assets = list_theme_assets(&db, &p.id).unwrap();
        assert_eq!(assets.len(), 1);
        assert_eq!(assets[0].path, "static/css/base.css");
        assert_eq!(assets[0].kind, "css");
        assert!(matches!(
            list_theme_assets(&db, "nope"),
            Err(AppError::ProjectNotFound(_))
        ));
    }
}
