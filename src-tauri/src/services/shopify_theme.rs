//! Inspección de solo lectura de temas locales de Shopify.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

use crate::db::projects_repo::{self, Platform, ProjectDto};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::json_tolerant;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ShopifySectionDto {
    pub id: String,
    pub name: String,
    pub path: String,
    pub schema_valid: bool,
    pub settings_count: usize,
    pub blocks_count: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ShopifyTemplateDto {
    pub id: String,
    pub kind: String,
    pub path: String,
    pub sections: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ShopifyThemeInspectionDto {
    pub project_id: String,
    pub valid: bool,
    pub theme_root: String,
    pub theme_name: Option<String>,
    pub theme_version: Option<String>,
    pub theme_author: Option<String>,
    pub has_settings_schema: bool,
    pub layouts: Vec<String>,
    pub sections: Vec<ShopifySectionDto>,
    pub templates: Vec<ShopifyTemplateDto>,
    pub snippets_count: usize,
    pub assets_count: usize,
    pub warnings: Vec<String>,
}

fn files_in_dir(dir: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return vec![];
    };
    let mut files: Vec<(String, PathBuf)> = entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_file() {
                return None;
            }
            let name = path.file_name()?.to_str()?.to_string();
            Some((name, path))
        })
        .collect();
    files.sort_by(|a, b| a.0.cmp(&b.0));
    files
}

fn extract_tagged_block<'a>(content: &'a str, tag: &str) -> Option<&'a str> {
    let starts = [
        format!("{{% {tag} %}}"),
        format!("{{%- {tag} -%}}"),
        format!("{{%{tag}%}}"),
    ];
    let (start_pos, start_len) = starts
        .iter()
        .filter_map(|needle| content.find(needle).map(|pos| (pos, needle.len())))
        .min_by_key(|(pos, _)| *pos)?;
    let rest = &content[start_pos + start_len..];
    let ends = [
        format!("{{% end{tag} %}}"),
        format!("{{%- end{tag} -%}}"),
        format!("{{%end{tag}%}}"),
    ];
    let end_pos = ends.iter().filter_map(|needle| rest.find(needle)).min()?;
    Some(rest[..end_pos].trim())
}

fn parse_section(
    id: &str,
    path_label: &str,
    content: Option<&str>,
    translations: &[Value],
    warnings: &mut Vec<String>,
) -> ShopifySectionDto {
    let Some(content) = content else {
        warnings.push(format!("No se pudo leer la sección \"{path_label}\"."));
        return ShopifySectionDto {
            id: id.to_string(),
            name: id.to_string(),
            path: path_label.to_string(),
            schema_valid: false,
            settings_count: 0,
            blocks_count: 0,
        };
    };
    let schema_text = match extract_tagged_block(content, "schema") {
        Some(text) => text,
        None => {
            warnings.push(format!(
                "La sección \"{path_label}\" no tiene bloque {{% schema %}}."
            ));
            return ShopifySectionDto {
                id: id.to_string(),
                name: id.to_string(),
                path: path_label.to_string(),
                schema_valid: false,
                settings_count: 0,
                blocks_count: 0,
            };
        }
    };
    match json_tolerant::parse_json_tolerant(schema_text) {
        Some(schema) => ShopifySectionDto {
            id: id.to_string(),
            name: schema
                .get("name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|raw| resolve_translation(raw, translations).unwrap_or_else(|| id.to_string()))
                .unwrap_or_else(|| id.to_string()),
            path: path_label.to_string(),
            schema_valid: true,
            settings_count: schema
                .get("settings")
                .and_then(Value::as_array)
                .map_or(0, Vec::len),
            blocks_count: schema
                .get("blocks")
                .and_then(Value::as_array)
                .map_or(0, Vec::len),
        },
        None => {
            warnings.push(format!(
                "El schema de la sección \"{path_label}\" no es JSON válido."
            ));
            ShopifySectionDto {
                id: id.to_string(),
                name: id.to_string(),
                path: path_label.to_string(),
                schema_valid: false,
                settings_count: 0,
                blocks_count: 0,
            }
        }
    }
}

fn load_schema_translations(root: &Path) -> Vec<Value> {
    let dir = root.join("locales");
    let Ok(entries) = fs::read_dir(&dir) else {
        return vec![];
    };
    let mut files: Vec<(String, PathBuf)> = entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?.to_string();
            (path.is_file() && name.ends_with(".schema.json")).then_some((name, path))
        })
        .collect();
    let priority = |name: &str| match name {
        "es.schema.json" => 0,
        "es.default.schema.json" => 1,
        "en.default.schema.json" => 2,
        "en.schema.json" => 3,
        _ => 4,
    };
    files.sort_by(|a, b| {
        priority(&a.0)
            .cmp(&priority(&b.0))
            .then_with(|| a.0.cmp(&b.0))
    });
    files
        .into_iter()
        .filter_map(|(_, path)| fs::read_to_string(path).ok())
        .filter_map(|raw| json_tolerant::parse_json_tolerant(&raw))
        .collect()
}

