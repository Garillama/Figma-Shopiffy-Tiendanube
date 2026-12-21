use tauri::State;

use crate::db::AppDatabase;
use crate::error::CommandErrorDto;
use crate::services::shopify_theme::{self, ShopifyThemeInspectionDto};

#[tauri::command]
pub fn inspect_shopify_theme(
    db: State<'_, AppDatabase>,
    project_id: String,
) -> Result<ShopifyThemeInspectionDto, CommandErrorDto> {
    shopify_theme::inspect_shopify_theme(&db, &project_id).map_err(CommandErrorDto::from)
}
