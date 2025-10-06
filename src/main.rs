use anyhow::{Ok, Result};
use colored::Colorize;
use std::io::IsTerminal;

mod cli;
mod frameworks;
mod package_manager;
mod prompts;
mod template;
mod utils;

use clap::Parser;
use cli::Cli;

use package_manager::PackageManager;

fn main() -> Result<()> {
    let cli = Cli::parse();

    let interactive = cli
        .interactive
        .unwrap_or_else(|| std::io::stdout().is_terminal());

    run(cli, interactive)?;
    Ok(())
}

fn run(cli: Cli, interactive: bool) -> Result<()> {
    println!("{}", "Create Project".bright_cyan().bold());
    println!();

    // 获取项目名
    let target_dir = prompts::get_project_name(&cli, interactive)?;

    // 处理目录冲突
    prompts::handle_directory_conflict(&target_dir, cli.overwrite, interactive)?;

    // 获取包名称（如果项目名称正确则直接使用项目名称）
    let package_name = prompts::get_package_name(&target_dir, interactive)?;

    // 选择框架和变体
    let (framework, variant) = prompts::select_framework_and_variant(&cli, interactive)?;

    if let Some(custom_command) = &variant.custom_command {
        execute_custom_command(&custom_command, &target_dir)?;
        return Ok(());
    }

    // let use_rolldown = prompts::ask_rolldown(cli.rolldown, interactive)?;

    // 生成项目
    template::generate_project(&target_dir, &package_name, &variant.name)?;

    let pkg_manager = PackageManager::detect();

    let immediate = prompts::ask_immediate(cli.immediate, interactive, &pkg_manager)?;

    if immediate {
        pkg_manager.install(&target_dir)?;
        pkg_manager.run_dev(&target_dir)?;
    } else {
        print_next_steps(&target_dir, &pkg_manager)?;
    }

    Ok(())
}

fn print_next_steps(target_dir: &str, pkg_manager: &PackageManager) -> Result<()> {
    println!();
    println!("{}", "✨ Done! Now run:".bright_green().bold());
    println!();
    println!("  cd {}", target_dir.bright_cyan());
    println!("  {}", pkg_manager.install_command().bright_cyan());
    println!("  {}", pkg_manager.dev_command().bright_cyan());
    println!();
    Ok(())
}

fn execute_custom_command(command: &str, target_dir: &str) -> Result<()> {
    use std::process::Command;

    let replaced_command = command.replace("TARGET_DIR", target_dir);
    let parts: Vec<&str> = replaced_command.split_whitespace().collect();

    let status = Command::new(parts[0]).args(&parts[1..]).status()?;

    if !status.success() {
        anyhow::bail!("Custom command failed");
    }

    Ok(())
}
