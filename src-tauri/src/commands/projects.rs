use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::db::projects_repo::ProjectDto;
use crate::db::AppDatabase;
use crate::error::{AppError, CommandErrorDto};
use crate::services::project_service::{
    self, CreateProjectInput, ListProjectsFilter, UpdateProjectInput,
};

#[tauri::command]
pub fn list_projects(
    db: State<'_, AppDatabase>,
    filter: Option<ListProjectsFilter>,
) -> Result<Vec<ProjectDto>, CommandErrorDto> {
    project_service::list_projects(&db, filter).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn create_project(
    db: State<'_, AppDatabase>,
    input: CreateProjectInput,
) -> Result<ProjectDto, CommandErrorDto> {
    project_service::create_project(&db, input).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn update_project(
    db: State<'_, AppDatabase>,
    input: UpdateProjectInput,
) -> Result<ProjectDto, CommandErrorDto> {
    project_service::update_project(&db, input).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn delete_project(db: State<'_, AppDatabase>, id: String) -> Result<(), CommandErrorDto> {
    project_service::delete_project(&db, &id).map_err(CommandErrorDto::from)
}

#[tauri::command]
pub fn open_project_folder(
    app: AppHandle,
    db: State<'_, AppDatabase>,
    id: String,
) -> Result<(), CommandErrorDto> {
    let path = project_service::theme_path_for_open(&db, &id).map_err(CommandErrorDto::from)?;
    app.opener().open_path(&path, None::<&str>).map_err(|_| {
        CommandErrorDto::from(AppError::os_open(
            "No se pudo abrir la carpeta en el explorador del sistema.",
        ))
    })
}
