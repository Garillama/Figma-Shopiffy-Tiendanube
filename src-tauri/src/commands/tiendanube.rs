use tauri::State;

use crate::db::AppDatabase;
use crate::error::CommandErrorDto;
use crate::services::tiendanube_export::{self, TiendanubeThemeExportDto};
use crate::services::tiendanube_theme::{self, TiendanubeThemeInspectionDto};

#[tauri::command]
pub fn inspect_tiendanube_theme(
    db: State<'_, AppDatabase>,
    project_id: String,
) -> Result<TiendanubeThemeInspectionDto, CommandErrorDto> {
    tiendanube_theme::inspect_tiendanube_theme(&db, &project_id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn export_tiendanube_theme(
    db: State<'_, AppDatabase>,
    project_id: String,
    destination_path: String,
) -> Result<TiendanubeThemeExportDto, CommandErrorDto> {
    tiendanube_export::export_tiendanube_theme(&db, &project_id, &destination_path)
        .map_err(CommandErrorDto::from)
}
