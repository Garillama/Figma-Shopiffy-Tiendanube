use tauri::State;

use crate::db::AppDatabase;
use crate::error::CommandErrorDto;
use crate::services::shopify_export::{self, ShopifyThemeExportDto};
use crate::services::shopify_theme::{self, ShopifyThemeInspectionDto};

#[tauri::command]
pub fn inspect_shopify_theme(
    db: State<'_, AppDatabase>,
    project_id: String,
) -> Result<ShopifyThemeInspectionDto, CommandErrorDto> {
    shopify_theme::inspect_shopify_theme(&db, &project_id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn export_shopify_theme(
    db: State<'_, AppDatabase>,
    project_id: String,
    destination_path: String,
) -> Result<ShopifyThemeExportDto, CommandErrorDto> {
    shopify_export::export_shopify_theme(&db, &project_id, &destination_path)
        .map_err(CommandErrorDto::from)
}
