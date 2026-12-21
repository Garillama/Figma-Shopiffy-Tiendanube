use tauri::{AppHandle, Manager, State};

use crate::db::AppDatabase;
use crate::error::{AppError, CommandErrorDto};
use crate::services::agent_terminal::{
    self, AgentTerminalSessionDto, StartAgentTerminalInput, TerminalManager,
};

#[tauri::command(async)]
pub fn start_agent_terminal(
    app: AppHandle,
    db: State<'_, AppDatabase>,
    manager: State<'_, TerminalManager>,
    input: StartAgentTerminalInput,
) -> Result<AgentTerminalSessionDto, CommandErrorDto> {
    let context_root = app.path().app_data_dir().map_err(|_| {
        CommandErrorDto::from(AppError::terminal_failed(
            "No se pudo resolver la carpeta de datos de Theme Studio.",
        ))
    })?;
    agent_terminal::start_terminal(&app, &db, &manager, &context_root, input)
        .map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn write_agent_terminal(
    manager: State<'_, TerminalManager>,
    session_id: String,
    data: String,
) -> Result<(), CommandErrorDto> {
    manager
        .write(&session_id, &data)
        .map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn resize_agent_terminal(
    manager: State<'_, TerminalManager>,
    session_id: String,
    cols: u16,
    rows: u16,
) -> Result<(), CommandErrorDto> {
    manager
        .resize(&session_id, cols, rows)
        .map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn close_agent_terminal(
    manager: State<'_, TerminalManager>,
    session_id: String,
) -> Result<(), CommandErrorDto> {
    manager.close(&session_id).map_err(CommandErrorDto::from)
}
