use clap::Parser;

use crate::package_manager::PackageManager;

#[derive(Parser, Debug, Clone)]
#[command(name = "create-vite")]
#[command(version)]
#[command(about = "Create a new Vite project", long_about = None)]
#[command(after_help = include_str!("../HELP.txt"))]
pub struct Cli {
    /// Name of the project directory (optional, prompts in interactive mode)
    pub project_name: Option<String>,

    /// Specify a template for the project (use --list-templates to inspect all)
    #[arg(short = 't', long)]
    pub template: Option<String>,

    /// Overwrite target directory if it is not empty (preserves .git)
    #[arg(long)]
    pub overwrite: bool,

    /// Install dependencies and start dev server immediately after scaffolding
    #[arg(
        short = 'i',
        long,
        num_args = 0..=1,
        default_missing_value = "true",
        value_name = "BOOL"
    )]
    pub immediate: Option<bool>,

    /// Use rolldown-vite (experimental)
    #[arg(
        long,
        num_args = 0..=1,
        default_missing_value = "true",
        value_name = "BOOL"
    )]
    pub rolldown: Option<bool>,

    /// Force or disable interactive mode
    #[arg(
        long,
        num_args = 0..=1,
        default_missing_value = "true",
        value_name = "BOOL"
    )]
    pub interactive: Option<bool>,

    /// Override auto-detected package manager
    #[arg(short = 'p', long = "package-manager", value_enum)]
    pub package_manager: Option<PackageManager>,

    /// List all available templates and exit
    #[arg(long = "list-templates")]
    pub list_templates: bool,
}
