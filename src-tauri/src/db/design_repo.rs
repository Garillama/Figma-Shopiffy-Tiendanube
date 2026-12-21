use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct DesignDocumentRecord {
    pub project_id: String,
    pub name: String,
    pub document_json: String,
    pub created_at: String,
    pub updated_at: String,
}

pub fn get_document(
    conn: &Connection,
    project_id: &str,
) -> Result<Option<DesignDocumentRecord>, AppError> {
    conn.query_row(
        "SELECT project_id, name, document_json, created_at, updated_at
         FROM design_documents WHERE project_id = ?1",
        params![project_id],
        |row| {
            Ok(DesignDocumentRecord {
                project_id: row.get(0)?,
                name: row.get(1)?,
                document_json: row.get(2)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
            })
        },
    )
    .optional()
    .map_err(AppError::from)
}

pub fn save_document(conn: &Connection, record: &DesignDocumentRecord) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO design_documents (project_id, name, document_json, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(project_id) DO UPDATE SET
           name = excluded.name,
           document_json = excluded.document_json,
           updated_at = excluded.updated_at",
        params![
            record.project_id,
            record.name,
            record.document_json,
            record.created_at,
            record.updated_at,
        ],
    )?;
    Ok(())
}
