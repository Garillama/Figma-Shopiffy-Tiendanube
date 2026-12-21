//! Historial de versiones del modelo de tema (snapshots en SQLite).

use chrono::{SecondsFormat, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::db::projects_repo;
use crate::db::theme_model_repo::{
    self, DesignTokenRecord, ThemeSectionRecord, ThemeSectionSettings,
};
use crate::db::theme_versions_repo::{self, ThemeVersionRecord};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::theme_model::{self, ThemeModelDto};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ThemeVersionSummaryDto {
    pub id: String,
    pub project_id: String,
    pub label: String,
    pub created_at: String,
    pub pages_count: usize,
    pub sections_count: usize,
    pub tokens_count: usize,
}

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn summarize(record: &ThemeVersionRecord) -> ThemeVersionSummaryDto {
    let snapshot = serde_json::from_str::<ThemeModelDto>(&record.snapshot_json).ok();
    ThemeVersionSummaryDto {
        id: record.id.clone(),
        project_id: record.project_id.clone(),
        label: record.label.clone(),
        created_at: record.created_at.clone(),
        pages_count: snapshot.as_ref().map_or(0, |m| m.pages.len()),
        sections_count: snapshot.as_ref().map_or(0, |m| m.sections.len()),
        tokens_count: snapshot.as_ref().map_or(0, |m| m.tokens.len()),
    }
}

pub fn create_theme_version(
    db: &AppDatabase,
    project_id: &str,
    label: &str,
) -> Result<ThemeVersionSummaryDto, AppError> {
    db.with_conn(|conn| projects_repo::find_by_id(conn, project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
    let label = label.trim();
    if label.is_empty() {
        return Err(AppError::validation(
            "El nombre de la versión es obligatorio.",
        ));
    }
    if label.chars().count() > 120 {
        return Err(AppError::validation(
            "El nombre de la versión no puede superar 120 caracteres.",
        ));
    }
    let model = theme_model::load_theme_model(db, project_id)?;
    let snapshot_json = serde_json::to_string(&model)
        .map_err(|_| AppError::validation("No se pudo serializar la versión del tema."))?;
    let record = ThemeVersionRecord {
        id: Uuid::new_v4().to_string(),
        project_id: project_id.to_string(),
        label: label.to_string(),
        snapshot_json,
        created_at: now_iso(),
    };
    db.with_conn(|conn| theme_versions_repo::insert_version(conn, &record))?;
    Ok(summarize(&record))
}

pub fn list_theme_versions(
    db: &AppDatabase,
    project_id: &str,
) -> Result<Vec<ThemeVersionSummaryDto>, AppError> {
    db.with_conn(|conn| projects_repo::find_by_id(conn, project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
    let versions = db.with_conn(|conn| theme_versions_repo::list_versions(conn, project_id))?;
    Ok(versions.iter().map(summarize).collect())
}

pub fn restore_theme_version(
    db: &AppDatabase,
    version_id: &str,
) -> Result<ThemeModelDto, AppError> {
    let record = db
        .with_conn(|conn| theme_versions_repo::find_version(conn, version_id))?
        .ok_or_else(|| AppError::validation("No se encontró la versión del tema."))?;
    db.with_conn(|conn| projects_repo::find_by_id(conn, &record.project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
    let snapshot: ThemeModelDto = serde_json::from_str(&record.snapshot_json)
        .map_err(|_| AppError::validation("La versión del tema está corrupta."))?;
    let now = now_iso();
    db.with_conn(|conn| {
        let tx = conn.transaction()?;
        theme_model_repo::delete_pages_for_project(&tx, &record.project_id)?;
        theme_model_repo::delete_sections_for_project(&tx, &record.project_id)?;
        theme_model_repo::delete_tokens_for_project(&tx, &record.project_id)?;
        for page in &snapshot.pages {
            theme_model_repo::insert_page(
                &tx,
                &page.id,
                &record.project_id,
                &page.name,
                &page.template_key,
                &page.kind,
                page.order_index,
                &now,
            )?;
        }
        for section in &snapshot.sections {
            let settings_json = serde_json::to_string(&section.settings).unwrap_or_else(|_| {
                serde_json::to_string(&ThemeSectionSettings::default()).unwrap()
            });
            theme_model_repo::insert_section(
                &tx,
                &ThemeSectionRecord {
                    id: section.id.clone(),
                    project_id: record.project_id.clone(),
                    section_key: section.section_key.clone(),
                    name: section.name.clone(),
                    kind: section.kind.clone(),
                    enabled: section.enabled,
                    order_index: section.order_index,
                    settings_json,
                },
                &now,
            )?;
        }
        for token in &snapshot.tokens {
            theme_model_repo::insert_token(
                &tx,
                &DesignTokenRecord {
                    id: token.id.clone(),
                    project_id: record.project_id.clone(),
                    name: token.name.clone(),
                    value: token.value.clone(),
                    category: token.category.clone(),
                    order_index: token.order_index,
                },
                &now,
            )?;
        }
        tx.commit()?;
        Ok(())
    })?;
    theme_model::load_theme_model(db, &record.project_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::projects_repo::Platform;
    use crate::services::project_service::{self, CreateProjectInput};
    use crate::services::theme_model::{UpdateDesignTokenInput, UpdateThemeSectionInput};
    use std::fs;
    use std::path::Path;
    use tempfile::tempdir;

    fn write(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    fn setup() -> (AppDatabase, String, tempfile::TempDir) {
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
                name: "Tema".into(),
                description: None,
                platform: Platform::Shopify,
                theme_path: dir.path().to_string_lossy().to_string(),
            },
        )
        .unwrap();
        (db, p.id, dir)
    }

    #[test]
    fn create_list_and_restore_version() {
        let (db, pid, _dir) = setup();
        let model = theme_model::load_theme_model(&db, &pid).unwrap();
        let section = &model.sections[0];
        let token = &model.tokens[0];
        let v1 = create_theme_version(&db, &pid, "  Base  ").unwrap();
        assert_eq!(v1.label, "Base");
        assert_eq!(v1.sections_count, 1);
        assert_eq!(v1.tokens_count, 5);

        theme_model::update_theme_section(
            &db,
            UpdateThemeSectionInput {
                id: section.id.clone(),
                name: "Hero Cambiado".into(),
                enabled: false,
                settings: ThemeSectionSettings {
                    heading: Some("Cambiado".into()),
                    ..section.settings.clone()
                },
            },
        )
        .unwrap();
        theme_model::update_design_token(
            &db,
            UpdateDesignTokenInput {
                id: token.id.clone(),
                value: "#000000".into(),
            },
        )
        .unwrap();

        let versions = list_theme_versions(&db, &pid).unwrap();
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].id, v1.id);

        let restored = restore_theme_version(&db, &v1.id).unwrap();
        assert_eq!(restored.sections[0].name, "Hero");
        assert!(restored.sections[0].enabled);
        assert_eq!(restored.tokens[0].value, "#15803d");
    }

    #[test]
    fn rejects_invalid_version_operations() {
        let (db, pid, _dir) = setup();
        assert!(matches!(
            create_theme_version(&db, &pid, "   "),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            list_theme_versions(&db, "nope"),
            Err(AppError::ProjectNotFound(_))
        ));
        assert!(matches!(
            restore_theme_version(&db, "nope"),
            Err(AppError::Validation(_))
        ));
    }
}
