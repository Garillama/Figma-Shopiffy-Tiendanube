use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Shopify,
    Tiendanube,
}

impl Platform {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Shopify => "shopify",
            Self::Tiendanube => "tiendanube",
        }
    }

    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "shopify" => Some(Self::Shopify),
            "tiendanube" => Some(Self::Tiendanube),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDto {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub platform: Platform,
    pub theme_path: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone)]
pub struct ProjectRecord {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub platform: Platform,
    pub theme_path: String,
    pub created_at: String,
    pub updated_at: String,
}

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ProjectDto> {
    let platform_raw: String = row.get(3)?;
    Ok(ProjectDto {
        id: row.get(0)?,
        name: row.get(1)?,
        description: row.get(2)?,
        platform: Platform::from_db(&platform_raw).unwrap_or(Platform::Shopify),
        theme_path: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
    })
}

const SELECT: &str =
    "SELECT id, name, description, platform, theme_path, created_at, updated_at FROM projects";

pub fn list_projects(
    conn: &Connection,
    platform: Option<Platform>,
    query: Option<&str>,
) -> Result<Vec<ProjectDto>, AppError> {
    let mut conditions: Vec<String> = Vec::new();
    let mut values: Vec<String> = Vec::new();
    if let Some(p) = platform {
        values.push(p.as_db().to_string());
        conditions.push(format!("platform = ?{}", values.len()));
    }
    if let Some(q) = query.map(str::trim).filter(|q| !q.is_empty()) {
        let escaped = q
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        values.push(format!("%{escaped}%"));
        let idx = values.len();
        conditions.push(format!(
            "(LOWER(name) LIKE LOWER(?{idx}) ESCAPE '\\' OR LOWER(COALESCE(description, '')) LIKE LOWER(?{idx}) ESCAPE '\\' OR LOWER(theme_path) LIKE LOWER(?{idx}) ESCAPE '\\')"
        ));
    }
    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };
    let sql = format!("{SELECT} {where_clause} ORDER BY updated_at DESC, name ASC");
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(values.iter()), map_row)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn find_by_id(conn: &Connection, id: &str) -> Result<Option<ProjectDto>, AppError> {
    let sql = format!("{SELECT} WHERE id = ?1");
    conn.query_row(&sql, params![id], map_row)
        .optional()
        .map_err(AppError::from)
}

pub fn find_by_path(conn: &Connection, theme_path: &str) -> Result<Option<ProjectDto>, AppError> {
    let sql = format!("{SELECT} WHERE theme_path = ?1");
    conn.query_row(&sql, params![theme_path], map_row)
        .optional()
        .map_err(AppError::from)
}

pub fn insert_project(conn: &Connection, record: &ProjectRecord) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO projects (id, name, description, platform, theme_path, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            record.id,
            record.name,
            record.description,
            record.platform.as_db(),
            record.theme_path,
            record.created_at,
            record.updated_at,
        ],
    )?;
    Ok(())
}

pub fn update_project(conn: &Connection, record: &ProjectRecord) -> Result<(), AppError> {
    let affected = conn.execute(
        "UPDATE projects
         SET name = ?1, description = ?2, platform = ?3, theme_path = ?4, updated_at = ?5
         WHERE id = ?6",
        params![
            record.name,
            record.description,
            record.platform.as_db(),
            record.theme_path,
            record.updated_at,
            record.id,
        ],
    )?;
    if affected == 0 {
        return Err(AppError::project_not_found("No se encontró el proyecto."));
    }
    Ok(())
}

pub fn delete_project(conn: &Connection, id: &str) -> Result<bool, AppError> {
    let affected = conn.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
    Ok(affected > 0)
}
