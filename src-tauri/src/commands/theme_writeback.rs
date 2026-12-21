use tauri::State;

use crate::db::AppDatabase;
use crate::error::CommandErrorDto;
use crate::services::theme_writeback::{self, ApplyThemeModelInput, ApplyThemeModelResultDto};

#[tauri::command]
pub fn apply_theme_model_to_source(
    db: State<'_, AppDatabase>,
    input: ApplyThemeModelInput,
) -> Result<ApplyThemeModelResultDto, CommandErrorDto> {
    theme_writeback::apply_theme_model_to_source(&db, input).map_err(CommandErrorDto::from)
}
