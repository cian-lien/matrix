use std::io;
use std::path::Path;

use colored::Colorize;
use dialoguer::{Confirm, Input, Select, theme::ColorfulTheme};

use crate::cli::Cli;
use crate::error::{AppError, Result};
use crate::frameworks::{
    FRAMEWORKS, Framework, Variant, all_template_names, find_variant_by_name,
};
use crate::package_manager::PackageManager;
use crate::utils;

fn map_prompt_err(err: dialoguer::Error) -> AppError {
    match &err {
        dialoguer::Error::IO(io_err) if io_err.kind() == io::ErrorKind::Interrupted => {
            AppError::Cancelled
        }
        _ => AppError::Prompt(err),
    }
}

/// 获取项目目录名
pub fn get_project_name(cli: &Cli, interactive: bool) -> Result<String> {
    if let Some(name) = &cli.project_name {
        let formatted = utils::format_target_dir(name);
        if formatted.is_empty() {
            return Err(AppError::InvalidProjectName(name.clone()));
        }
        return Ok(formatted);
    }

    if !interactive {
        return Ok(utils::DEFAULT_PROJECT_NAME.to_string());
    }

    let name: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Project name")
        .default(utils::DEFAULT_PROJECT_NAME.to_string())
        .validate_with(|input: &String| -> std::result::Result<(), &str> {
            if utils::format_target_dir(input).is_empty() {
                Err("Project name cannot be empty")
            } else {
                Ok(())
            }
        })
        .interact_text()
        .map_err(map_prompt_err)?;

    Ok(utils::format_target_dir(&name))
}

/// 处理目录冲突（自动保留 `.git`）
pub fn handle_directory_conflict(
    target_dir: &str,
    arg_overwrite: bool,
    interactive: bool,
) -> Result<()> {
    let path = Path::new(target_dir);

    if !path.exists() {
        return Ok(());
    }

    if !path.is_dir() {
        return Err(AppError::TargetIsFile(path.to_path_buf()));
    }

    if utils::is_empty_dir(path)? {
        return Ok(());
    }

    if arg_overwrite {
        utils::empty_dir(path)?;
        return Ok(());
    }

    if !interactive {
        return Err(AppError::TargetDirNotEmpty(path.to_path_buf()));
    }

    let dir_display = if target_dir == "." {
        "Current directory"
    } else {
        target_dir
    };

    let options = [
        "Cancel operation",
        "Remove existing files and continue",
        "Ignore files and continue",
    ];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt(format!(
            "{dir_display} is not empty. How would you like to proceed?"
        ))
        .items(&options)
        .default(0)
        .interact_opt()
        .map_err(map_prompt_err)?;

    match selection {
        None | Some(0) => return Err(AppError::Cancelled),
        Some(1) => utils::empty_dir(path)?,
        Some(2) => {}
        Some(_) => unreachable!(),
    }

    Ok(())
}

/// 推导或交互式确认合法的 npm package name
pub fn get_package_name(target_dir: &str, interactive: bool) -> Result<String> {
    let dir_name = utils::resolve_default_dir_name(target_dir);

    if utils::is_valid_package_name(&dir_name) {
        return Ok(dir_name);
    }

    let valid_name = utils::to_valid_package_name(&dir_name);

    if !interactive {
        return Ok(valid_name);
    }

    let name: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Package name")
        .default(valid_name)
        .validate_with(|input: &String| -> std::result::Result<(), &str> {
            if utils::is_valid_package_name(input) {
                Ok(())
            } else {
                Err("Invalid package.json name")
            }
        })
        .interact_text()
        .map_err(map_prompt_err)?;

    Ok(name)
}

/// 选择框架与模板变体
pub fn select_framework_and_variant(
    cli: &Cli,
    interactive: bool,
) -> Result<(&'static Framework, &'static Variant)> {
    if let Some(template_name) = &cli.template {
        return find_variant_by_name(template_name).ok_or_else(|| AppError::TemplateNotFound {
            name: template_name.clone(),
            available: all_template_names().into_iter().map(String::from).collect(),
        });
    }

    if !interactive {
        let framework = &FRAMEWORKS[0];
        let variant = &framework.variants[0];
        return Ok((framework, variant));
    }

    let framework_names: Vec<String> = FRAMEWORKS
        .iter()
        .map(|f| format!("{}", f.display.color(f.color)))
        .collect();

    let framework_index = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a framework")
        .items(&framework_names)
        .default(0)
        .interact_opt()
        .map_err(map_prompt_err)?
        .ok_or(AppError::Cancelled)?;

    let framework = &FRAMEWORKS[framework_index];

    let variant_names: Vec<String> = framework
        .variants
        .iter()
        .map(|v| format!("{}", v.display.color(v.color)))
        .collect();

    let variant_index = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a variant")
        .items(&variant_names)
        .default(0)
        .interact_opt()
        .map_err(map_prompt_err)?
        .ok_or(AppError::Cancelled)?;

    let variant = &framework.variants[variant_index];

    Ok((framework, variant))
}

/// 询问是否启用实验性的 rolldown-vite
pub fn ask_rolldown(arg_rolldown: Option<bool>, interactive: bool) -> Result<bool> {
    if let Some(use_rolldown) = arg_rolldown {
        return Ok(use_rolldown);
    }

    if !interactive {
        return Ok(false);
    }

    let use_rolldown = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Use rolldown-vite (Experimental)?")
        .default(false)
        .interact_opt()
        .map_err(map_prompt_err)?
        .ok_or(AppError::Cancelled)?;

    Ok(use_rolldown)
}

/// 询问是否立即安装依赖并启动开发服务
pub fn ask_immediate(
    arg_immediate: Option<bool>,
    interactive: bool,
    pkg_manager: &PackageManager,
) -> Result<bool> {
    if let Some(immediate) = arg_immediate {
        return Ok(immediate);
    }

    if !interactive {
        return Ok(false);
    }

    let immediate = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt(format!(
            "Install with {} and start now?",
            pkg_manager.name()
        ))
        .default(false)
        .interact_opt()
        .map_err(map_prompt_err)?
        .ok_or(AppError::Cancelled)?;

    Ok(immediate)
}
