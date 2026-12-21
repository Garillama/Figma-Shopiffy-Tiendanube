use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct ThemeVersionRecord {
    pub id: String,
    pub project_id: String,
    pub label: String,
    pub snapshot_json: String,
    pub created_at: String,
}

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ThemeVersionRecord> {
    Ok(ThemeVersionRecord {
        id: row.get(0)?,
        project_id: row.get(1)?,
        label: row.get(2)?,
        snapshot_json: row.get(3)?,
        created_at: row.get(4)?,
    })
}

pub fn insert_version(conn: &Connection, record: &ThemeVersionRecord) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO theme_versions (id, project_id, label, snapshot_json, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            record.id,
            record.project_id,
            record.label,
            record.snapshot_json,
            record.created_at,
        ],
    )?;
    Ok(())
}

pub fn list_versions(
    conn: &Connection,
    project_id: &str,
) -> Result<Vec<ThemeVersionRecord>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, project_id, label, snapshot_json, created_at
         FROM theme_versions WHERE project_id = ?1
         ORDER BY created_at DESC, rowid DESC",
    )?;
    let rows = stmt.query_map(params![project_id], map_row)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn find_version(conn: &Connection, id: &str) -> Result<Option<ThemeVersionRecord>, AppError> {
    conn.query_row(
        "SELECT id, project_id, label, snapshot_json, created_at
         FROM theme_versions WHERE id = ?1",
        params![id],
        map_row,
    )
    .optional()
    .map_err(AppError::from)
}
