//! Contexto visual propio de cada proyecto: colores globales, tipografía,
//! bordes/radios, espaciados, sombras y notas. Se extrae de SU tema y nunca se
//! comparte con otros proyectos.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::db::design_context_repo::{self, DesignContextRecord};
use crate::db::projects_repo::{self, Platform, ProjectDto};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::json_tolerant;

const MAX_TOKENS_PER_GROUP: usize = 80;
const MAX_VALUE_CHARS: usize = 240;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DesignContextTokenDto {
    pub name: String,
    pub value: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DesignContextDto {
    pub project_id: String,
    pub project_name: String,
    pub platform: String,
    pub colors: Vec<DesignContextTokenDto>,
    pub typography: Vec<DesignContextTokenDto>,
    pub borders: Vec<DesignContextTokenDto>,
    pub spacing: Vec<DesignContextTokenDto>,
    pub shadows: Vec<DesignContextTokenDto>,
    pub other: Vec<DesignContextTokenDto>,
    #[serde(default)]
    pub notes: Option<String>,
    pub source: String,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDesignContextInput {
    pub project_id: String,
    pub notes: Option<String>,
}

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn load_project(db: &AppDatabase, project_id: &str) -> Result<ProjectDto, AppError> {
    db.with_conn(|conn| projects_repo::find_by_id(conn, project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))
}

fn clean_value(value: &str) -> Option<String> {
    let trimmed = value
        .trim()
        .trim_end_matches(';')
        .trim()
        .trim_end_matches("!important")
        .trim();
    if trimmed.is_empty() || trimmed.chars().count() > MAX_VALUE_CHARS {
        return None;
    }
    if trimmed.contains("url(") || trimmed.contains('\n') {
        return None;
    }
    Some(trimmed.to_string())
}

#[derive(Default)]
struct RawContext {
    colors: Vec<DesignContextTokenDto>,
    typography: Vec<DesignContextTokenDto>,
    borders: Vec<DesignContextTokenDto>,
    spacing: Vec<DesignContextTokenDto>,
    shadows: Vec<DesignContextTokenDto>,
    other: Vec<DesignContextTokenDto>,
    seen: HashSet<String>,
}

impl RawContext {
    fn push(&mut self, group: &str, name: &str, value: &str, source: &str) {
        let name = name.trim().trim_start_matches('-');
        if name.is_empty() {
            return;
        }
        let Some(value) = clean_value(value) else {
            return;
        };
        let key = format!("{}|{}", group, name.to_ascii_lowercase());
        if !self.seen.insert(key) {
            return;
        }
        let token = DesignContextTokenDto {
            name: name.to_string(),
            value,
            source: source.to_string(),
        };
        let bucket = match group {
            "colors" => &mut self.colors,
            "typography" => &mut self.typography,
            "borders" => &mut self.borders,
            "spacing" => &mut self.spacing,
            "shadows" => &mut self.shadows,
            _ => &mut self.other,
        };
        if bucket.len() < MAX_TOKENS_PER_GROUP {
            bucket.push(token);
        }
    }

    fn push_classified(&mut self, name: &str, value: &str, source: &str) {
        let lower_name = name.to_ascii_lowercase();
        let lower_value = value.trim().to_ascii_lowercase();
        let is_color_value = lower_value.starts_with('#')
            || lower_value.starts_with("rgb")
            || lower_value.starts_with("hsl");
        let group = if is_color_value
            || lower_name.contains("color")
            || lower_name.contains("colour")
            || lower_name.contains("background")
            || lower_name.contains("accent")
            || lower_name.contains("surface")
        {
            "colors"
        } else if lower_name.contains("font")
            || lower_name.contains("typography")
            || lower_name.contains("line-height")
            || lower_name.contains("letter-spacing")
            || lower_name.contains("text-size")
            || lower_name.contains("heading-size")
        {
            "typography"
        } else if lower_name.contains("radius")
            || lower_name.contains("border")
            || lower_name.contains("round")
            || lower_name.contains("stroke")
        {
            "borders"
        } else if lower_name.contains("shadow") {
            "shadows"
        } else if lower_name.contains("spacing")
            || lower_name.contains("gap")
            || lower_name.contains("padding")
            || lower_name.contains("margin")
            || lower_name.contains("space")
        {
            "spacing"
        } else if lower_name.contains("layout")
            || lower_name.contains("width")
            || lower_name.contains("container")
            || lower_name.contains("button")
            || lower_name.contains("card")
        {
            "other"
        } else {
            return;
        };
        self.push(group, name, value, source);
    }
}

fn extract_css_vars_from_file(path: &Path, relative: &str, raw: &mut RawContext) {
    let Ok(content) = fs::read_to_string(path) else {
        return;
    };
    for segment in content.split(';') {
        let Some(start) = segment.find("--") else {
            continue;
        };
        let candidate = &segment[start..];
        let Some(colon) = candidate.find(':') else {
            continue;
        };
        let name = candidate[..colon].trim();
        if !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        {
            continue;
        }
        let value = candidate[colon + 1..].trim();
        if value.is_empty() || value.contains('{') || value.contains('}') {
            continue;
        }
        let line_prefix = &segment[..start];
        if line_prefix.contains('{') && line_prefix.contains('}') {
            continue;
        }
        raw.push_classified(name.trim_start_matches("--"), value, relative);
    }
}

fn collect_css_files(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>, depth: usize) {
    if depth > 3 || out.len() > 80 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_dir() {
            collect_css_files(&path, base, out, depth + 1);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if matches!(ext, "css" | "scss" | "tpl") {
                if let Ok(meta) = fs::metadata(&path) {
                    if meta.len() <= 800_000 {
                        if let Ok(rel) = path.strip_prefix(base) {
                            out.push((rel.to_string_lossy().replace('\\', "/"), path));
                        }
                    }
                }
            }
        }
    }
}

fn extract_css_vars(root: &Path, raw: &mut RawContext) {
    let mut files = Vec::new();
    match root.join("assets").is_dir() {
        true => collect_css_files(&root.join("assets"), root, &mut files, 0),
        false => collect_css_files(&root.join("static"), root, &mut files, 0),
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    for (relative, path) in files {
        let source = format!("CSS: {relative}");
        extract_css_vars_from_file(&path, &source, raw);
    }
    let tokens_tpl = root.join("layouts/resources/style-tokens.tpl");
    if tokens_tpl.is_file() {
        extract_css_vars_from_file(&tokens_tpl, "layouts/resources/style-tokens.tpl", raw);
    }
    for classic in [
        "static/css/style-colors.scss.tpl",
        "static/style-colors.scss.tpl",
    ] {
        let path = root.join(classic);
        if path.is_file() {
            extract_css_vars_from_file(&path, classic, raw);
        }
    }
}

fn flatten_settings(value: &Value, prefix: &str, raw: &mut RawContext, depth: usize, source: &str) {
    if depth > 3 {
        return;
    }
    match value {
        Value::Object(map) => {
            for (key, item) in map {
                let lower = key.to_ascii_lowercase();
                if matches!(
                    lower.as_str(),
                    "sections" | "blocks" | "templates" | "presets" | "content" | "blocks_order"
                ) {
                    continue;
                }
                let next = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                flatten_settings(item, &next, raw, depth + 1, source);
            }
        }
        Value::String(text) => raw.push_classified(prefix, text, source),
        Value::Number(number) => raw.push_classified(prefix, &number.to_string(), source),
        Value::Bool(flag) => {
            raw.push_classified(prefix, if *flag { "true" } else { "false" }, source)
        }
        _ => {}
    }
}

fn extract_settings_json(path: &Path, source: &str, raw: &mut RawContext) {
    let Ok(content) = fs::read_to_string(path) else {
        return;
    };
    let Some(value) = json_tolerant::parse_json_tolerant(&content) else {
        return;
    };
    let root = value.get("current").unwrap_or(&value);
    flatten_settings(root, "", raw, 0, source);
}

fn extract_classic_defaults(path: &Path, relative: &str, raw: &mut RawContext) {
    let Ok(content) = fs::read_to_string(path) else {
        return;
    };
    let source = format!("Config: {relative}");
    for line in content.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().trim_start_matches('-');
        let value = value.trim().trim_matches('"');
        if key.is_empty() || key.contains(' ') || value.is_empty() {
            continue;
        }
        raw.push_classified(key, value, &source);
    }
}

pub fn extract_project_design_context(
    project: &ProjectDto,
    notes: Option<String>,
) -> DesignContextDto {
    let root = Path::new(&project.theme_path);
    let mut raw = RawContext::default();
    let platform_source = match project.platform {
        Platform::Shopify => {
            extract_settings_json(
                &root.join("config/settings_data.json"),
                "config/settings_data.json",
                &mut raw,
            );
            extract_css_vars(root, &mut raw);
            "Tema Shopify"
        }
        Platform::Tiendanube => {
            extract_settings_json(
                &root.join("config/settings_data.json"),
                "config/settings_data.json",
                &mut raw,
            );
            extract_settings_json(
                &root.join("config/settings_schema.json"),
                "config/settings_schema.json",
                &mut raw,
            );
            extract_classic_defaults(
                &root.join("config/defaults.txt"),
                "config/defaults.txt",
                &mut raw,
            );
            extract_css_vars(root, &mut raw);
            "Tema Tiendanube"
        }
    };

    let source = if raw.colors.is_empty()
        && raw.typography.is_empty()
        && raw.borders.is_empty()
        && raw.spacing.is_empty()
        && raw.shadows.is_empty()
    {
        format!("{platform_source} · sin tokens detectados")
    } else {
        format!("{platform_source} · extraído automáticamente")
    };

    DesignContextDto {
        project_id: project.id.clone(),
        project_name: project.name.clone(),
        platform: match project.platform {
            Platform::Shopify => "shopify".to_string(),
            Platform::Tiendanube => "tiendanube".to_string(),
        },
        colors: raw.colors,
        typography: raw.typography,
        borders: raw.borders,
        spacing: raw.spacing,
        shadows: raw.shadows,
        other: raw.other,
        notes: notes
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty()),
        source,
        updated_at: None,
    }
}

