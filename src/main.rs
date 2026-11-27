use std::io::IsTerminal;
use std::process::ExitCode;

use clap::Parser;
use colored::Colorize;

use create_vite_rs::cli::Cli;
use create_vite_rs::error::AppError;

fn main() -> ExitCode {
    let cli = Cli::parse();

    let interactive = cli
        .interactive
        .unwrap_or_else(|| std::io::stdin().is_terminal() && std::io::stdout().is_terminal());

    match create_vite_rs::run(cli, interactive) {
        Ok(()) => ExitCode::SUCCESS,
        Err(AppError::Cancelled) => {
            eprintln!("{}", "✖ Operation cancelled.".yellow());
            ExitCode::from(130)
        }
        Err(err) => {
            eprintln!("{} {}", "✖ Error:".red().bold(), err);
            ExitCode::FAILURE
        }
    }
}
