use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ThemePageDto {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub template_key: String,
    pub kind: String,
    pub order_index: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ThemeSectionSettings {
    pub heading: Option<String>,
    pub subheading: Option<String>,
    pub button_label: Option<String>,
    pub background_color: Option<String>,
    pub text_color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ThemeSectionDto {
    pub id: String,
    pub project_id: String,
    pub section_key: String,
    pub name: String,
    pub kind: String,
    pub enabled: bool,
    pub order_index: i64,
    pub settings: ThemeSectionSettings,
}

#[derive(Debug, Clone)]
pub struct ThemeSectionRecord {
    pub id: String,
    pub project_id: String,
    pub section_key: String,
    pub name: String,
    pub kind: String,
    pub enabled: bool,
    pub order_index: i64,
    pub settings_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DesignTokenDto {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub value: String,
    pub category: String,
    pub order_index: i64,
}

#[derive(Debug, Clone)]
pub struct DesignTokenRecord {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub value: String,
    pub category: String,
    pub order_index: i64,
}

fn parse_settings(raw: &str) -> ThemeSectionSettings {
    serde_json::from_str(raw).unwrap_or_default()
}

fn map_page(row: &rusqlite::Row<'_>) -> rusqlite::Result<ThemePageDto> {
    Ok(ThemePageDto {
        id: row.get(0)?,
        project_id: row.get(1)?,
        name: row.get(2)?,
        template_key: row.get(3)?,
        kind: row.get(4)?,
        order_index: row.get(5)?,
    })
}

fn map_section(row: &rusqlite::Row<'_>) -> rusqlite::Result<ThemeSectionDto> {
    let settings_json: String = row.get(7)?;
    Ok(ThemeSectionDto {
        id: row.get(0)?,
        project_id: row.get(1)?,
        section_key: row.get(2)?,
        name: row.get(3)?,
        kind: row.get(4)?,
        enabled: row.get::<_, i64>(5)? != 0,
        order_index: row.get(6)?,
        settings: parse_settings(&settings_json),
    })
}

fn map_token(row: &rusqlite::Row<'_>) -> rusqlite::Result<DesignTokenDto> {
    Ok(DesignTokenDto {
        id: row.get(0)?,
        project_id: row.get(1)?,
        name: row.get(2)?,
        value: row.get(3)?,
        category: row.get(4)?,
        order_index: row.get(5)?,
    })
}

pub fn list_pages(conn: &Connection, project_id: &str) -> Result<Vec<ThemePageDto>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, project_id, name, template_key, kind, order_index
         FROM theme_pages WHERE project_id = ?1 ORDER BY order_index ASC, name ASC",
    )?;
    let rows = stmt.query_map(params![project_id], map_page)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn list_sections(
    conn: &Connection,
    project_id: &str,
) -> Result<Vec<ThemeSectionDto>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, project_id, section_key, name, kind, enabled, order_index, settings_json
         FROM theme_sections WHERE project_id = ?1 ORDER BY order_index ASC, name ASC",
    )?;
    let rows = stmt.query_map(params![project_id], map_section)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn list_tokens(conn: &Connection, project_id: &str) -> Result<Vec<DesignTokenDto>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, project_id, name, value, category, order_index
         FROM design_tokens WHERE project_id = ?1 ORDER BY order_index ASC, name ASC",
    )?;
    let rows = stmt.query_map(params![project_id], map_token)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn find_section(conn: &Connection, id: &str) -> Result<Option<ThemeSectionDto>, AppError> {
    conn.query_row(
        "SELECT id, project_id, section_key, name, kind, enabled, order_index, settings_json
         FROM theme_sections WHERE id = ?1",
        params![id],
        map_section,
    )
    .optional()
    .map_err(AppError::from)
}

pub fn find_token(conn: &Connection, id: &str) -> Result<Option<DesignTokenDto>, AppError> {
    conn.query_row(
        "SELECT id, project_id, name, value, category, order_index
         FROM design_tokens WHERE id = ?1",
        params![id],
        map_token,
    )
    .optional()
    .map_err(AppError::from)
}

pub fn insert_page(
    conn: &Connection,
    id: &str,
    project_id: &str,
    name: &str,
    template_key: &str,
    kind: &str,
    order_index: i64,
    now: &str,
) -> Result<(), AppError> {
    conn.execute(
        "INSERT OR IGNORE INTO theme_pages
         (id, project_id, name, template_key, kind, order_index, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
        params![id, project_id, name, template_key, kind, order_index, now],
    )?;
    Ok(())
}

pub fn insert_section(
    conn: &Connection,
    record: &ThemeSectionRecord,
    now: &str,
) -> Result<(), AppError> {
    conn.execute(
        "INSERT OR IGNORE INTO theme_sections
         (id, project_id, section_key, name, kind, enabled, order_index, settings_json, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
        params![
            record.id,
            record.project_id,
            record.section_key,
            record.name,
            record.kind,
            if record.enabled { 1 } else { 0 },
            record.order_index,
            record.settings_json,
            now,
        ],
    )?;
    Ok(())
}

pub fn insert_token(
    conn: &Connection,
    record: &DesignTokenRecord,
    now: &str,
) -> Result<(), AppError> {
    conn.execute(
        "INSERT OR IGNORE INTO design_tokens
         (id, project_id, name, value, category, order_index, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
        params![
            record.id,
            record.project_id,
            record.name,
            record.value,
            record.category,
            record.order_index,
            now,
        ],
    )?;
    Ok(())
}

pub fn update_section(
    conn: &Connection,
    record: &ThemeSectionRecord,
    now: &str,
) -> Result<(), AppError> {
    let affected = conn.execute(
        "UPDATE theme_sections
         SET name = ?1, enabled = ?2, settings_json = ?3, updated_at = ?4
         WHERE id = ?5",
        params![
            record.name,
            if record.enabled { 1 } else { 0 },
            record.settings_json,
            now,
            record.id,
        ],
    )?;
    if affected == 0 {
        return Err(AppError::validation("No se encontró la sección del tema."));
    }
    Ok(())
}

pub fn update_token(conn: &Connection, id: &str, value: &str, now: &str) -> Result<(), AppError> {
    let affected = conn.execute(
        "UPDATE design_tokens SET value = ?1, updated_at = ?2 WHERE id = ?3",
        params![value, now, id],
    )?;
    if affected == 0 {
        return Err(AppError::validation("No se encontró el token de diseño."));
    }
    Ok(())
}

pub fn delete_pages_for_project(conn: &Connection, project_id: &str) -> Result<(), AppError> {
    conn.execute(
        "DELETE FROM theme_pages WHERE project_id = ?1",
        params![project_id],
    )?;
    Ok(())
}

pub fn delete_sections_for_project(conn: &Connection, project_id: &str) -> Result<(), AppError> {
    conn.execute(
        "DELETE FROM theme_sections WHERE project_id = ?1",
        params![project_id],
    )?;
    Ok(())
}

pub fn delete_tokens_for_project(conn: &Connection, project_id: &str) -> Result<(), AppError> {
    conn.execute(
        "DELETE FROM design_tokens WHERE project_id = ?1",
        params![project_id],
    )?;
    Ok(())
}
