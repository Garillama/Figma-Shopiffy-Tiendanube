use tauri::State;

use crate::db::AppDatabase;
use crate::error::CommandErrorDto;
use crate::services::theme_assets::{self, ThemeAssetDto};
use crate::services::theme_model::ThemeModelDto;
use crate::services::theme_publish::{self, PublishReadinessDto};
use crate::services::theme_versions::{self, ThemeVersionSummaryDto};
use crate::services::theme_zip_export::{self, ThemeZipExportDto};

#[tauri::command]
pub fn list_theme_assets(
    db: State<'_, AppDatabase>,
    project_id: String,
) -> Result<Vec<ThemeAssetDto>, CommandErrorDto> {
    theme_assets::list_theme_assets(&db, &project_id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn create_theme_version(
    db: State<'_, AppDatabase>,
    project_id: String,
    label: String,
) -> Result<ThemeVersionSummaryDto, CommandErrorDto> {
    theme_versions::create_theme_version(&db, &project_id, &label).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn list_theme_versions(
    db: State<'_, AppDatabase>,
    project_id: String,
) -> Result<Vec<ThemeVersionSummaryDto>, CommandErrorDto> {
    theme_versions::list_theme_versions(&db, &project_id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn restore_theme_version(
    db: State<'_, AppDatabase>,
    version_id: String,
) -> Result<ThemeModelDto, CommandErrorDto> {
    theme_versions::restore_theme_version(&db, &version_id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn validate_theme_for_publish(
    db: State<'_, AppDatabase>,
    project_id: String,
) -> Result<PublishReadinessDto, CommandErrorDto> {
    theme_publish::validate_theme_for_publish(&db, &project_id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn export_theme_zip(
    db: State<'_, AppDatabase>,
    project_id: String,
    destination_path: String,
) -> Result<ThemeZipExportDto, CommandErrorDto> {
    theme_zip_export::export_theme_zip(&db, &project_id, &destination_path)
        .map_err(CommandErrorDto::from)
}
