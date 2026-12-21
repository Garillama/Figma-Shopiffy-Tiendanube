use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct PreviewSettingsRecord {
    pub project_id: String,
    pub shopify_store: String,
    pub shopify_theme_id: Option<String>,
    pub port: u16,
    pub updated_at: String,
}

pub fn get_settings(
    conn: &Connection,
    project_id: &str,
) -> Result<Option<PreviewSettingsRecord>, AppError> {
    conn.query_row(
        "SELECT project_id, shopify_store, shopify_theme_id, port, updated_at
         FROM project_preview_settings WHERE project_id = ?1",
        params![project_id],
        |row| {
            Ok(PreviewSettingsRecord {
                project_id: row.get(0)?,
                shopify_store: row.get(1)?,
                shopify_theme_id: row.get(2)?,
                port: row.get::<_, i64>(3)? as u16,
                updated_at: row.get(4)?,
            })
        },
    )
    .optional()
    .map_err(AppError::from)
}

pub fn save_settings(conn: &Connection, record: &PreviewSettingsRecord) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO project_preview_settings
         (project_id, shopify_store, shopify_theme_id, port, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(project_id) DO UPDATE SET
           shopify_store = excluded.shopify_store,
           shopify_theme_id = excluded.shopify_theme_id,
           port = excluded.port,
           updated_at = excluded.updated_at",
        params![
            record.project_id,
            record.shopify_store,
            record.shopify_theme_id,
            record.port as i64,
            record.updated_at,
        ],
    )?;
    Ok(())
}
