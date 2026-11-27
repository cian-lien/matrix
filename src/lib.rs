pub mod cli;
pub mod error;
pub mod frameworks;
pub mod package_manager;
pub mod prompts;
pub mod template;
pub mod utils;

use std::path::Path;

use colored::Colorize;

use crate::cli::Cli;
use crate::error::Result;
use crate::package_manager::PackageManager;
use crate::template::GenerateOptions;

pub fn run(cli: Cli, interactive: bool) -> Result<()> {
    if cli.list_templates {
        println!("{}", frameworks::format_template_list());
        return Ok(());
    }

    println!("{}", "Create Vite Project".bright_cyan().bold());
    println!();

    // 1. 获取项目目录名
    let target_dir = prompts::get_project_name(&cli, interactive)?;

    // 2. 处理目录冲突
    prompts::handle_directory_conflict(&target_dir, cli.overwrite, interactive)?;

    // 3. 选择框架与模板变体
    let (_framework, variant) = prompts::select_framework_and_variant(&cli, interactive)?;

    // 4. 检测包管理器
    let pkg_manager = PackageManager::detect(cli.package_manager);

    // 5. 若为外部官方脚手架命令，直接委托执行
    if let Some(custom_command) = variant.custom_command() {
        pkg_manager.execute_custom_command(custom_command, &target_dir)?;
        return Ok(());
    }

    // 6. 确定合法的 package.json 包名
    let package_name = prompts::get_package_name(&target_dir, interactive)?;

    // 7. 是否启用 rolldown-vite
    let use_rolldown = prompts::ask_rolldown(cli.rolldown, interactive)?;

    // 8. 生成项目文件
    let target_path = Path::new(&target_dir);
    template::generate_project(&GenerateOptions {
        target_dir: target_path,
        package_name: &package_name,
        variant,
        use_rolldown,
    })?;

    // 9. 是否立即安装依赖并启动 dev server
    let immediate = prompts::ask_immediate(cli.immediate, interactive, &pkg_manager)?;

    if immediate {
        pkg_manager.install(target_path)?;
        pkg_manager.run_dev(target_path)?;
    } else {
        print_next_steps(&target_dir, &pkg_manager);
    }

    Ok(())
}

pub fn print_next_steps(target_dir: &str, pkg_manager: &PackageManager) {
    println!();
    println!("{}", "✨ Done! Now run:".bright_green().bold());
    println!();
    if target_dir != "." {
        println!(
            "  cd {}",
            utils::format_shell_path(target_dir).bright_cyan()
        );
    }
    println!("  {}", pkg_manager.install_command().bright_cyan());
    println!("  {}", pkg_manager.dev_command().bright_cyan());
    println!();
}
