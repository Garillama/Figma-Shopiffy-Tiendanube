//! Exportación de un tema Shopify local aplicando el modelo editado en Theme Studio.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{json, Value};

use crate::db::projects_repo::{self, Platform, ProjectDto};
use crate::db::AppDatabase;
use crate::error::AppError;
use crate::services::shopify_theme;
use crate::services::theme_model::{self, ThemeModelDto};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ShopifyThemeExportDto {
    pub project_id: String,
    pub output_path: String,
    pub files_copied: usize,
    pub sections_updated: usize,
    pub tokens_css_path: Option<String>,
    pub manifest_path: Option<String>,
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

fn is_ignored_dir(name: &str) -> bool {
    matches!(
        name,
        ".git" | "node_modules" | "dist" | "target" | ".DS_Store"
    )
}

fn copy_dir(src: &Path, dst: &Path, counter: &mut usize) -> Result<(), AppError> {
    fs::create_dir_all(dst)
        .map_err(|_| AppError::validation("No se pudo crear la carpeta de exportación."))?;
    let entries = fs::read_dir(src)
        .map_err(|_| AppError::validation("No se pudo leer la carpeta del tema para exportar."))?;
    for entry in entries {
        let entry = entry.map_err(|_| {
            AppError::validation("No se pudo leer un archivo del tema para exportar.")
        })?;
        let name = entry.file_name().to_string_lossy().to_string();
        let file_type = entry.file_type().map_err(|_| {
            AppError::validation("No se pudo leer un archivo del tema para exportar.")
        })?;
        let from = entry.path();
        let to = dst.join(&name);
        if file_type.is_dir() {
            if is_ignored_dir(&name) {
                continue;
            }
            copy_dir(&from, &to, counter)?;
        } else if file_type.is_file() {
            fs::copy(&from, &to).map_err(|_| {
                AppError::validation("No se pudo copiar un archivo del tema al destino.")
            })?;
            *counter += 1;
        }
    }
    Ok(())
}

fn update_section_schema_name(content: &str, new_name: &str) -> Option<String> {
    let tags = [
        ("{% schema %}", "{% endschema %}"),
        ("{%- schema -%}", "{%- endschema -%}"),
        ("{%schema%}", "{%endschema%}"),
    ];
    for (start_tag, end_tag) in tags {
        let Some(start_pos) = content.find(start_tag) else {
            continue;
        };
        let content_start = start_pos + start_tag.len();
        let rest = &content[content_start..];
        let Some(end_rel) = rest.find(end_tag) else {
            continue;
        };
        let schema_text = &rest[..end_rel];
        let mut schema: Value = serde_json::from_str(schema_text).ok()?;
        if let Some(obj) = schema.as_object_mut() {
            obj.insert("name".to_string(), json!(new_name));
        } else {
            return None;
        }
        let serialized = serde_json::to_string_pretty(&schema).ok()?;
        let mut out = String::new();
        out.push_str(&content[..content_start]);
        out.push('\n');
        out.push_str(&serialized);
        out.push('\n');
        out.push_str(&rest[end_rel..]);
        return Some(out);
    }
    None
}

fn tokens_css(model: &ThemeModelDto) -> String {
    let mut css = String::from(":root {\n");
    for token in &model.tokens {
        let name = slugify(&token.name);
        css.push_str(&format!("  --ts-{}: {};\n", name, token.value.trim()));
    }
    css.push_str("}\n");
    css
}

fn load_project(db: &AppDatabase, project_id: &str) -> Result<ProjectDto, AppError> {
    db.with_conn(|conn| projects_repo::find_by_id(conn, project_id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))
}

pub fn export_shopify_theme(
    db: &AppDatabase,
    project_id: &str,
    destination_root: &str,
) -> Result<ShopifyThemeExportDto, AppError> {
    let project = load_project(db, project_id)?;
    if project.platform != Platform::Shopify {
        return Err(AppError::validation(
            "Solo los proyectos Shopify pueden exportarse con este adaptador.",
        ));
    }
    let source = PathBuf::from(&project.theme_path);
    if !source.is_dir() {
        return Err(AppError::folder_not_found(
            "La carpeta del tema ya no existe en esa ubicación.",
        ));
    }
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
    let model = theme_model::load_theme_model(db, project_id)?;
    let output_path = dest_root.join(format!("{}-export", slugify(&project.name)));
    if output_path.exists() {
        return Err(AppError::validation(format!(
            "La carpeta de exportación ya existe: {}",
            output_path.display()
        )));
    }

    let mut files_copied = 0usize;
    copy_dir(&source, &output_path, &mut files_copied)?;

    let mut sections_updated = 0usize;
    for section in &model.sections {
        let section_file = output_path
            .join("sections")
            .join(format!("{}.liquid", section.section_key));
        if !section_file.is_file() {
            continue;
        }
        let Ok(content) = fs::read_to_string(&section_file) else {
            continue;
        };
        if let Some(updated) = update_section_schema_name(&content, &section.name) {
            fs::write(&section_file, updated).map_err(|_| {
                AppError::validation("No se pudo actualizar una sección exportada.")
            })?;
            sections_updated += 1;
        }
    }

    let tokens_css_path = if model.tokens.is_empty() {
        None
    } else {
        let css_path = output_path.join("assets").join("theme-studio-tokens.css");
        if let Some(parent) = css_path.parent() {
            fs::create_dir_all(parent).map_err(|_| {
                AppError::validation("No se pudo crear la carpeta de assets exportada.")
            })?;
        }
        fs::write(&css_path, tokens_css(&model))
            .map_err(|_| AppError::validation("No se pudo escribir el CSS de tokens exportado."))?;
        Some(css_path.to_string_lossy().to_string())
    };

    let manifest_path = {
        let path = output_path.join("config").join("theme_studio.json");
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|_| {
                AppError::validation("No se pudo crear la carpeta config de la exportación.")
            })?;
        }
        let json = serde_json::to_string_pretty(&model)
            .map_err(|_| AppError::validation("No se pudo serializar el modelo exportado."))?;
        fs::write(&path, json)
            .map_err(|_| AppError::validation("No se pudo escribir el manifiesto exportado."))?;
        Some(path.to_string_lossy().to_string())
    };

    let inspection = shopify_theme::inspect_shopify_theme_path(project_id, &output_path)?;
    Ok(ShopifyThemeExportDto {
        project_id: project_id.to_string(),
        output_path: output_path.to_string_lossy().to_string(),
        files_copied,
        sections_updated,
        tokens_css_path,
        manifest_path,
        valid: inspection.valid,
        warnings: inspection.warnings,
    })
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

    fn fixture(root: &Path) {
        write(
            &root.join("layout/theme.liquid"),
            "<html><body>{{ content }}</body></html>",
        );
        write(
            &root.join("sections/hero.liquid"),
            "<section>Hero</section>{% schema %}{\n  \"name\": \"Hero Original\",\n  \"settings\": []\n}{% endschema %}",
        );
        write(&root.join("templates/index.json"), "{}");
        write(&root.join("assets/base.css"), "body{}");
        write(
            &root.join("config/settings_schema.json"),
            r#"[{"name":"theme_info","theme_name":"Dawn Test"}]"#,
        );
        write(&root.join(".git/HEAD"), "ref: refs/heads/main\n");
    }

    fn setup() -> (AppDatabase, tempfile::TempDir, tempfile::TempDir, String) {
        let db = AppDatabase::open_in_memory().unwrap();
        let source = tempdir().unwrap();
        let dest = tempdir().unwrap();
        fixture(source.path());
        let pid = project_service::create_project(
            &db,
            CreateProjectInput {
                name: "Dawn Local".into(),
                description: None,
                platform: Platform::Shopify,
                theme_path: source.path().to_string_lossy().to_string(),
            },
        )
        .unwrap()
        .id;
        (db, source, dest, pid)
    }

    #[test]
    fn exports_copy_applying_section_names_and_tokens_without_touching_source() {
        let (db, source, dest, pid) = setup();
        let model = theme_model::load_theme_model(&db, &pid).unwrap();
        let section = &model.sections[0];
        theme_model::update_theme_section(
            &db,
            UpdateThemeSectionInput {
                id: section.id.clone(),
                name: "Hero Exportado".into(),
                enabled: true,
                settings: section.settings.clone(),
            },
        )
        .unwrap();

        let exported = export_shopify_theme(&db, &pid, &dest.path().to_string_lossy()).unwrap();
        assert!(exported.valid, "{:?}", exported.warnings);
        assert_eq!(exported.sections_updated, 1);
        assert!(exported.files_copied >= 5);
        let out = PathBuf::from(&exported.output_path);
        assert!(out.join("sections/hero.liquid").is_file());
        assert!(!out.join(".git").exists());
        let exported_section = fs::read_to_string(out.join("sections/hero.liquid")).unwrap();
        assert!(exported_section.contains("Hero Exportado"));
        let original_section =
            fs::read_to_string(source.path().join("sections/hero.liquid")).unwrap();
        assert!(original_section.contains("Hero Original"));
        assert!(!original_section.contains("Hero Exportado"));

        let css = fs::read_to_string(out.join("assets/theme-studio-tokens.css")).unwrap();
        assert!(css.contains("--ts-primario: #15803d;"));
        let manifest = fs::read_to_string(out.join("config/theme_studio.json")).unwrap();
        assert!(manifest.contains("Hero Exportado"));
        assert_eq!(
            exported.tokens_css_path.as_deref(),
            Some(
                out.join("assets/theme-studio-tokens.css")
                    .to_string_lossy()
                    .as_ref()
            )
        );
        assert_eq!(
            exported.manifest_path.as_deref(),
            Some(
                out.join("config/theme_studio.json")
                    .to_string_lossy()
                    .as_ref()
            )
        );
    }

    #[test]
    fn rejects_existing_export_destination_and_non_shopify() {
        let (db, _source, dest, pid) = setup();
        let dest_raw = dest.path().to_string_lossy().to_string();
        export_shopify_theme(&db, &pid, &dest_raw).unwrap();
        assert!(matches!(
            export_shopify_theme(&db, &pid, &dest_raw),
            Err(AppError::Validation(_))
        ));

        let other = tempdir().unwrap();
        let pid2 = project_service::create_project(
            &db,
            CreateProjectInput {
                name: "TN".into(),
                description: None,
                platform: Platform::Tiendanube,
                theme_path: other.path().to_string_lossy().to_string(),
            },
        )
        .unwrap()
        .id;
        assert!(matches!(
            export_shopify_theme(&db, &pid2, &dest_raw),
            Err(AppError::Validation(_))
        ));
    }
}
