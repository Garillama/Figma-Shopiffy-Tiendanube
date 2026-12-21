//! Exportación de un tema como archivo ZIP a partir de la exportación adaptada.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use uuid::Uuid;

use crate::db::projects_repo::{self, Platform};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::{shopify_export, tiendanube_export, zip_writer};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ThemeZipExportDto {
    pub project_id: String,
    pub output_path: String,
    pub files_added: usize,
    pub sections_updated: usize,
    pub valid: bool,
    pub warnings: Vec<String>,
}

fn slugify(value: &str) -> String {
    let mut slug = String::new();
    for c in value.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        "tema".to_string()
    } else {
        slug
    }
}

pub fn export_theme_zip(
    db: &AppDatabase,
    project_id: &str,
    destination_root: &str,
) -> Result<ThemeZipExportDto, AppError> {
    let project = db
        .with_conn(|conn| projects_repo::find_by_id(conn, project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
    let dest_raw = destination_root.trim();
    if dest_raw.is_empty() {
        return Err(AppError::validation(
            "Debes seleccionar una carpeta de destino para exportar.",
        ));
    }
    let dest_root = PathBuf::from(dest_raw);
    if !dest_root.is_dir() {
        return Err(AppError::folder_not_found(
            "La carpeta de destino no existe o no es un directorio.",
        ));
    }
    let zip_path = dest_root.join(format!("{}-export.zip", slugify(&project.name)));
    if zip_path.exists() {
        return Err(AppError::validation(format!(
            "El archivo ZIP ya existe: {}",
            zip_path.display()
        )));
    }

    let temp_root = std::env::temp_dir().join(format!("theme-studio-zip-{}", Uuid::new_v4()));
    fs::create_dir_all(&temp_root)
        .map_err(|_| AppError::validation("No se pudo preparar la exportación temporal ZIP."))?;
    let result: Result<ThemeZipExportDto, AppError> = (|| {
        let (export_dir, sections_updated, valid, warnings) = match project.platform {
            Platform::Shopify => {
                let exported = shopify_export::export_shopify_theme(
                    db,
                    project_id,
                    &temp_root.to_string_lossy(),
                )?;
                (
                    PathBuf::from(exported.output_path),
                    exported.sections_updated,
                    exported.valid,
                    exported.warnings,
                )
            }
            Platform::Tiendanube => {
                let exported = tiendanube_export::export_tiendanube_theme(
                    db,
                    project_id,
                    &temp_root.to_string_lossy(),
                )?;
                (
                    PathBuf::from(exported.output_path),
                    exported.sections_updated,
                    exported.valid,
                    exported.warnings,
                )
            }
        };
        let files_added = zip_writer::create_zip_from_dir(Path::new(&export_dir), &zip_path)?;
        Ok(ThemeZipExportDto {
            project_id: project_id.to_string(),
            output_path: zip_path.to_string_lossy().to_string(),
            files_added,
            sections_updated,
            valid,
            warnings,
        })
    })();
    let _ = fs::remove_dir_all(&temp_root);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::project_service::{self, CreateProjectInput};
    use crate::services::theme_model::{self, UpdateThemeSectionInput};
    use tempfile::tempdir;

    fn write(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    #[test]
    fn exports_zip_for_shopify_and_rejects_existing() {
        let dir = tempdir().unwrap();
        let dest = tempdir().unwrap();
        write(&dir.path().join("layout/theme.liquid"), "<html></html>");
        write(
            &dir.path().join("sections/hero.liquid"),
            "{% schema %}{\"name\":\"Hero\"}{% endschema %}",
        );
        write(&dir.path().join("templates/index.json"), "{}");
        write(&dir.path().join("config/settings_schema.json"), "[]");
        write(&dir.path().join("assets/app.js"), "console.log(1);");
        let db = AppDatabase::open_in_memory().unwrap();
        let p = project_service::create_project(
            &db,
            CreateProjectInput {
                name: "Mi Tema".into(),
                description: None,
                platform: Platform::Shopify,
                theme_path: dir.path().to_string_lossy().to_string(),
            },
        )
        .unwrap();
        let model = theme_model::load_theme_model(&db, &p.id).unwrap();
        theme_model::update_theme_section(
            &db,
            UpdateThemeSectionInput {
                id: model.sections[0].id.clone(),
                name: "Hero ZIP".into(),
                enabled: true,
                settings: model.sections[0].settings.clone(),
            },
        )
        .unwrap();
        let dest_raw = dest.path().to_string_lossy().to_string();
        let out = export_theme_zip(&db, &p.id, &dest_raw).unwrap();
        assert!(out.valid, "{:?}", out.warnings);
        assert!(out.files_added >= 4);
        assert_eq!(out.sections_updated, 1);
        let bytes = fs::read(&out.output_path).unwrap();
        assert_eq!(&bytes[..4], &0x0403_4b50u32.to_le_bytes());
        assert!(out.output_path.ends_with("mi-tema-export.zip"));
        assert!(matches!(
            export_theme_zip(&db, &p.id, &dest_raw),
            Err(AppError::Validation(_))
        ));
    }
}
