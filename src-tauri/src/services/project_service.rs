use std::path::Path;

use chrono::{SecondsFormat, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::db::projects_repo::{self, Platform, ProjectDto, ProjectRecord};
use crate::db::AppDatabase;
use crate::error::AppError;

const NAME_MAX: usize = 100;
const DESCRIPTION_MAX: usize = 500;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListProjectsFilter {
    pub platform: Option<Platform>,
    pub query: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectInput {
    pub name: String,
    pub description: Option<String>,
    pub platform: Platform,
    pub theme_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectInput {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub platform: Platform,
    pub theme_path: String,
}

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn clean_name(raw: &str) -> Result<String, AppError> {
    let name = raw.trim();
    if name.is_empty() {
        return Err(AppError::validation(
            "El nombre del proyecto es obligatorio.",
        ));
    }
    if name.chars().count() > NAME_MAX {
        return Err(AppError::validation(
            "El nombre del proyecto no puede superar 100 caracteres.",
        ));
    }
    Ok(name.to_string())
}

fn clean_description(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let value = raw.map(str::trim).filter(|s| !s.is_empty());
    if let Some(v) = value {
        if v.chars().count() > DESCRIPTION_MAX {
            return Err(AppError::validation(
                "La descripción no puede superar 500 caracteres.",
            ));
        }
        Ok(Some(v.to_string()))
    } else {
        Ok(None)
    }
}

fn canonicalize_theme_path(raw: &str) -> Result<String, AppError> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(AppError::validation("La carpeta del tema es obligatoria."));
    }
    let path = Path::new(raw);
    if !path.exists() {
        return Err(AppError::folder_not_found(
            "La carpeta seleccionada no existe en esa ubicación.",
        ));
    }
    if !path.is_dir() {
        return Err(AppError::not_a_directory(
            "La ruta seleccionada no es una carpeta.",
        ));
    }
    std::fs::canonicalize(path)
        .map(|p| p.to_string_lossy().to_string())
        .map_err(|_| AppError::validation("No se pudo acceder a la carpeta seleccionada."))
}

fn ensure_unique_path(
    db: &AppDatabase,
    theme_path: &str,
    exclude_id: Option<&str>,
) -> Result<(), AppError> {
    let existing = db.with_conn(|conn| projects_repo::find_by_path(conn, theme_path))?;
    if let Some(existing) = existing {
        if Some(existing.id.as_str()) != exclude_id {
            return Err(AppError::duplicate_path(existing.name));
        }
    }
    Ok(())
}

pub fn list_projects(
    db: &AppDatabase,
    filter: Option<ListProjectsFilter>,
) -> Result<Vec<ProjectDto>, AppError> {
    let filter = filter.unwrap_or_default();
    db.with_conn(|conn| {
        projects_repo::list_projects(conn, filter.platform, filter.query.as_deref())
    })
}

pub fn create_project(db: &AppDatabase, input: CreateProjectInput) -> Result<ProjectDto, AppError> {
    let name = clean_name(&input.name)?;
    let description = clean_description(input.description.as_deref())?;
    let theme_path = canonicalize_theme_path(&input.theme_path)?;
    ensure_unique_path(db, &theme_path, None)?;

    let now = now_iso();
    let record = ProjectRecord {
        id: Uuid::new_v4().to_string(),
        name,
        description,
        platform: input.platform,
        theme_path,
        created_at: now.clone(),
        updated_at: now,
    };
    db.with_conn(|conn| projects_repo::insert_project(conn, &record))?;
    db.with_conn(|conn| {
        projects_repo::find_by_id(conn, &record.id)?
            .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))
    })
}

pub fn update_project(db: &AppDatabase, input: UpdateProjectInput) -> Result<ProjectDto, AppError> {
    let name = clean_name(&input.name)?;
    let description = clean_description(input.description.as_deref())?;
    let theme_path = canonicalize_theme_path(&input.theme_path)?;
    let existing = db
        .with_conn(|conn| projects_repo::find_by_id(conn, &input.id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
    ensure_unique_path(db, &theme_path, Some(&existing.id))?;

    let record = ProjectRecord {
        id: existing.id.clone(),
        name,
        description,
        platform: input.platform,
        theme_path,
        created_at: existing.created_at,
        updated_at: now_iso(),
    };
    db.with_conn(|conn| projects_repo::update_project(conn, &record))?;
    db.with_conn(|conn| {
        projects_repo::find_by_id(conn, &input.id)?
            .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))
    })
}

