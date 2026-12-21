use tauri::State;

use crate::db::AppDatabase;
use crate::error::CommandErrorDto;
use crate::services::design_context::{self, DesignContextDto, UpdateDesignContextInput};

#[tauri::command]
pub fn get_project_design_context(
    db: State<'_, AppDatabase>,
    project_id: String,
) -> Result<DesignContextDto, CommandErrorDto> {
    design_context::get_project_design_context(&db, &project_id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn refresh_project_design_context(
    db: State<'_, AppDatabase>,
    project_id: String,
) -> Result<DesignContextDto, CommandErrorDto> {
    design_context::refresh_project_design_context(&db, &project_id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn update_project_design_context_notes(
    db: State<'_, AppDatabase>,
    input: UpdateDesignContextInput,
) -> Result<DesignContextDto, CommandErrorDto> {
    design_context::update_project_design_context_notes(&db, input).map_err(CommandErrorDto::from)
}