fn persist_context(
    db: &AppDatabase,
    context: &mut DesignContextDto,
    notes: Option<String>,
) -> Result<DesignContextDto, AppError> {
    let now = now_iso();
    context.notes = notes
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty());
    context.updated_at = Some(now.clone());
    let context_json = serde_json::to_string(context)
        .map_err(|_| AppError::validation("No se pudo serializar el contexto de diseño."))?;
    let record = DesignContextRecord {
        project_id: context.project_id.clone(),
        context_json,
        notes: context.notes.clone(),
        updated_at: now,
    };
    db.with_conn(|conn| design_context_repo::save_context(conn, &record))?;
    Ok(context.clone())
}

pub fn get_project_design_context(
    db: &AppDatabase,
    project_id: &str,
) -> Result<DesignContextDto, AppError> {
    let project = load_project(db, project_id)?;
    let existing = db.with_conn(|conn| design_context_repo::get_context(conn, project_id))?;
    if let Some(record) = existing {
        if let Ok(mut context) = serde_json::from_str::<DesignContextDto>(&record.context_json) {
            context.project_name = project.name.clone();
            context.notes = record.notes.or(context.notes);
            context.updated_at = Some(record.updated_at);
            return Ok(context);
        }
    }
    let mut extracted = extract_project_design_context(&project, None);
    persist_context(db, &mut extracted, None)
}

