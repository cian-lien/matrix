use std::path::PathBuf;
use thiserror::Error;

pub type Result<T> = std::result::Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Operation cancelled.")]
    Cancelled,

    #[error("Invalid project name: '{0}'")]
    InvalidProjectName(String),

    #[error("Target path '{}' exists and is a file, not a directory.", .0.display())]
    TargetIsFile(PathBuf),

    #[error("Target directory '{}' is not empty. Use --overwrite to force.", .0.display())]
    TargetDirNotEmpty(PathBuf),

    #[error("Template '{name}' not found.\nAvailable templates: {}", available.join(", "))]
    TemplateNotFound {
        name: String,
        available: Vec<String>,
    },

    #[error("Embedded template '{0}' is missing from binary assets.")]
    MissingEmbeddedTemplate(String),

    #[error("Template '{0}' is configured as a custom command, not an embedded template.")]
    NotEmbeddedTemplate(String),

    #[error("Expected file '{}' was not found while applying template transform.", .0.display())]
    MissingTemplateFile(PathBuf),

    #[error("Package manager '{name}' was not found in PATH. Please install it or choose another with --package-manager.")]
    PackageManagerNotFound { name: String },

    #[error("Invalid custom command template: '{0}'")]
    InvalidCustomCommand(String),

    #[error("Command '{command}' failed{}", format_exit_code(*.code))]
    CommandFailed { command: String, code: Option<i32> },

    #[error("Interactive prompt failed: {0}")]
    Prompt(#[from] dialoguer::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

fn format_exit_code(code: Option<i32>) -> String {
    match code {
        Some(c) => format!(" with exit code {c}"),
        None => " (terminated by signal)".to_string(),
    }
}