pub fn delete_project(db: &AppDatabase, id: &str) -> Result<(), AppError> {
    let deleted = db.with_conn(|conn| projects_repo::delete_project(conn, id))?;
    if deleted {
        Ok(())
    } else {
        Err(AppError::project_not_found("No se encontró el proyecto."))
    }
}

pub fn theme_path_for_open(db: &AppDatabase, id: &str) -> Result<String, AppError> {
    let project = db
        .with_conn(|conn| projects_repo::find_by_id(conn, id))?
        .ok_or_else(|| AppError::project_not_found("No se encontró el proyecto."))?;
    if !Path::new(&project.theme_path).is_dir() {
        return Err(AppError::folder_not_found(
            "La carpeta vinculada ya no existe en esa ubicación.",
        ));
    }
    Ok(project.theme_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn setup() -> (AppDatabase, tempfile::TempDir, String) {
        let db = AppDatabase::open_in_memory().unwrap();
        let dir = tempdir().unwrap();
        let path = dir.path().to_string_lossy().to_string();
        (db, dir, path)
    }

    fn create(db: &AppDatabase, path: &str, name: &str) -> ProjectDto {
        create_project(
            db,
            CreateProjectInput {
                name: name.to_string(),
                description: Some("Tema base".to_string()),
                platform: Platform::Shopify,
                theme_path: path.to_string(),
            },
        )
        .unwrap()
    }

    #[test]
    fn create_list_update_delete_project() {
        let (db, _dir, path) = setup();
        let created = create(&db, &path, "Dawn local");
        assert_eq!(created.name, "Dawn local");
        assert_eq!(created.platform, Platform::Shopify);
        assert_eq!(created.description.as_deref(), Some("Tema base"));

        let list = list_projects(&db, None).unwrap();
        assert_eq!(list.len(), 1);

        let updated = update_project(
            &db,
            UpdateProjectInput {
                id: created.id.clone(),
                name: "Dawn editado".into(),
                description: None,
                platform: Platform::Tiendanube,
                theme_path: path.clone(),
            },
        )
        .unwrap();
        assert_eq!(updated.name, "Dawn editado");
        assert_eq!(updated.platform, Platform::Tiendanube);
        assert_eq!(updated.created_at, created.created_at);

        let shopify = list_projects(
            &db,
            Some(ListProjectsFilter {
                platform: Some(Platform::Shopify),
                query: None,
            }),
        )
        .unwrap();
        assert!(shopify.is_empty());

        delete_project(&db, &created.id).unwrap();
        assert!(list_projects(&db, None).unwrap().is_empty());
        assert!(matches!(
            delete_project(&db, &created.id),
            Err(AppError::ProjectNotFound(_))
        ));
    }

    #[test]
    fn rejects_invalid_input_and_duplicate_paths() {
        let (db, _dir, path) = setup();
        assert!(matches!(
            create_project(
                &db,
                CreateProjectInput {
                    name: "   ".into(),
                    description: None,
                    platform: Platform::Shopify,
                    theme_path: path.clone(),
                }
            ),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            create_project(
                &db,
                CreateProjectInput {
                    name: "X".into(),
                    description: None,
                    platform: Platform::Shopify,
                    theme_path: "/ruta/que/no/existe".into(),
                }
            ),
            Err(AppError::FolderNotFound(_))
        ));
        create(&db, &path, "Primero");
        let duplicate = create_project(
            &db,
            CreateProjectInput {
                name: "Duplicado".into(),
                description: None,
                platform: Platform::Shopify,
                theme_path: path,
            },
        )
        .unwrap_err();
        assert!(matches!(duplicate, AppError::DuplicateProjectPath { .. }));
    }

    #[test]
    fn open_requires_existing_folder() {
        let (db, dir, path) = setup();
        let p = create(&db, &path, "Temporal");
        assert_eq!(
            theme_path_for_open(&db, &p.id).unwrap(),
            dir.path().canonicalize().unwrap().to_string_lossy()
        );
        drop(dir);
        assert!(matches!(
            theme_path_for_open(&db, &p.id),
            Err(AppError::FolderNotFound(_))
        ));
    }
}
