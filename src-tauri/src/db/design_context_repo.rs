use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct DesignContextRecord {
    pub project_id: String,
    pub context_json: String,
    pub notes: Option<String>,
    pub updated_at: String,
}

pub fn get_context(
    conn: &Connection,
    project_id: &str,
) -> Result<Option<DesignContextRecord>, AppError> {
    conn.query_row(
        "SELECT project_id, context_json, notes, updated_at
         FROM project_design_context WHERE project_id = ?1",
        params![project_id],
        |row| {
            Ok(DesignContextRecord {
                project_id: row.get(0)?,
                context_json: row.get(1)?,
                notes: row.get(2)?,
                updated_at: row.get(3)?,
            })
        },
    )
    .optional()
    .map_err(AppError::from)
}

pub fn save_context(conn: &Connection, record: &DesignContextRecord) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO project_design_context (project_id, context_json, notes, updated_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(project_id) DO UPDATE SET
           context_json = excluded.context_json,
           notes = excluded.notes,
           updated_at = excluded.updated_at",
        params![
            record.project_id,
            record.context_json,
            record.notes,
            record.updated_at,
        ],
    )?;
    Ok(())
}
