use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct DesignAgentRunRecord {
    pub id: String,
    pub project_id: String,
    pub brief: String,
    pub coordinator: String,
    pub specialists_json: String,
    pub status: String,
    pub result_markdown: Option<String>,
    pub document_json: Option<String>,
    pub stages_json: String,
    pub error: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<DesignAgentRunRecord> {
    Ok(DesignAgentRunRecord {
        id: row.get(0)?,
        project_id: row.get(1)?,
        brief: row.get(2)?,
        coordinator: row.get(3)?,
        specialists_json: row.get(4)?,
        status: row.get(5)?,
        result_markdown: row.get(6)?,
        document_json: row.get(7)?,
        stages_json: row.get(8)?,
        error: row.get(9)?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}

pub fn insert_run(conn: &Connection, record: &DesignAgentRunRecord) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO design_agent_runs
         (id, project_id, brief, coordinator, specialists_json, status,
          result_markdown, document_json, stages_json, error, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            record.id,
            record.project_id,
            record.brief,
            record.coordinator,
            record.specialists_json,
            record.status,
            record.result_markdown,
            record.document_json,
            record.stages_json,
            record.error,
            record.created_at,
            record.updated_at,
        ],
    )?;
    Ok(())
}

pub fn list_runs(
    conn: &Connection,
    project_id: &str,
    limit: usize,
) -> Result<Vec<DesignAgentRunRecord>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, project_id, brief, coordinator, specialists_json, status,
                result_markdown, document_json, stages_json, error, created_at, updated_at
         FROM design_agent_runs WHERE project_id = ?1
         ORDER BY created_at DESC, rowid DESC LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![project_id, limit as i64], map_row)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn find_run(conn: &Connection, id: &str) -> Result<Option<DesignAgentRunRecord>, AppError> {
    conn.query_row(
        "SELECT id, project_id, brief, coordinator, specialists_json, status,
                result_markdown, document_json, stages_json, error, created_at, updated_at
         FROM design_agent_runs WHERE id = ?1",
        params![id],
        map_row,
    )
    .optional()
    .map_err(AppError::from)
}
