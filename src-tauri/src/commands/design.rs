use tauri::State;

use crate::db::AppDatabase;
use crate::error::CommandErrorDto;
use crate::services::design_document::{self, DesignDocumentDto, SaveDesignDocumentInput};

#[tauri::command]
pub fn load_design_document(
    db: State<'_, AppDatabase>,
    project_id: String,
) -> Result<DesignDocumentDto, CommandErrorDto> {
    design_document::load_design_document(&db, &project_id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn save_design_document(
    db: State<'_, AppDatabase>,
    input: SaveDesignDocumentInput,
) -> Result<DesignDocumentDto, CommandErrorDto> {
    design_document::save_design_document(&db, input).map_err(CommandErrorDto::from)
}
