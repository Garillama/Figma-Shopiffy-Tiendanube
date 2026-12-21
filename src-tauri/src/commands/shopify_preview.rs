use tauri::State;

use crate::db::AppDatabase;
use crate::error::CommandErrorDto;
use crate::services::shopify_preview::{
    self, PreviewManager, StartStorefrontPreviewInput, StorefrontPreviewStateDto,
};

#[tauri::command]
pub fn get_storefront_preview_state(
    db: State<'_, AppDatabase>,
    manager: State<'_, PreviewManager>,
    project_id: String,
) -> Result<StorefrontPreviewStateDto, CommandErrorDto> {
    shopify_preview::get_storefront_preview_state(&db, &manager, &project_id)
        .map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn start_storefront_preview(
    db: State<'_, AppDatabase>,
    manager: State<'_, PreviewManager>,
    input: StartStorefrontPreviewInput,
) -> Result<StorefrontPreviewStateDto, CommandErrorDto> {
    shopify_preview::start_storefront_preview(&db, &manager, input).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn stop_storefront_preview(
    db: State<'_, AppDatabase>,
    manager: State<'_, PreviewManager>,
    project_id: String,
) -> Result<StorefrontPreviewStateDto, CommandErrorDto> {
    shopify_preview::stop_storefront_preview(&db, &manager, &project_id)
        .map_err(CommandErrorDto::from)
}
