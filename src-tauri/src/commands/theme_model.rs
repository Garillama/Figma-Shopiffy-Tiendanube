use tauri::State;

use crate::db::theme_model_repo::{DesignTokenDto, ThemeSectionDto};
use crate::db::AppDatabase;
use crate::error::CommandErrorDto;
use crate::services::theme_model::{
    self, ThemeModelDto, UpdateDesignTokenInput, UpdateThemeSectionInput,
};

#[tauri::command]
pub fn load_theme_model(
    db: State<'_, AppDatabase>,
    project_id: String,
) -> Result<ThemeModelDto, CommandErrorDto> {
    theme_model::load_theme_model(&db, &project_id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn update_theme_section(
    db: State<'_, AppDatabase>,
    input: UpdateThemeSectionInput,
) -> Result<ThemeSectionDto, CommandErrorDto> {
    theme_model::update_theme_section(&db, input).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn update_design_token(
    db: State<'_, AppDatabase>,
    input: UpdateDesignTokenInput,
) -> Result<DesignTokenDto, CommandErrorDto> {
    theme_model::update_design_token(&db, input).map_err(CommandErrorDto::from)
}