pub fn refresh_project_design_context(
    db: &AppDatabase,
    project_id: &str,
) -> Result<DesignContextDto, AppError> {
    let project = load_project(db, project_id)?;
    let existing = db.with_conn(|conn| design_context_repo::get_context(conn, project_id))?;
    let notes = existing.and_then(|record| record.notes);
    let mut extracted = extract_project_design_context(&project, notes.clone());
    persist_context(db, &mut extracted, notes)
}

pub fn update_project_design_context_notes(
    db: &AppDatabase,
    input: UpdateDesignContextInput,
) -> Result<DesignContextDto, AppError> {
    let mut context = get_project_design_context(db, &input.project_id)?;
    let notes = input
        .notes
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty());
    persist_context(db, &mut context, notes)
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

    fn make_project(db: &AppDatabase, dir: &Path, name: &str, platform: Platform) -> String {
        project_service::create_project(
            db,
            CreateProjectInput {
                name: name.into(),
                description: None,
                platform,
                theme_path: dir.to_string_lossy().to_string(),
            },
        )
        .unwrap()
        .id
    }

    #[test]
    fn extracts_shopify_design_context_from_settings_and_css() {
        let dir = tempdir().unwrap();
        write(
            &dir.path().join("config/settings_data.json"),
            r####"{"current":{"color_primary":"#c8102e","background_color":"#ffffff","font_headings":"Poppins","button_radius":12,"section_spacing":32,"card_shadow":"0 4px 12px rgba(0,0,0,.1)","sections":{"x":{}}}}"####,
        );
        write(
            &dir.path().join("assets/theme.css"),
            ":root { --color-accent: #111827; --font-body: Inter; --radius-card: 16px; --space-gap: 24px; }",
        );
        let db = AppDatabase::open_in_memory().unwrap();
        let pid = make_project(&db, dir.path(), "Tienda A", Platform::Shopify);
        let context = get_project_design_context(&db, &pid).unwrap();
        assert!(context.colors.iter().any(|t| t.value == "#c8102e"));
        assert!(context.colors.iter().any(|t| t.value == "#111827"));
        assert!(context.typography.iter().any(|t| t.value == "Poppins"));
        assert!(context
            .borders
            .iter()
            .any(|t| t.value == "12" || t.value == "16px"));
        assert!(context
            .spacing
            .iter()
            .any(|t| t.value == "32" || t.value == "24px"));
        assert!(context.shadows.iter().any(|t| t.value.contains("rgba")));
        assert!(context.updated_at.is_some());
    }

    #[test]
    fn extracts_tiendanube_context_and_isolates_projects() {
        let dir_a = tempdir().unwrap();
        write(
            &dir_a.path().join("config/settings_data.json"),
            r####"{"theme_colors":{"primary":"#00a1ff"},"font_heading":"Montserrat","radius_button":10}"####,
        );
        write(
            &dir_a.path().join("static/css/theme.css"),
            ".x { --color-primary: #00a1ff; --border-radius: 8px; }",
        );
        let dir_b = tempdir().unwrap();
        write(
            &dir_b.path().join("config/defaults.txt"),
            "primary_color = #ff5500\nfont_headings = Roboto\nradius_card = 20px\n",
        );
        let db = AppDatabase::open_in_memory().unwrap();
        let pid_a = make_project(&db, dir_a.path(), "TN A", Platform::Tiendanube);
        let pid_b = make_project(&db, dir_b.path(), "TN B", Platform::Tiendanube);
        let ctx_a = get_project_design_context(&db, &pid_a).unwrap();
        let ctx_b = get_project_design_context(&db, &pid_b).unwrap();
        assert!(ctx_a.colors.iter().any(|t| t.value == "#00a1ff"));
        assert!(!ctx_a.colors.iter().any(|t| t.value == "#ff5500"));
        assert!(ctx_b.colors.iter().any(|t| t.value == "#ff5500"));
        assert!(!ctx_b.colors.iter().any(|t| t.value == "#00a1ff"));
        assert!(ctx_a.typography.iter().any(|t| t.value == "Montserrat"));
        assert!(ctx_b.typography.iter().any(|t| t.value == "Roboto"));
    }

    #[test]
    fn persists_notes_and_refreshes_tokens_without_sharing() {
        let dir = tempdir().unwrap();
        write(
            &dir.path().join("config/settings_data.json"),
            r####"{"current":{"color_primary":"#123456"}}"####,
        );
        let db = AppDatabase::open_in_memory().unwrap();
        let pid = make_project(&db, dir.path(), "P", Platform::Shopify);
        let updated = update_project_design_context_notes(
            &db,
            UpdateDesignContextInput {
                project_id: pid.clone(),
                notes: Some("Usar mucho aire y fotografía cálida".into()),
            },
        )
        .unwrap();
        assert_eq!(
            updated.notes.as_deref(),
            Some("Usar mucho aire y fotografía cálida")
        );
        write(
            &dir.path().join("config/settings_data.json"),
            r####"{"current":{"color_primary":"#abcdef"}}"####,
        );
        let refreshed = refresh_project_design_context(&db, &pid).unwrap();
        assert_eq!(
            refreshed.notes.as_deref(),
            Some("Usar mucho aire y fotografía cálida")
        );
        assert!(refreshed.colors.iter().any(|t| t.value == "#abcdef"));
        assert!(matches!(
            get_project_design_context(&db, "nope"),
            Err(AppError::ProjectNotFound(_))
        ));
    }
}