fn resolve_translation(raw: &str, translations: &[Value]) -> Option<String> {
    let Some(key) = raw.strip_prefix("t:") else {
        let trimmed = raw.trim();
        return (!trimmed.is_empty()).then(|| trimmed.to_string());
    };
    for locale in translations {
        let mut current = Some(locale);
        for part in key.split('.') {
            current = current.and_then(|value| value.get(part));
            if current.is_none() {
                break;
            }
        }
        if let Some(text) = current.and_then(Value::as_str) {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

fn theme_info_from_settings_schema(
    path: &Path,
    warnings: &mut Vec<String>,
) -> (Option<String>, Option<String>, Option<String>) {
    let Ok(raw) = fs::read_to_string(path) else {
        warnings.push("No se pudo leer config/settings_schema.json.".to_string());
        return (None, None, None);
    };
    let parsed: Value = match json_tolerant::parse_json_tolerant(&raw) {
        Some(value) => value,
        None => {
            warnings.push("config/settings_schema.json no contiene JSON válido.".to_string());
            return (None, None, None);
        }
    };
    let items = parsed.as_array().cloned().unwrap_or_default();
    let info = items.iter().find(|item| {
        item.get("name").and_then(Value::as_str) == Some("theme_info")
            || item.get("theme_name").and_then(Value::as_str).is_some()
    });
    let Some(info) = info else {
        return (None, None, None);
    };
    let text = |key: &str| {
        info.get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    (
        text("theme_name"),
        text("theme_version"),
        text("theme_author"),
    )
}

fn template_sections_from_content(content: &str) -> Vec<String> {
    let Some(value) = json_tolerant::parse_json_tolerant(content) else {
        return vec![];
    };
    let Some(sections) = value.get("sections").and_then(Value::as_object) else {
        return vec![];
    };
    let mut ordered: Vec<String> = Vec::new();
    if let Some(order) = value.get("order").and_then(Value::as_array) {
        for item in order {
            if let Some(id) = item.as_str() {
                if let Some(section) = sections.get(id) {
                    if let Some(kind) = section.get("type").and_then(Value::as_str) {
                        if !kind.trim().is_empty() {
                            ordered.push(kind.trim().to_string());
                        }
                    }
                }
            }
        }
    }
    if ordered.is_empty() {
        for section in sections.values() {
            if let Some(kind) = section.get("type").and_then(Value::as_str) {
                if !kind.trim().is_empty() {
                    ordered.push(kind.trim().to_string());
                }
            }
        }
    }
    ordered
}

pub fn inspect_shopify_theme_path(
    project_id: &str,
    theme_path: &Path,
) -> Result<ShopifyThemeInspectionDto, AppError> {
    if !theme_path.is_dir() {
        return Err(AppError::folder_not_found(
            "La carpeta del tema ya no existe en esa ubicación.",
        ));
    }
    let theme_root = fs::canonicalize(theme_path)
        .unwrap_or_else(|_| theme_path.to_path_buf())
        .to_string_lossy()
        .to_string();
    let mut warnings: Vec<String> = Vec::new();

    let layouts: Vec<String> = files_in_dir(&theme_path.join("layout"))
        .into_iter()
        .filter(|(name, _)| name.ends_with(".liquid"))
        .map(|(name, _)| format!("layout/{name}"))
        .collect();
    let has_theme_layout = layouts.iter().any(|path| path == "layout/theme.liquid")
        || layouts.iter().any(|path| path == "layout.liquid");
    if !has_theme_layout {
        warnings.push(
            "No se encontró layout/theme.liquid; no parece un tema Shopify válido.".to_string(),
        );
    }

    let translations = load_schema_translations(theme_path);
    let sections: Vec<ShopifySectionDto> = files_in_dir(&theme_path.join("sections"))
        .into_iter()
        .filter(|(name, _)| name.ends_with(".liquid"))
        .map(|(name, path)| {
            let id = Path::new(&name)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(&name)
                .to_string();
            let content = fs::read_to_string(&path).ok();
            parse_section(
                &id,
                &format!("sections/{name}"),
                content.as_deref(),
                &translations,
                &mut warnings,
            )
        })
        .collect();
    if sections.is_empty() {
        warnings.push("El tema no contiene secciones en sections/.".to_string());
    }

    let templates: Vec<ShopifyTemplateDto> = files_in_dir(&theme_path.join("templates"))
        .into_iter()
        .filter(|(name, _)| name.ends_with(".json") || name.ends_with(".liquid"))
        .map(|(name, full_path)| {
            let path = Path::new(&name);
            let id = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(&name)
                .to_string();
            let kind = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("liquid")
                .to_string();
            let sections = if kind == "json" {
                fs::read_to_string(&full_path)
                    .map(|content| template_sections_from_content(&content))
                    .unwrap_or_default()
            } else {
                vec![]
            };
            ShopifyTemplateDto {
                id,
                kind,
                path: format!("templates/{name}"),
                sections,
            }
        })
        .collect();

    let snippets_count = files_in_dir(&theme_path.join("snippets"))
        .into_iter()
        .filter(|(name, _)| name.ends_with(".liquid"))
        .count();
    let assets_count = files_in_dir(&theme_path.join("assets")).len();

    let settings_schema_path = theme_path.join("config").join("settings_schema.json");
    let has_settings_schema = settings_schema_path.is_file();
    let (theme_name, theme_version, theme_author) = if has_settings_schema {
        theme_info_from_settings_schema(&settings_schema_path, &mut warnings)
    } else {
        warnings.push("No se encontró config/settings_schema.json.".to_string());
        (None, None, None)
    };

    Ok(ShopifyThemeInspectionDto {
        project_id: project_id.to_string(),
        valid: has_theme_layout,
        theme_root,
        theme_name,
        theme_version,
        theme_author,
        has_settings_schema,
        layouts,
        sections,
        templates,
        snippets_count,
        assets_count,
        warnings,
    })
}

fn load_project(db: &AppDatabase, project_id: &str) -> Result<ProjectDto, AppError> {
    db.with_conn(|conn| projects_repo::find_by_id(conn, project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))
}

pub fn inspect_shopify_theme(
    db: &AppDatabase,
    project_id: &str,
) -> Result<ShopifyThemeInspectionDto, AppError> {
    let project = load_project(db, project_id)?;
    if project.platform != Platform::Shopify {
        return Err(AppError::validation(
            "Este proyecto no es de Shopify; el adaptador de Tiendanube se implementará en una fase posterior.",
        ));
    }
    inspect_shopify_theme_path(&project.id, Path::new(&project.theme_path))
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

    fn make_shopify_fixture(root: &Path) {
        write(
            &root.join("layout/theme.liquid"),
            "<html><body>{{ content }}</body></html>",
        );
        write(
            &root.join("sections/hero.liquid"),
            "<section>Hero</section>{% schema %}{\"name\":\"Hero Banner\",\"settings\":[{\"type\":\"text\"},{\"type\":\"image_picker\"}],\"blocks\":[{\"type\":\"slide\"}]}{% endschema %}",
        );
        write(
            &root.join("sections/broken.liquid"),
            "<div>Broken</div>{% schema %}{not json{% endschema %}",
        );
        write(
            &root.join("templates/index.json"),
            r#"{\"sections\":{\"hero\":{\"type\":\"hero\"}},\"order\":[\"hero\"]}"#,
        );
        write(&root.join("templates/product.liquid"), "<div>Product</div>");
        write(&root.join("snippets/card.liquid"), "<div>Card</div>");
        write(&root.join("assets/theme.css"), "body{}");
        write(&root.join("assets/theme.js"), "console.log('x')");
        write(
            &root.join("config/settings_schema.json"),
            r#"[{"name":"theme_info","theme_name":"Dawn Local","theme_version":"1.0.0","theme_author":"Codefy"}]"#,
        );
    }

    fn make_project(db: &AppDatabase, path: &Path, platform: Platform) -> String {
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
    fn inspects_valid_shopify_theme() {
        let dir = tempdir().unwrap();
        make_shopify_fixture(dir.path());
        let db = AppDatabase::open_in_memory().unwrap();
        let pid = make_project(&db, dir.path(), Platform::Shopify);
        let dto = inspect_shopify_theme(&db, &pid).unwrap();
        assert!(dto.valid);
        assert_eq!(dto.theme_name.as_deref(), Some("Dawn Local"));
        assert_eq!(dto.theme_version.as_deref(), Some("1.0.0"));
        assert_eq!(dto.theme_author.as_deref(), Some("Codefy"));
        assert!(dto.has_settings_schema);
        assert_eq!(dto.layouts, vec!["layout/theme.liquid"]);
        assert_eq!(dto.sections.len(), 2);
        let hero = dto.sections.iter().find(|s| s.id == "hero").unwrap();
        assert_eq!(hero.name, "Hero Banner");
        assert!(hero.schema_valid);
        assert_eq!(hero.settings_count, 2);
        assert_eq!(hero.blocks_count, 1);
        let broken = dto.sections.iter().find(|s| s.id == "broken").unwrap();
        assert!(!broken.schema_valid);
        assert!(dto.warnings.iter().any(|w| w.contains("broken")));
        assert_eq!(dto.templates.len(), 2);
        assert!(dto
            .templates
            .iter()
            .any(|t| t.id == "index" && t.kind == "json"));
        assert_eq!(dto.snippets_count, 1);
        assert_eq!(dto.assets_count, 2);
    }

    #[test]
    fn resolves_schema_translation_keys_and_tolerant_json() {
        let dir = tempdir().unwrap();
        make_shopify_fixture(dir.path());
        write(
            &dir.path().join("sections/translated.liquid"),
            "{% schema %}{\n  \"name\": \"t:sections.translated.name\",\n  \"settings\": [{\"type\":\"text\"},],\n}{% endschema %}",
        );
        write(
            &dir.path().join("locales/es.schema.json"),
            "/* locale */ { \"sections\": { \"translated\": { \"name\": \"Sección Traducida\" }, }, }",
        );
        let db = AppDatabase::open_in_memory().unwrap();
        let pid = make_project(&db, dir.path(), Platform::Shopify);
        let dto = inspect_shopify_theme(&db, &pid).unwrap();
        let translated = dto.sections.iter().find(|s| s.id == "translated").unwrap();
        assert_eq!(translated.name, "Sección Traducida");
        assert!(translated.schema_valid);
        assert_eq!(translated.settings_count, 1);
    }

    #[test]
    fn invalid_theme_returns_valid_false_and_warnings() {
        let dir = tempdir().unwrap();
        let db = AppDatabase::open_in_memory().unwrap();
        let pid = make_project(&db, dir.path(), Platform::Shopify);
        let dto = inspect_shopify_theme(&db, &pid).unwrap();
        assert!(!dto.valid);
        assert!(dto
            .warnings
            .iter()
            .any(|w| w.contains("layout/theme.liquid")));
        assert!(dto.sections.is_empty());
    }

    #[test]
    fn rejects_non_shopify_project_and_missing_project() {
        let dir = tempdir().unwrap();
        let db = AppDatabase::open_in_memory().unwrap();
        let pid = make_project(&db, dir.path(), Platform::Tiendanube);
        assert!(matches!(
            inspect_shopify_theme(&db, &pid),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            inspect_shopify_theme(&db, "nope"),
            Err(AppError::ProjectNotFound(_))
        ));
    }
}
