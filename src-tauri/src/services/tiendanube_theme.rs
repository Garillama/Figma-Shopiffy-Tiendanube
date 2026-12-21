//! Inspección de solo lectura de temas locales de Tiendanube (Twig clásico y seccionable).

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
pub struct TiendanubeSectionDto {
    pub id: String,
    pub name: String,
    pub path: String,
    pub schema_valid: bool,
    pub settings_count: usize,
    pub blocks_count: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TiendanubeTemplateDto {
    pub id: String,
    pub kind: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TiendanubeThemeInspectionDto {
    pub project_id: String,
    pub valid: bool,
    pub mode: String,
    pub theme_root: String,
    pub theme_name: Option<String>,
    pub has_settings_schema: bool,
    pub layouts: Vec<String>,
    pub sections: Vec<TiendanubeSectionDto>,
    pub templates: Vec<TiendanubeTemplateDto>,
    pub blocks_count: usize,
    pub snippets_count: usize,
    pub assets_count: usize,
    pub config_files: Vec<String>,
    pub warnings: Vec<String>,
}

fn collect_files(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, base, out);
        } else if path.is_file() {
            if let Ok(rel) = path.strip_prefix(base) {
                out.push((rel.to_string_lossy().replace('\\', "/"), path.clone()));
            }
        }
    }
}

fn sorted_files(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut files = Vec::new();
    collect_files(dir, dir, &mut files);
    files.sort_by(|a, b| a.0.cmp(&b.0));
    files
}

