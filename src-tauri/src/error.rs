use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CommandErrorCode {
    ValidationError,
    ProjectNotFound,
    FolderNotFound,
    NotADirectory,
    DuplicateProjectPath,
    StorageError,
    OsOpenError,
    ShopifyCliNotFound,
    PreviewStartFailed,
    DesignAgentFailed,
    TerminalFailed,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandErrorDto {
    pub code: CommandErrorCode,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conflicting_project_name: Option<String>,
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Validation(String),

    #[error("{0}")]
    ProjectNotFound(String),

    #[error("{0}")]
    FolderNotFound(String),

    #[error("{0}")]
    NotADirectory(String),

    #[error("La carpeta ya está asignada al proyecto \"{conflicting_project_name}\".")]
    DuplicateProjectPath { conflicting_project_name: String },

    #[error("Error interno de almacenamiento local.")]
    Storage,

    #[error("{0}")]
    OsOpen(String),

    #[error("{0}")]
    ShopifyCliNotFound(String),

    #[error("{0}")]
    PreviewStartFailed(String),

    #[error("{0}")]
    DesignAgentFailed(String),

    #[error("{0}")]
    TerminalFailed(String),
}

impl AppError {
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }

    pub fn project_not_found(msg: impl Into<String>) -> Self {
        Self::ProjectNotFound(msg.into())
    }

    pub fn folder_not_found(msg: impl Into<String>) -> Self {
        Self::FolderNotFound(msg.into())
    }

    pub fn not_a_directory(msg: impl Into<String>) -> Self {
        Self::NotADirectory(msg.into())
    }

    pub fn duplicate_path(conflicting_project_name: impl Into<String>) -> Self {
        Self::DuplicateProjectPath {
            conflicting_project_name: conflicting_project_name.into(),
        }
    }

    pub fn os_open(msg: impl Into<String>) -> Self {
        Self::OsOpen(msg.into())
    }

    pub fn shopify_cli_not_found(msg: impl Into<String>) -> Self {
        Self::ShopifyCliNotFound(msg.into())
    }

    pub fn preview_start_failed(msg: impl Into<String>) -> Self {
        Self::PreviewStartFailed(msg.into())
    }

    pub fn design_agent_failed(msg: impl Into<String>) -> Self {
        Self::DesignAgentFailed(msg.into())
    }

    pub fn terminal_failed(msg: impl Into<String>) -> Self {
        Self::TerminalFailed(msg.into())
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(_: rusqlite::Error) -> Self {
        Self::Storage
    }
}

impl From<AppError> for CommandErrorDto {
    fn from(err: AppError) -> Self {
        let code = match &err {
            AppError::Validation(_) => CommandErrorCode::ValidationError,
            AppError::ProjectNotFound(_) => CommandErrorCode::ProjectNotFound,
            AppError::FolderNotFound(_) => CommandErrorCode::FolderNotFound,
            AppError::NotADirectory(_) => CommandErrorCode::NotADirectory,
            AppError::DuplicateProjectPath { .. } => CommandErrorCode::DuplicateProjectPath,
            AppError::Storage => CommandErrorCode::StorageError,
            AppError::OsOpen(_) => CommandErrorCode::OsOpenError,
            AppError::ShopifyCliNotFound(_) => CommandErrorCode::ShopifyCliNotFound,
            AppError::PreviewStartFailed(_) => CommandErrorCode::PreviewStartFailed,
            AppError::DesignAgentFailed(_) => CommandErrorCode::DesignAgentFailed,
            AppError::TerminalFailed(_) => CommandErrorCode::TerminalFailed,
        };
        let conflicting_project_name = match &err {
            AppError::DuplicateProjectPath {
                conflicting_project_name,
            } => Some(conflicting_project_name.clone()),
            _ => None,
        };
        Self {
            code,
            message: err.to_string(),
            conflicting_project_name,
        }
    }
}
