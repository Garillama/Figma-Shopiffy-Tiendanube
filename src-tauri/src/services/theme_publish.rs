//! Validación controlada previa a publicar un tema.

use std::path::Path;

use serde::Serialize;

use crate::db::projects_repo::{self, Platform};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::shopify_theme;
use crate::services::theme_model;
use crate::services::tiendanube_theme;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PublishCheckDto {
    pub id: String,
    pub label: String,
    pub passed: bool,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PublishReadinessDto {
    pub project_id: String,
    pub ready: bool,
    pub checks: Vec<PublishCheckDto>,
}

fn check(id: &str, label: &str, passed: bool, detail: Option<String>) -> PublishCheckDto {
    PublishCheckDto {
        id: id.to_string(),
        label: label.to_string(),
        passed,
        detail,
    }
}

pub fn validate_theme_for_publish(
    db: &AppDatabase,
    project_id: &str,
) -> Result<PublishReadinessDto, AppError> {
    let project = db
        .with_conn(|conn| projects_repo::find_by_id(conn, project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
    let model = theme_model::load_theme_model(db, project_id)?;
    let folder_exists = Path::new(&project.theme_path).is_dir();

    let (valid, warnings, sections_schema_ok, sections_total) = match project.platform {
        Platform::Shopify => {
            let inspection = shopify_theme::inspect_shopify_theme(db, project_id)?;
            (
                inspection.valid,
                inspection.warnings,
                inspection.sections.iter().all(|s| s.schema_valid),
                inspection.sections.len(),
            )
        }
        Platform::Tiendanube => {
            let inspection = tiendanube_theme::inspect_tiendanube_theme(db, project_id)?;
            (
                inspection.valid,
                inspection.warnings,
                inspection.sections.iter().all(|s| s.schema_valid),
                inspection.sections.len(),
            )
        }
    };

    let mut checks = Vec::new();
    checks.push(check(
        "source_folder",
        "Carpeta local disponible",
        folder_exists,
        if folder_exists {
            None
        } else {
            Some("La carpeta vinculada no existe.".into())
        },
    ));
    checks.push(check(
        "theme_structure",
        "Estructura del tema válida",
        valid,
        if valid {
            None
        } else if warnings.is_empty() {
            Some("El tema no pasó la inspección de estructura.".into())
        } else {
            Some(warnings.join(" "))
        },
    ));
    checks.push(check(
        "theme_model",
        "Modelo de tema con páginas o secciones",
        !model.pages.is_empty() || !model.sections.is_empty(),
        Some(format!(
            "{} páginas · {} secciones",
            model.pages.len(),
            model.sections.len()
        )),
    ));
    checks.push(check(
        "sections_schema",
        "Schemas de secciones válidos",
        sections_schema_ok,
        Some(if sections_total == 0 {
            "Tema sin secciones (modelo clásico).".to_string()
        } else {
            format!("{sections_total} secciones inspeccionadas.")
        }),
    ));
    checks.push(check(
        "design_tokens",
        "Tokens de diseño definidos",
        !model.tokens.is_empty(),
        Some(format!("{} tokens.", model.tokens.len())),
    ));

    let ready = checks.iter().all(|c| c.passed);
    Ok(PublishReadinessDto {
        project_id: project_id.to_string(),
        ready,
        checks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::project_service::{self, CreateProjectInput};
    use std::fs;
    use tempfile::tempdir;

    fn write(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    #[test]
    fn reports_ready_for_valid_theme_and_failure_for_invalid() {
        let dir = tempdir().unwrap();
        write(&dir.path().join("layout/theme.liquid"), "<html></html>");
        write(
            &dir.path().join("sections/hero.liquid"),
            "{% schema %}{\"name\":\"Hero\"}{% endschema %}",
        );
        write(&dir.path().join("templates/index.json"), "{}");
        write(&dir.path().join("config/settings_schema.json"), "[]");
        let db = AppDatabase::open_in_memory().unwrap();
        let p = project_service::create_project(
            &db,
            CreateProjectInput {
                name: "OK".into(),
                description: None,
                platform: Platform::Shopify,
                theme_path: dir.path().to_string_lossy().to_string(),
            },
        )
        .unwrap();
        let ready = validate_theme_for_publish(&db, &p.id).unwrap();
        assert!(ready.ready);
        assert!(ready.checks.iter().all(|c| c.passed));

        let empty = tempdir().unwrap();
        let p2 = project_service::create_project(
            &db,
            CreateProjectInput {
                name: "Bad".into(),
                description: None,
                platform: Platform::Tiendanube,
                theme_path: empty.path().to_string_lossy().to_string(),
            },
        )
        .unwrap();
        let not_ready = validate_theme_for_publish(&db, &p2.id).unwrap();
        assert!(!not_ready.ready);
        assert!(not_ready
            .checks
            .iter()
            .any(|c| c.id == "theme_structure" && !c.passed));
    }
}