fn files_in_dir(dir: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return vec![];
    };
    let mut files: Vec<(String, PathBuf)> = entries
        .filter_map(|e| e.ok())
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?.to_string();
            path.is_file().then_some((name, path))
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
    warnings: &mut Vec<String>,
) -> TiendanubeSectionDto {
    let Some(content) = content else {
        warnings.push(format!("No se pudo leer la sección \"{path_label}\"."));
        return TiendanubeSectionDto {
            id: id.to_string(),
            name: id.to_string(),
            path: path_label.to_string(),
            schema_valid: false,
            settings_count: 0,
            blocks_count: 0,
        };
    };
    let Some(schema_text) = extract_tagged_block(content, "schema") else {
        warnings.push(format!(
            "La sección \"{path_label}\" no tiene bloque {{% schema %}}."
        ));
        return TiendanubeSectionDto {
            id: id.to_string(),
            name: id.to_string(),
            path: path_label.to_string(),
            schema_valid: false,
            settings_count: 0,
            blocks_count: 0,
        };
    };
    match json_tolerant::parse_json_tolerant(schema_text) {
        Some(schema) => TiendanubeSectionDto {
            id: id.to_string(),
            name: schema
                .get("name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(id)
                .to_string(),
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
            TiendanubeSectionDto {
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

fn locate_layout(root: &Path) -> Option<String> {
    if root.join("layouts/layout.tpl").is_file() {
        return Some("layouts/layout.tpl".to_string());
    }
    if root.join("layout.tpl").is_file() {
        return Some("layout.tpl".to_string());
    }
    None
}

fn theme_name(root: &Path) -> Option<String> {
    let raw = fs::read_to_string(root.join("config/settings_schema.json")).ok()?;
    let parsed: Value = json_tolerant::parse_json_tolerant(&raw)?;
    let pick = |v: &Value| {
        v.get("theme_name")
            .and_then(Value::as_str)
            .or_else(|| v.get("name").and_then(Value::as_str))
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    if let Some(name) = pick(&parsed) {
        return Some(name);
    }
    if let Some(arr) = parsed.as_array() {
        for item in arr {
            if item.get("name").and_then(Value::as_str) == Some("theme_info") {
                if let Some(name) = pick(item) {
                    return Some(name);
                }
            }
        }
        return arr.iter().find_map(pick);
    }
    None
}

pub fn inspect_tiendanube_theme_path(
    project_id: &str,
    theme_path: &Path,
) -> Result<TiendanubeThemeInspectionDto, AppError> {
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

    let layout = locate_layout(theme_path);
    let valid = layout.is_some();
    if !valid {
        warnings.push(
            "No se encontró layouts/layout.tpl; no parece un tema Tiendanube válido.".to_string(),
        );
    }
    let layouts: Vec<String> = layout.into_iter().collect();

    let sections: Vec<TiendanubeSectionDto> = files_in_dir(&theme_path.join("sections"))
        .into_iter()
        .filter(|(name, _)| name.ends_with(".tpl"))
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
                &mut warnings,
            )
        })
        .collect();

    let templates: Vec<TiendanubeTemplateDto> = sorted_files(&theme_path.join("templates"))
        .into_iter()
        .filter(|(name, _)| name.ends_with(".tpl") || name.ends_with(".json"))
        .map(|(rel, _)| {
            let path = Path::new(&rel);
            let kind = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("tpl")
                .to_string();
            let without_ext = rel
                .strip_suffix(&format!(".{kind}"))
                .unwrap_or(&rel)
                .to_string();
            TiendanubeTemplateDto {
                id: without_ext,
                kind,
                path: format!("templates/{rel}"),
            }
        })
        .collect();

    let blocks_count = sorted_files(&theme_path.join("blocks"))
        .into_iter()
        .filter(|(name, _)| name.ends_with(".tpl"))
        .count();
    let snippets_count = sorted_files(&theme_path.join("snippets"))
        .into_iter()
        .filter(|(name, _)| name.ends_with(".tpl"))
        .count()
        + sorted_files(&theme_path.join("snipplets"))
            .into_iter()
            .filter(|(name, _)| name.ends_with(".tpl"))
            .count();
    let assets_count = sorted_files(&theme_path.join("static")).len();
    let config_files: Vec<String> = files_in_dir(&theme_path.join("config"))
        .into_iter()
        .map(|(name, _)| format!("config/{name}"))
        .collect();
    let has_settings_schema = theme_path.join("config/settings_schema.json").is_file();
    let mode = if !sections.is_empty()
        || theme_path.join("templates/pages").is_dir()
        || has_settings_schema
    {
        "sectionable"
    } else {
        "classic"
    };

    Ok(TiendanubeThemeInspectionDto {
        project_id: project_id.to_string(),
        valid,
        mode: mode.to_string(),
        theme_root,
        theme_name: theme_name(theme_path),
        has_settings_schema,
        layouts,
        sections,
        templates,
        blocks_count,
        snippets_count,
        assets_count,
        config_files,
        warnings,
    })
}

fn load_project(db: &AppDatabase, project_id: &str) -> Result<ProjectDto, AppError> {
    db.with_conn(|conn| projects_repo::find_by_id(conn, project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))
}

pub fn inspect_tiendanube_theme(
    db: &AppDatabase,
    project_id: &str,
) -> Result<TiendanubeThemeInspectionDto, AppError> {
    let project = load_project(db, project_id)?;
    if project.platform != Platform::Tiendanube {
        return Err(AppError::validation(
            "Este proyecto no es de Tiendanube; usa el proyecto Shopify correspondiente.",
        ));
    }
    inspect_tiendanube_theme_path(&project.id, Path::new(&project.theme_path))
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

    fn sectionable_fixture(root: &Path) {
        write(
            &root.join("layouts/layout.tpl"),
            "<html><body>{% template_content %}</body></html>",
        );
        write(
            &root.join("sections/hero.tpl"),
            "<section>Hero</section>{% schema %}{\"name\":\"Hero TN\",\"settings\":[{\"id\":\"title\"}],\"blocks\":[{\"type\":\"slide\"}]}{% endschema %}",
        );
        write(
            &root.join("blocks/heading.tpl"),
            "<h2>{{ block.settings.title }}</h2>",
        );
        write(
            &root.join("templates/pages/home.json"),
            "{\"sections\":{},\"order\":[]}",
        );
        write(
            &root.join("templates/layout/header.json"),
            "{\"sections\":{},\"order\":[]}",
        );
        write(&root.join("snippets/card.tpl"), "<div>Card</div>");
        write(&root.join("static/css/base.css"), "body{}");
        write(
            &root.join("config/settings_schema.json"),
            r#"{"theme_name":"Ipanema Local"}"#,
        );
        write(&root.join("config/settings_data.json"), "{}");
    }

    fn classic_fixture(root: &Path) {
        write(
            &root.join("layouts/layout.tpl"),
            "<html><body>{% template_content %}</body></html>",
        );
        write(&root.join("templates/home.tpl"), "<div>Home</div>");
        write(
            &root.join("templates/account/login.tpl"),
            "<div>Login</div>",
        );
        write(&root.join("snipplets/header.tpl"), "<header></header>");
        write(&root.join("static/style.css"), "body{}");
        write(
            &root.join("config/settings.txt"),
            "color\n  name = primary_color\n",
        );
    }

    fn create_project(db: &AppDatabase, path: &Path, platform: Platform) -> String {
        project_service::create_project(
            db,
            CreateProjectInput {
                name: "Tema TN".into(),
                description: None,
                platform,
                theme_path: path.to_string_lossy().to_string(),
            },
        )
        .unwrap()
        .id
    }

    #[test]
    fn inspects_sectionable_tiendanube_theme() {
        let dir = tempdir().unwrap();
        sectionable_fixture(dir.path());
        let db = AppDatabase::open_in_memory().unwrap();
        let pid = create_project(&db, dir.path(), Platform::Tiendanube);
        let dto = inspect_tiendanube_theme(&db, &pid).unwrap();
        assert!(dto.valid);
        assert_eq!(dto.mode, "sectionable");
        assert_eq!(dto.theme_name.as_deref(), Some("Ipanema Local"));
        assert_eq!(dto.layouts, vec!["layouts/layout.tpl"]);
        assert_eq!(dto.sections.len(), 1);
        assert_eq!(dto.sections[0].name, "Hero TN");
        assert_eq!(dto.sections[0].settings_count, 1);
        assert_eq!(dto.sections[0].blocks_count, 1);
        assert_eq!(dto.blocks_count, 1);
        assert_eq!(dto.snippets_count, 1);
        assert_eq!(dto.assets_count, 1);
        assert_eq!(dto.templates.len(), 2);
        assert!(dto.templates.iter().any(|t| t.id == "pages/home"));
        assert!(dto.templates.iter().any(|t| t.id == "layout/header"));
        assert!(dto.has_settings_schema);
        assert!(dto
            .config_files
            .contains(&"config/settings_data.json".to_string()));
    }

    #[test]
    fn inspects_classic_tiendanube_theme() {
        let dir = tempdir().unwrap();
        classic_fixture(dir.path());
        let db = AppDatabase::open_in_memory().unwrap();
        let pid = create_project(&db, dir.path(), Platform::Tiendanube);
        let dto = inspect_tiendanube_theme(&db, &pid).unwrap();
        assert!(dto.valid);
        assert_eq!(dto.mode, "classic");
        assert!(dto.sections.is_empty());
        assert_eq!(dto.templates.len(), 2);
        assert_eq!(dto.snippets_count, 1);
        assert_eq!(dto.assets_count, 1);
        assert!(dto.warnings.is_empty());
    }

    #[test]
    fn invalid_tn_theme_and_wrong_platform() {
        let empty = tempdir().unwrap();
        let db = AppDatabase::open_in_memory().unwrap();
        let pid = create_project(&db, empty.path(), Platform::Tiendanube);
        let dto = inspect_tiendanube_theme(&db, &pid).unwrap();
        assert!(!dto.valid);
        assert!(dto
            .warnings
            .iter()
            .any(|w| w.contains("layouts/layout.tpl")));

        let shop = tempdir().unwrap();
        let shopify_pid = create_project(&db, shop.path(), Platform::Shopify);
        assert!(matches!(
            inspect_tiendanube_theme(&db, &shopify_pid),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            inspect_tiendanube_theme(&db, "nope"),
            Err(AppError::ProjectNotFound(_))
        ));
    }
}
