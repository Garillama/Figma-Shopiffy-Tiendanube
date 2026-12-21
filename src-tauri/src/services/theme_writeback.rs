//! Aplica el modelo de Theme Studio sobre los archivos reales del tema.
//!
//! - Actualiza nombres de secciones (si no usan claves de traducción `t:`).
//! - Actualiza settings de instancias de secciones en los JSON templates.
//! - Genera tokens CSS y manifiesto; en Shopify inyecta el enlace al CSS en el layout.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::db::projects_repo::{self, Platform, ProjectDto};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::{json_tolerant, theme_model};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyThemeModelInput {
    pub project_id: String,
    pub template_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ApplyThemeModelResultDto {
    pub project_id: String,
    pub template_path: Option<String>,
    pub sections_updated: usize,
    pub template_instances_updated: usize,
    pub settings_updated: usize,
    pub tokens_css_written: bool,
    pub manifest_written: bool,
    pub files_changed: Vec<String>,
}

#[derive(Debug, Clone)]
struct SettingDef {
    id: String,
    kind: String,
    label: String,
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
        "token".to_string()
    } else {
        slug
    }
}

fn extract_schema(content: &str) -> Option<&str> {
    let tags = [
        ("{% schema %}", "{% endschema %}"),
        ("{%- schema -%}", "{%- endschema -%}"),
        ("{%schema%}", "{%endschema%}"),
    ];
    for (start_tag, end_tag) in tags {
        let Some(start) = content.find(start_tag) else {
            continue;
        };
        let rest = &content[start + start_tag.len()..];
        let Some(end) = rest.find(end_tag) else {
            continue;
        };
        return Some(rest[..end].trim());
    }
    None
}

fn parse_settings(file: &Path) -> Vec<SettingDef> {
    let Ok(content) = fs::read_to_string(file) else {
        return vec![];
    };
    let Some(schema_text) = extract_schema(&content) else {
        return vec![];
    };
    let Some(schema) = json_tolerant::parse_json_tolerant(schema_text) else {
        return vec![];
    };
    let Some(settings) = schema.get("settings").and_then(Value::as_array) else {
        return vec![];
    };
    settings
        .iter()
        .filter_map(|item| {
            let id = item.get("id").and_then(Value::as_str)?.trim();
            if id.is_empty() {
                return None;
            }
            let kind = item.get("type").and_then(Value::as_str)?.trim().to_string();
            let label = item
                .get("label")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            Some(SettingDef {
                id: id.to_string(),
                kind,
                label,
            })
        })
        .collect()
}

fn update_schema_name_preserving_translation(content: &str, new_name: &str) -> Option<String> {
    let tags = [
        ("{% schema %}", "{% endschema %}"),
        ("{%- schema -%}", "{%- endschema -%}"),
        ("{%schema%}", "{%endschema%}"),
    ];
    for (start_tag, end_tag) in tags {
        let Some(start) = content.find(start_tag) else {
            continue;
        };
        let content_start = start + start_tag.len();
        let rest = &content[content_start..];
        let Some(end) = rest.find(end_tag) else {
            continue;
        };
        let mut schema: Value = json_tolerant::parse_json_tolerant(rest[..end].trim())?;
        let current_name = schema.get("name").and_then(Value::as_str).unwrap_or("");
        if current_name.trim_start().starts_with("t:") || current_name == new_name {
            return None;
        }
        let obj = schema.as_object_mut()?;
        obj.insert("name".to_string(), json!(new_name));
        let serialized = serde_json::to_string_pretty(&schema).ok()?;
        let mut out = String::new();
        out.push_str(&content[..content_start]);
        out.push('\n');
        out.push_str(&serialized);
        out.push('\n');
        out.push_str(&rest[end..]);
        return Some(out);
    }
    None
}

