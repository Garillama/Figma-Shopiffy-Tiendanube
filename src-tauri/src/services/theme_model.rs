//! Modelo común de tema: páginas, secciones, bloques y tokens de diseño.

use chrono::{SecondsFormat, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::db::projects_repo::{self, Platform};
use crate::db::theme_model_repo::{
    self, DesignTokenDto, DesignTokenRecord, ThemePageDto, ThemeSectionDto, ThemeSectionRecord,
    ThemeSectionSettings,
};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::shopify_theme;
use crate::services::tiendanube_theme;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ThemeModelDto {
    pub project_id: String,
    pub pages: Vec<ThemePageDto>,
    pub sections: Vec<ThemeSectionDto>,
    pub tokens: Vec<DesignTokenDto>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateThemeSectionInput {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub settings: ThemeSectionSettings,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDesignTokenInput {
    pub id: String,
    pub value: String,
}

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn clean_optional(
    value: Option<String>,
    max: usize,
    label: &str,
) -> Result<Option<String>, AppError> {
    let Some(trimmed) = value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
    else {
        return Ok(None);
    };
    if trimmed.chars().count() > max {
        return Err(AppError::validation(format!(
            "{label} no puede superar {max} caracteres."
        )));
    }
    Ok(Some(trimmed))
}

fn validate_settings(settings: ThemeSectionSettings) -> Result<ThemeSectionSettings, AppError> {
    Ok(ThemeSectionSettings {
        heading: clean_optional(settings.heading, 160, "El título")?,
        subheading: clean_optional(settings.subheading, 300, "El subtítulo")?,
        button_label: clean_optional(settings.button_label, 60, "El texto del botón")?,
        background_color: clean_optional(settings.background_color, 40, "El color de fondo")?,
        text_color: clean_optional(settings.text_color, 40, "El color de texto")?,
    })
}

fn seed_tokens(db: &AppDatabase, project_id: &str, primary: &str) -> Result<(), AppError> {
    let now = now_iso();
    let defaults = [
        ("Primario", primary, "color"),
        ("Superficie", "#ffffff", "color"),
        ("Texto", "#0f172a", "color"),
        ("Acento", "#f59e0b", "color"),
        ("Radio", "16px", "radius"),
    ];
    db.with_conn(|conn| {
        for (index, (name, value, category)) in defaults.iter().enumerate() {
            theme_model_repo::insert_token(
                conn,
                &DesignTokenRecord {
                    id: Uuid::new_v4().to_string(),
                    project_id: project_id.to_string(),
                    name: name.to_string(),
                    value: value.to_string(),
                    category: category.to_string(),
                    order_index: index as i64,
                },
                &now,
            )?;
        }
        Ok(())
    })
}

fn seed_from_shopify(db: &AppDatabase, project_id: &str) -> Result<(), AppError> {
    let inspection = shopify_theme::inspect_shopify_theme(db, project_id)?;
    let now = now_iso();
    db.with_conn(|conn| {
        for (index, template) in inspection.templates.iter().enumerate() {
            theme_model_repo::insert_page(
                conn,
                &Uuid::new_v4().to_string(),
                project_id,
                &template.id,
                &template.id,
                &template.kind,
                index as i64,
                &now,
            )?;
        }
        for (index, section) in inspection.sections.iter().enumerate() {
            let settings = ThemeSectionSettings::default();
            let settings_json = serde_json::to_string(&settings)
                .map_err(|_| AppError::validation("No se pudo serializar la sección."))?;
            theme_model_repo::insert_section(
                conn,
                &ThemeSectionRecord {
                    id: Uuid::new_v4().to_string(),
                    project_id: project_id.to_string(),
                    section_key: section.id.clone(),
                    name: section.name.clone(),
                    kind: "shopify".to_string(),
                    enabled: true,
                    order_index: index as i64,
                    settings_json,
                },
                &now,
            )?;
        }
        Ok(())
    })
}

fn seed_from_tiendanube(db: &AppDatabase, project_id: &str) -> Result<(), AppError> {
    let inspection = tiendanube_theme::inspect_tiendanube_theme(db, project_id)?;
    let now = now_iso();
    db.with_conn(|conn| {
        for (index, template) in inspection.templates.iter().enumerate() {
            theme_model_repo::insert_page(
                conn,
                &Uuid::new_v4().to_string(),
                project_id,
                &template.id,
                &template.id,
                &template.kind,
                index as i64,
                &now,
            )?;
        }
        for (index, section) in inspection.sections.iter().enumerate() {
            let settings = ThemeSectionSettings::default();
            let settings_json = serde_json::to_string(&settings)
                .map_err(|_| AppError::validation("No se pudo serializar la sección."))?;
            theme_model_repo::insert_section(
                conn,
                &ThemeSectionRecord {
                    id: Uuid::new_v4().to_string(),
                    project_id: project_id.to_string(),
                    section_key: section.id.clone(),
                    name: section.name.clone(),
                    kind: "tiendanube".to_string(),
                    enabled: true,
                    order_index: index as i64,
                    settings_json,
                },
                &now,
            )?;
        }
        Ok(())
    })
}

fn repair_shopify_sections(db: &AppDatabase, project_id: &str) -> Result<(), AppError> {
    let inspection = shopify_theme::inspect_shopify_theme(db, project_id)?;
    let existing = db.with_conn(|conn| theme_model_repo::list_sections(conn, project_id))?;
    let now = now_iso();
    let mut updates: Vec<ThemeSectionRecord> = Vec::new();
    for section in existing {
        let Some(inspected) = inspection
            .sections
            .iter()
            .find(|s| s.id == section.section_key)
        else {
            continue;
        };
        let mut settings = section.settings.clone();
        let mut changed = false;
        let raw_name = section.name.clone();
        let auto_name = raw_name.starts_with("t:")
            || raw_name == section.section_key
            || raw_name == inspected.path;
        let new_name = if auto_name && inspected.name != section.name {
            changed = true;
            inspected.name.clone()
        } else {
            section.name.clone()
        };
        let auto_heading = settings
            .heading
            .as_deref()
            .map(|h| {
                h.starts_with("t:")
                    || h == section.section_key
                    || h == inspected.path
                    || h == raw_name
                    || h == inspected.name
            })
            .unwrap_or(false);
        let old_subheading = settings.subheading.is_none()
            || settings.subheading.as_deref() == Some(inspected.path.as_str());
        let old_button = settings.button_label.is_none()
            || settings.button_label.as_deref() == Some("Comprar ahora");
        let looks_like_old_seed = auto_heading
            && old_subheading
            && old_button
            && settings.background_color.as_deref() == Some("#ffffff")
            && settings.text_color.as_deref() == Some("#0f172a");
        if looks_like_old_seed {
            settings = ThemeSectionSettings::default();
            changed = true;
        } else {
            if auto_heading && settings.heading.as_deref() != Some(new_name.as_str()) {
                settings.heading = Some(new_name.clone());
                changed = true;
            }
            if settings.subheading.as_deref() == Some(inspected.path.as_str()) {
                settings.subheading = None;
                changed = true;
            }
            if settings.button_label.as_deref() == Some("Comprar ahora") {
                settings.button_label = None;
                changed = true;
            }
        }
        if changed {
            let settings_json = serde_json::to_string(&settings)
                .map_err(|_| AppError::validation("No se pudo actualizar la sección del tema."))?;
            updates.push(ThemeSectionRecord {
                id: section.id,
                project_id: section.project_id,
                section_key: section.section_key,
                name: new_name,
                kind: section.kind,
                enabled: section.enabled,
                order_index: section.order_index,
                settings_json,
            });
        }
    }
    db.with_conn(|conn| {
        for record in &updates {
            theme_model_repo::update_section(conn, record, &now)?;
        }
        Ok(())
    })
}

fn build_model(db: &AppDatabase, project_id: &str) -> Result<ThemeModelDto, AppError> {
    db.with_conn(|conn| {
        Ok(ThemeModelDto {
            project_id: project_id.to_string(),
            pages: theme_model_repo::list_pages(conn, project_id)?,
            sections: theme_model_repo::list_sections(conn, project_id)?,
            tokens: theme_model_repo::list_tokens(conn, project_id)?,
        })
    })
}

pub fn load_theme_model(db: &AppDatabase, project_id: &str) -> Result<ThemeModelDto, AppError> {
    let project = db
        .with_conn(|conn| projects_repo::find_by_id(conn, project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;

    let current = build_model(db, project_id)?;
    if current.tokens.is_empty() {
        let primary = if project.platform == Platform::Shopify {
            "#15803d"
        } else {
            "#2563eb"
        };
        seed_tokens(db, project_id, primary)?;
    }
    if current.pages.is_empty() || current.sections.is_empty() {
        match project.platform {
            Platform::Shopify => seed_from_shopify(db, project_id)?,
            Platform::Tiendanube => seed_from_tiendanube(db, project_id)?,
        }
    } else if project.platform == Platform::Shopify {
        repair_shopify_sections(db, project_id)?;
    }
    build_model(db, project_id)
}

pub fn update_theme_section(
    db: &AppDatabase,
    input: UpdateThemeSectionInput,
) -> Result<ThemeSectionDto, AppError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::validation(
            "El nombre de la sección es obligatorio.",
        ));
    }
    if name.chars().count() > 120 {
        return Err(AppError::validation(
            "El nombre de la sección no puede superar 120 caracteres.",
        ));
    }
    let settings = validate_settings(input.settings)?;
    let existing = db
        .with_conn(|conn| theme_model_repo::find_section(conn, &input.id))?
        .ok_or_else(|| AppError::validation("No se encontró la sección del tema."))?;
    let settings_json = serde_json::to_string(&settings)
        .map_err(|_| AppError::validation("No se pudo guardar la configuración de la sección."))?;
    let record = ThemeSectionRecord {
        id: existing.id.clone(),
        project_id: existing.project_id.clone(),
        section_key: existing.section_key.clone(),
        name: name.to_string(),
        kind: existing.kind.clone(),
        enabled: input.enabled,
        order_index: existing.order_index,
        settings_json,
    };
    let now = now_iso();
    db.with_conn(|conn| theme_model_repo::update_section(conn, &record, &now))?;
    db.with_conn(|conn| theme_model_repo::find_section(conn, &input.id))?
        .ok_or_else(|| AppError::validation("No se encontró la sección del tema."))
}

pub fn update_design_token(
    db: &AppDatabase,
    input: UpdateDesignTokenInput,
) -> Result<DesignTokenDto, AppError> {
    let value = input.value.trim();
    if value.is_empty() {
        return Err(AppError::validation("El valor del token es obligatorio."));
    }
    if value.chars().count() > 80 {
        return Err(AppError::validation(
            "El valor del token no puede superar 80 caracteres.",
        ));
    }
    let existing = db
        .with_conn(|conn| theme_model_repo::find_token(conn, &input.id))?
        .ok_or_else(|| AppError::validation("No se encontró el token de diseño."))?;
    let now = now_iso();
    db.with_conn(|conn| theme_model_repo::update_token(conn, &existing.id, value, &now))?;
    Ok(DesignTokenDto {
        value: value.to_string(),
        ..existing
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::project_service::{self, CreateProjectInput};
    use std::fs;
    use std::path::Path;
    use tempfile::tempdir;

    fn write(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    fn fixture(root: &Path) {
        write(
            &root.join("layout/theme.liquid"),
            "<html><body>{{ content }}</body></html>",
        );
        write(
            &root.join("sections/hero.liquid"),
            "<section>Hero</section>{% schema %}{\"name\":\"Hero Banner\",\"settings\":[{\"type\":\"text\"}],\"blocks\":[]}{% endschema %}",
        );
        write(&root.join("templates/index.json"), "{}");
        write(
            &root.join("config/settings_schema.json"),
            r#"[{"name":"theme_info","theme_name":"Dawn Test"}]"#,
        );
    }

    fn create_project(db: &AppDatabase, path: &Path, platform: Platform) -> String {
        project_service::create_project(
            db,
            CreateProjectInput {
                name: "Tema".into(),
                description: None,
                platform,
                theme_path: path.to_string_lossy().to_string(),
            },
        )
        .unwrap()
        .id
    }

    #[test]
    fn seeds_theme_model_from_shopify_and_persists_edits() {
        let dir = tempdir().unwrap();
        fixture(dir.path());
        let db = AppDatabase::open_in_memory().unwrap();
        let pid = create_project(&db, dir.path(), Platform::Shopify);

        let model = load_theme_model(&db, &pid).unwrap();
        assert_eq!(model.pages.len(), 1);
        assert_eq!(model.pages[0].template_key, "index");
        assert_eq!(model.sections.len(), 1);
        let section = &model.sections[0];
        assert_eq!(section.name, "Hero Banner");
        assert_eq!(section.settings.heading, None);
        assert_eq!(model.tokens.len(), 5);

        let updated = update_theme_section(
            &db,
            UpdateThemeSectionInput {
                id: section.id.clone(),
                name: "Hero editado".into(),
                enabled: false,
                settings: ThemeSectionSettings {
                    heading: Some("Nuevo título".into()),
                    subheading: Some("  ".into()),
                    button_label: Some("Comprar".into()),
                    background_color: Some("#000000".into()),
                    text_color: Some("#ffffff".into()),
                },
            },
        )
        .unwrap();
        assert_eq!(updated.name, "Hero editado");
        assert!(!updated.enabled);
        assert_eq!(updated.settings.heading.as_deref(), Some("Nuevo título"));
        assert_eq!(updated.settings.subheading, None);

        let token = &model.tokens[0];
        let updated_token = update_design_token(
            &db,
            UpdateDesignTokenInput {
                id: token.id.clone(),
                value: "#111111".into(),
            },
        )
        .unwrap();
        assert_eq!(updated_token.value, "#111111");

        // Una segunda carga no duplica filas ni sobreescribe ediciones.
        let again = load_theme_model(&db, &pid).unwrap();
        assert_eq!(again.pages.len(), 1);
        assert_eq!(again.sections.len(), 1);
        assert_eq!(again.sections[0].name, "Hero editado");
        assert_eq!(again.tokens[0].value, "#111111");
    }

    #[test]
    fn repairs_auto_seeded_names_buttons_and_paths() {
        let dir = tempdir().unwrap();
        fixture(dir.path());
        write(
            &dir.path().join("sections/translated.liquid"),
            "{% schema %}{\"name\":\"t:sections.translated.name\",\"settings\":[]}{% endschema %}",
        );
        write(
            &dir.path().join("locales/es.schema.json"),
            r#"{"sections":{"translated":{"name":"Traducida"}}}"#,
        );
        let db = AppDatabase::open_in_memory().unwrap();
        let pid = create_project(&db, dir.path(), Platform::Shopify);
        let seeded = load_theme_model(&db, &pid).unwrap();
        let translated = seeded
            .sections
            .iter()
            .find(|s| s.section_key == "translated")
            .unwrap();
        assert_eq!(translated.name, "Traducida");
        assert_eq!(translated.settings.button_label, None);

        // Simula una fila sembrada con la versión anterior (clave t:, ruta y CTA por defecto).
        let now = now_iso();
        let old_settings = ThemeSectionSettings {
            heading: Some("t:sections.translated.name".into()),
            subheading: Some("sections/translated.liquid".into()),
            button_label: Some("Comprar ahora".into()),
            background_color: Some("#ffffff".into()),
            text_color: Some("#0f172a".into()),
        };
        db.with_conn(|conn| {
            theme_model_repo::update_section(
                conn,
                &ThemeSectionRecord {
                    id: translated.id.clone(),
                    project_id: pid.clone(),
                    section_key: "translated".into(),
                    name: "t:sections.translated.name".into(),
                    kind: "shopify".into(),
                    enabled: true,
                    order_index: translated.order_index,
                    settings_json: serde_json::to_string(&old_settings).unwrap(),
                },
                &now,
            )
        })
        .unwrap();

        let repaired = load_theme_model(&db, &pid).unwrap();
        let fixed = repaired
            .sections
            .iter()
            .find(|s| s.section_key == "translated")
            .unwrap();
        assert_eq!(fixed.name, "Traducida");
        assert_eq!(fixed.settings.heading, None);
        assert_eq!(fixed.settings.subheading, None);
        assert_eq!(fixed.settings.button_label, None);
    }

    #[test]
    fn rejects_invalid_updates_and_missing_project() {
        let dir = tempdir().unwrap();
        fixture(dir.path());
        let db = AppDatabase::open_in_memory().unwrap();
        let pid = create_project(&db, dir.path(), Platform::Shopify);
        assert!(matches!(
            load_theme_model(&db, "nope"),
            Err(AppError::ProjectNotFound(_))
        ));
        let model = load_theme_model(&db, &pid).unwrap();
        let sid = &model.sections[0].id;
        assert!(matches!(
            update_theme_section(
                &db,
                UpdateThemeSectionInput {
                    id: sid.clone(),
                    name: " ".into(),
                    enabled: true,
                    settings: ThemeSectionSettings::default(),
                }
            ),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            update_design_token(
                &db,
                UpdateDesignTokenInput {
                    id: model.tokens[0].id.clone(),
                    value: "  ".into(),
                }
            ),
            Err(AppError::Validation(_))
        ));
    }
}
