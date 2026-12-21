use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CommandErrorCode {
    ValidationError,
    DuplicateActiveFolder,
    FolderNotFound,
    FolderAccessDenied,
    NotADirectory,
    ProjectNotFound,
    StorageError,
    OsOpenError,
    TaskNotFound,
    ProjectArchived,
    McpConfigError,
    McpConnectionError,
    McpProtocolError,
    SyncBindingNotFound,
    SyncError,
    OrcaCliNotFound,
    OrcaCommandError,
    OrcaInvalidOutput,
    OrcaTaskLinkNotFound,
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

    #[error("La carpeta ya está asignada al proyecto activo \"{conflicting_project_name}\".")]
    DuplicateActiveFolder { conflicting_project_name: String },

    #[error("{0}")]
    FolderNotFound(String),

    #[error("{0}")]
    FolderAccessDenied(String),

    #[error("{0}")]
    NotADirectory(String),

    #[error("{0}")]
    ProjectNotFound(String),

    #[error("Error interno de almacenamiento local.")]
    Storage,

    #[error("{0}")]
    OsOpen(String),

    #[error("{0}")]
    TaskNotFound(String),

    #[error("No se pueden asignar tareas a un proyecto archivado.")]
    ProjectArchived,

    #[error("{0}")]
    McpConfig(String),

    #[error("{0}")]
    McpConnection(String),

    #[error("{0}")]
    McpProtocol(String),

    #[error("{0}")]
    SyncBindingNotFound(String),

    #[error("{0}")]
    SyncError(String),

    #[error("{0}")]
    OrcaCliNotFound(String),

    #[error("{0}")]
    OrcaCommandError(String),

    #[error("{0}")]
    OrcaInvalidOutput(String),

    #[error("{0}")]
    OrcaTaskLinkNotFound(String),
}

impl AppError {
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }

    pub fn folder_not_found(msg: impl Into<String>) -> Self {
        Self::FolderNotFound(msg.into())
    }

    pub fn folder_access_denied(msg: impl Into<String>) -> Self {
        Self::FolderAccessDenied(msg.into())
    }

    pub fn not_a_directory(msg: impl Into<String>) -> Self {
        Self::NotADirectory(msg.into())
    }

    pub fn project_not_found(msg: impl Into<String>) -> Self {
        Self::ProjectNotFound(msg.into())
    }

    pub fn os_open(msg: impl Into<String>) -> Self {
        Self::OsOpen(msg.into())
    }

    pub fn task_not_found(msg: impl Into<String>) -> Self {
        Self::TaskNotFound(msg.into())
    }

    pub fn mcp_config(msg: impl Into<String>) -> Self {
        Self::McpConfig(msg.into())
    }

    pub fn mcp_connection(msg: impl Into<String>) -> Self {
        Self::McpConnection(msg.into())
    }

    pub fn mcp_protocol(msg: impl Into<String>) -> Self {
        Self::McpProtocol(msg.into())
    }

    pub fn sync_binding_not_found(msg: impl Into<String>) -> Self {
        Self::SyncBindingNotFound(msg.into())
    }

    pub fn sync_error(msg: impl Into<String>) -> Self {
        Self::SyncError(msg.into())
    }

    pub fn orca_cli_not_found(msg: impl Into<String>) -> Self {
        Self::OrcaCliNotFound(msg.into())
    }

    pub fn orca_command_error(msg: impl Into<String>) -> Self {
        Self::OrcaCommandError(msg.into())
    }

    pub fn orca_invalid_output(msg: impl Into<String>) -> Self {
        Self::OrcaInvalidOutput(msg.into())
    }

    pub fn orca_task_link_not_found(msg: impl Into<String>) -> Self {
        Self::OrcaTaskLinkNotFound(msg.into())
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(_err: rusqlite::Error) -> Self {
        Self::Storage
    }
}

impl From<AppError> for CommandErrorDto {
    fn from(err: AppError) -> Self {
        match err {
            AppError::Validation(message) => Self {
                code: CommandErrorCode::ValidationError,
                message,
                conflicting_project_name: None,
            },
            AppError::DuplicateActiveFolder {
                conflicting_project_name,
            } => Self {
                code: CommandErrorCode::DuplicateActiveFolder,
                message: format!(
                    "La carpeta ya está asignada al proyecto activo \"{conflicting_project_name}\"."
                ),
                conflicting_project_name: Some(conflicting_project_name),
            },
            AppError::FolderNotFound(message) => Self {
                code: CommandErrorCode::FolderNotFound,
                message,
                conflicting_project_name: None,
            },
            AppError::FolderAccessDenied(message) => Self {
                code: CommandErrorCode::FolderAccessDenied,
                message,
                conflicting_project_name: None,
            },
            AppError::NotADirectory(message) => Self {
                code: CommandErrorCode::NotADirectory,
                message,
                conflicting_project_name: None,
            },
            AppError::ProjectNotFound(message) => Self {
                code: CommandErrorCode::ProjectNotFound,
                message,
                conflicting_project_name: None,
            },
            AppError::Storage => Self {
                code: CommandErrorCode::StorageError,
                message: "Ocurrió un error al acceder a la base de datos local.".to_string(),
                conflicting_project_name: None,
            },
            AppError::OsOpen(message) => Self {
                code: CommandErrorCode::OsOpenError,
                message,
                conflicting_project_name: None,
            },
            AppError::TaskNotFound(message) => Self {
                code: CommandErrorCode::TaskNotFound,
                message,
                conflicting_project_name: None,
            },
            AppError::ProjectArchived => Self {
                code: CommandErrorCode::ProjectArchived,
                message: "No se pueden asignar tareas a un proyecto archivado.".to_string(),
                conflicting_project_name: None,
            },
            AppError::McpConfig(message) => Self {
                code: CommandErrorCode::McpConfigError,
                message,
                conflicting_project_name: None,
            },
            AppError::McpConnection(message) => Self {
                code: CommandErrorCode::McpConnectionError,
                message,
                conflicting_project_name: None,
            },
            AppError::McpProtocol(message) => Self {
                code: CommandErrorCode::McpProtocolError,
                message,
                conflicting_project_name: None,
            },
            AppError::SyncBindingNotFound(message) => Self {
                code: CommandErrorCode::SyncBindingNotFound,
                message,
                conflicting_project_name: None,
            },
            AppError::SyncError(message) => Self {
                code: CommandErrorCode::SyncError,
                message,
                conflicting_project_name: None,
            },
            AppError::OrcaCliNotFound(message) => Self {
                code: CommandErrorCode::OrcaCliNotFound,
                message,
                conflicting_project_name: None,
            },
            AppError::OrcaCommandError(message) => Self {
                code: CommandErrorCode::OrcaCommandError,
                message,
                conflicting_project_name: None,
            },
            AppError::OrcaInvalidOutput(message) => Self {
                code: CommandErrorCode::OrcaInvalidOutput,
                message,
                conflicting_project_name: None,
            },
            AppError::OrcaTaskLinkNotFound(message) => Self {
                code: CommandErrorCode::OrcaTaskLinkNotFound,
                message,
                conflicting_project_name: None,
            },
        }
    }
}