fn collect_template_json(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_dir() {
            collect_template_json(&path, base, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("json") {
            if let Ok(rel) = path.strip_prefix(base) {
                out.push((rel.to_string_lossy().replace('\\', "/"), path));
            }
        }
    }
}

fn template_files(
    root: &Path,
    template_id: Option<&str>,
) -> Result<Vec<(String, PathBuf)>, AppError> {
    let templates_root = root.join("templates");
    if let Some(id) = template_id.map(str::trim).filter(|id| !id.is_empty()) {
        if id.contains("..")
            || id.starts_with('/')
            || !id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/'))
        {
            return Err(AppError::validation("Identificador de plantilla inválido."));
        }
        let path = templates_root.join(format!("{id}.json"));
        if !path.is_file() {
            return Err(AppError::validation(format!(
                "No se encontró la plantilla 'templates/{id}.json'."
            )));
        }
        Ok(vec![(format!("templates/{id}.json"), path)])
    } else {
        let mut files = Vec::new();
        collect_template_json(&templates_root, root, &mut files);
        files.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(files)
    }
}

fn is_text_kind(kind: &str) -> bool {
    matches!(
        kind,
        "text" | "textarea" | "richtext" | "inline_richtext" | "html"
    )
}

fn find_setting_id(defs: &[SettingDef], field: &str, used: &mut Vec<String>) -> Option<String> {
    let exact_candidates: &[&str] = match field {
        "heading" => &["heading", "title", "section_heading", "heading_text"],
        "subheading" => &[
            "subheading",
            "subtitle",
            "body",
            "description",
            "text",
            "content",
        ],
        "button_label" => &["button_label", "button_text", "primary_label", "cta_label"],
        "background_color" => &["bg_color", "background_color", "background", "bg"],
        "text_color" => &["text_color", "color_texto", "textcolor"],
        _ => &[],
    };
    let allowed = |def: &SettingDef| -> bool {
        if used.iter().any(|id| id == &def.id) {
            return false;
        }
        match field {
            "background_color" | "text_color" => def.kind == "color",
            _ => is_text_kind(&def.kind),
        }
    };
    let exact = defs.iter().find(|def| {
        allowed(def)
            && exact_candidates
                .iter()
                .any(|c| def.id.eq_ignore_ascii_case(c))
    });
    if let Some(def) = exact {
        used.push(def.id.clone());
        return Some(def.id.clone());
    }
    let keywords: &[&str] = match field {
        "heading" => &["heading", "title", "titulo", "título"],
        "subheading" => &[
            "subhead", "subtitle", "body", "descrip", "texto", "text", "content",
        ],
        "button_label" => &[
            "button", "btn", "cta", "boton", "botón", "label", "etiqueta",
        ],
        "background_color" => &["background", "bg", "fondo", "surface"],
        "text_color" => &["text", "texto", "foreground"],
        _ => &[],
    };
    let found = defs.iter().find(|def| {
        if !allowed(def) {
            return false;
        }
        let id = def.id.to_ascii_lowercase();
        let label = def.label.to_ascii_lowercase();
        keywords
            .iter()
            .any(|kw| id.contains(kw) || label.contains(kw))
    });
    found.map(|def| {
        used.push(def.id.clone());
        def.id.clone()
    })
}

fn apply_section_settings(
    model_section: &crate::db::theme_model_repo::ThemeSectionDto,
    defs: &[SettingDef],
    settings_obj: &mut serde_json::Map<String, Value>,
) -> usize {
    let values = [
        ("heading", model_section.settings.heading.as_deref()),
        ("subheading", model_section.settings.subheading.as_deref()),
        (
            "button_label",
            model_section.settings.button_label.as_deref(),
        ),
        (
            "background_color",
            model_section.settings.background_color.as_deref(),
        ),
        ("text_color", model_section.settings.text_color.as_deref()),
    ];
    let mut used = Vec::new();
    let mut updated = 0usize;
    for (field, value) in values {
        let Some(value) = value.map(str::trim).filter(|v| !v.is_empty()) else {
            continue;
        };
        let Some(setting_id) = find_setting_id(defs, field, &mut used) else {
            continue;
        };
        let new_value = Value::String(value.to_string());
        if settings_obj.get(&setting_id) != Some(&new_value) {
            settings_obj.insert(setting_id, new_value);
            updated += 1;
        }
    }
    updated
}

fn load_project(db: &AppDatabase, project_id: &str) -> Result<ProjectDto, AppError> {
    db.with_conn(|conn| projects_repo::find_by_id(conn, project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))
}

fn tokens_css(model: &crate::services::theme_model::ThemeModelDto) -> String {
    let mut css = String::from(":root {\n");
    for token in &model.tokens {
        css.push_str(&format!(
            "  --ts-{}: {};\n",
            slugify(&token.name),
            token.value.trim()
        ));
    }
    css.push_str("}\n");
    css
}

fn inject_shopify_tokens_link(layout_path: &Path) -> Result<bool, AppError> {
    if !layout_path.is_file() {
        return Ok(false);
    }
    let content = fs::read_to_string(layout_path).map_err(|_| AppError::Storage)?;
    if content.contains("theme-studio-tokens.css") {
        return Ok(false);
    }
    let Some(index) = content.find("</head>") else {
        return Ok(false);
    };
    let mut updated = String::new();
    updated.push_str(&content[..index]);
    updated.push_str(
        "  <link rel=\"stylesheet\" href=\"{{ 'theme-studio-tokens.css' | asset_url }}\">\n",
    );
    updated.push_str(&content[index..]);
    fs::write(layout_path, updated).map_err(|_| AppError::Storage)?;
    Ok(true)
}

pub fn apply_theme_model_to_source(
    db: &AppDatabase,
    input: ApplyThemeModelInput,
) -> Result<ApplyThemeModelResultDto, AppError> {
    let project = load_project(db, &input.project_id)?;
    let root = PathBuf::from(&project.theme_path);
    if !root.is_dir() {
        return Err(AppError::folder_not_found(
            "La carpeta del tema ya no existe en esa ubicación.",
        ));
    }
    let model = theme_model::load_theme_model(db, &input.project_id)?;
    let section_ext = match project.platform {
        Platform::Shopify => "liquid",
        Platform::Tiendanube => "tpl",
    };
    let mut files_changed: Vec<String> = Vec::new();
    let mut sections_updated = 0usize;
    let mut schema_defs: HashMap<String, Vec<SettingDef>> = HashMap::new();

    for section in &model.sections {
        let section_path = root
            .join("sections")
            .join(format!("{}.{section_ext}", section.section_key));
        if section_path.is_file() {
            schema_defs.insert(section.section_key.clone(), parse_settings(&section_path));
            if let Ok(content) = fs::read_to_string(&section_path) {
                if let Some(updated) =
                    update_schema_name_preserving_translation(&content, &section.name)
                {
                    fs::write(&section_path, updated).map_err(|_| AppError::Storage)?;
                    sections_updated += 1;
                    files_changed.push(format!("sections/{}.{section_ext}", section.section_key));
                }
            }
        }
    }

    let templates = template_files(&root, input.template_id.as_deref())?;
    let mut template_instances_updated = 0usize;
    let mut settings_updated = 0usize;
    let mut template_path_reported: Option<String> = None;
    for (relative, path) in templates {
        let raw = fs::read_to_string(&path).map_err(|_| AppError::Storage)?;
        let Some(mut value) = json_tolerant::parse_json_tolerant(&raw) else {
            continue;
        };
        let mut template_changed = false;
        if let Some(sections_obj) = value.get_mut("sections").and_then(Value::as_object_mut) {
            for instance in sections_obj.values_mut() {
                let Some(obj) = instance.as_object_mut() else {
                    continue;
                };
                let Some(section_type) =
                    obj.get("type").and_then(Value::as_str).map(str::to_string)
                else {
                    continue;
                };
                let Some(model_section) = model
                    .sections
                    .iter()
                    .find(|section| section.section_key == section_type)
                else {
                    continue;
                };
                let defs = schema_defs.get(&section_type).cloned().unwrap_or_default();
                let settings_value = obj
                    .entry("settings".to_string())
                    .or_insert_with(|| json!({}));
                if !settings_value.is_object() {
                    *settings_value = json!({});
                }
                let settings_obj = settings_value.as_object_mut().unwrap();
                let updated = apply_section_settings(model_section, &defs, settings_obj);
                let mut instance_changed = updated > 0;
                settings_updated += updated;
                if !model_section.enabled
                    && obj.get("disabled").and_then(Value::as_bool) != Some(true)
                {
                    obj.insert("disabled".to_string(), json!(true));
                    instance_changed = true;
                }
                if instance_changed {
                    template_changed = true;
                    template_instances_updated += 1;
                }
            }
        }
        if template_changed {
            let serialized = serde_json::to_string_pretty(&value).map_err(|_| {
                AppError::validation("No se pudo serializar la plantilla del tema.")
            })?;
            fs::write(&path, format!("{serialized}\n")).map_err(|_| AppError::Storage)?;
            files_changed.push(relative.clone());
            if template_path_reported.is_none() {
                template_path_reported = Some(relative);
            }
        }
    }

    let mut tokens_css_written = false;
    if !model.tokens.is_empty() {
        let css_relative = match project.platform {
            Platform::Shopify => "assets/theme-studio-tokens.css",
            Platform::Tiendanube => "static/css/theme-studio-tokens.css",
        };
        let css_path = root.join(css_relative);
        if let Some(parent) = css_path.parent() {
            fs::create_dir_all(parent).map_err(|_| AppError::Storage)?;
        }
        fs::write(&css_path, tokens_css(&model)).map_err(|_| AppError::Storage)?;
        tokens_css_written = true;
        files_changed.push(css_relative.to_string());
        if project.platform == Platform::Shopify
            && inject_shopify_tokens_link(&root.join("layout").join("theme.liquid"))?
        {
            files_changed.push("layout/theme.liquid".to_string());
        }
    }

    let manifest_path = root.join("config").join("theme_studio.json");
    if let Some(parent) = manifest_path.parent() {
        fs::create_dir_all(parent).map_err(|_| AppError::Storage)?;
    }
    let manifest = serde_json::to_string_pretty(&model)
        .map_err(|_| AppError::validation("No se pudo serializar el modelo."))?;
    fs::write(&manifest_path, format!("{manifest}\n")).map_err(|_| AppError::Storage)?;
    files_changed.push("config/theme_studio.json".to_string());
    files_changed.sort();
    files_changed.dedup();

    Ok(ApplyThemeModelResultDto {
        project_id: input.project_id,
        template_path: template_path_reported,
        sections_updated,
        template_instances_updated,
        settings_updated,
        tokens_css_written,
        manifest_written: true,
        files_changed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::project_service::{self, CreateProjectInput};
    use crate::services::theme_model::UpdateThemeSectionInput;
    use tempfile::tempdir;

    fn write(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    fn shopify_fixture(root: &Path) {
        write(
            &root.join("layout/theme.liquid"),
            "<html><head><title>x</title></head><body></body></html>",
        );
        write(
            &root.join("sections/hero.liquid"),
            "{% schema %}{\n  \"name\": \"Hero Original\",\n  \"settings\": [\n    {\"type\":\"text\",\"id\":\"heading\",\"label\":\"Título\"},\n    {\"type\":\"textarea\",\"id\":\"body\",\"label\":\"Texto\"},\n    {\"type\":\"text\",\"id\":\"button_label\",\"label\":\"Botón\"},\n    {\"type\":\"color\",\"id\":\"background_color\",\"label\":\"Fondo\"},\n    {\"type\":\"color\",\"id\":\"text_color\",\"label\":\"Texto color\"}\n  ]\n}{% endschema %}",
        );
        write(
            &root.join("templates/index.json"),
            "{\n  \"sections\": {\n    \"main\": {\n      \"type\": \"hero\",\n      \"settings\": {\"heading\": \"Viejo\"}\n    }\n  },\n  \"order\": [\"main\"]\n}",
        );
        write(
            &root.join("templates/product.json"),
            "{\n  \"sections\": {\n    \"main\": {\n      \"type\": \"hero\",\n      \"settings\": {\"heading\": \"Producto viejo\"}\n    }\n  },\n  \"order\": [\"main\"]\n}",
        );
        write(
            &root.join("config/settings_schema.json"),
            r#"[{"name":"theme_info","theme_name":"Test"}]"#,
        );
    }

    #[test]
    fn applies_section_changes_to_selected_template_and_tokens() {
        let dir = tempdir().unwrap();
        shopify_fixture(dir.path());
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
        let model = theme_model::load_theme_model(&db, &p.id).unwrap();
        let section = &model.sections[0];
        let settings = crate::db::theme_model_repo::ThemeSectionSettings {
            heading: Some("Nuevo título".into()),
            subheading: Some("Nuevo subtítulo".into()),
            button_label: Some("Comprar".into()),
            background_color: Some("#111111".into()),
            text_color: Some("#ffffff".into()),
        };
        theme_model::update_theme_section(
            &db,
            UpdateThemeSectionInput {
                id: section.id.clone(),
                name: "Hero Aplicado".into(),
                enabled: true,
                settings,
            },
        )
        .unwrap();

        let result = apply_theme_model_to_source(
            &db,
            ApplyThemeModelInput {
                project_id: p.id.clone(),
                template_id: Some("index".into()),
            },
        )
        .unwrap();
        assert_eq!(result.sections_updated, 1);
        assert_eq!(result.template_instances_updated, 1);
        assert_eq!(result.settings_updated, 5);
        assert!(result.tokens_css_written);
        assert_eq!(
            result.template_path.as_deref(),
            Some("templates/index.json")
        );

        let section_content = fs::read_to_string(dir.path().join("sections/hero.liquid")).unwrap();
        assert!(section_content.contains("Hero Aplicado"));
        let index: Value = json_tolerant::parse_json_tolerant(
            &fs::read_to_string(dir.path().join("templates/index.json")).unwrap(),
        )
        .unwrap();
        let settings = &index["sections"]["main"]["settings"];
        assert_eq!(settings["heading"], "Nuevo título");
        assert_eq!(settings["body"], "Nuevo subtítulo");
        assert_eq!(settings["button_label"], "Comprar");
        assert_eq!(settings["background_color"], "#111111");
        assert_eq!(settings["text_color"], "#ffffff");
        let product: Value = json_tolerant::parse_json_tolerant(
            &fs::read_to_string(dir.path().join("templates/product.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            product["sections"]["main"]["settings"]["heading"],
            "Producto viejo"
        );
        assert!(dir.path().join("assets/theme-studio-tokens.css").is_file());
        assert!(dir.path().join("config/theme_studio.json").is_file());
        let layout = fs::read_to_string(dir.path().join("layout/theme.liquid")).unwrap();
        assert!(layout.contains("theme-studio-tokens.css"));
    }

    #[test]
    fn tiendanube_writeback_and_invalid_template() {
        let dir = tempdir().unwrap();
        write(
            &dir.path().join("layouts/layout.tpl"),
            "<html>{% template_content %}</html>",
        );
        write(
            &dir.path().join("sections/hero.tpl"),
            "{% schema %}{\"name\":\"Hero TN\",\"settings\":[{\"id\":\"heading\",\"type\":\"text\"}]}{% endschema %}",
        );
        write(
            &dir.path().join("templates/pages/home.json"),
            "{\"sections\":{\"s1\":{\"type\":\"hero\",\"settings\":{\"heading\":\"Old\"}}},\"order\":[\"s1\"]}",
        );
        write(&dir.path().join("config/settings_schema.json"), "{}");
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
        let model = theme_model::load_theme_model(&db, &p.id).unwrap();
        let section = &model.sections[0];
        theme_model::update_theme_section(
            &db,
            UpdateThemeSectionInput {
                id: section.id.clone(),
                name: "Hero TN Nuevo".into(),
                enabled: true,
                settings: crate::db::theme_model_repo::ThemeSectionSettings {
                    heading: Some("Nuevo".into()),
                    ..Default::default()
                },
            },
        )
        .unwrap();
        let result = apply_theme_model_to_source(
            &db,
            ApplyThemeModelInput {
                project_id: p.id.clone(),
                template_id: Some("pages/home".into()),
            },
        )
        .unwrap();
        assert_eq!(result.template_instances_updated, 1);
        assert!(dir
            .path()
            .join("static/css/theme-studio-tokens.css")
            .is_file());
        assert!(matches!(
            apply_theme_model_to_source(
                &db,
                ApplyThemeModelInput {
                    project_id: p.id.clone(),
                    template_id: Some("../x".into()),
                }
            ),
            Err(AppError::Validation(_))
        ));
    }
}
