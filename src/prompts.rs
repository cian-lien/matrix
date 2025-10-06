use std::path::Path;

use anyhow::Result;
use colored::Colorize;
use dialoguer::{Confirm, Input, Select, theme::ColorfulTheme};
use package_manager::PackageManager;

use crate::{
    cli::Cli,
    frameworks::{FRAMEWORKS, Framework, Variant},
    package_manager, utils,
};

/// 获取项目名称
pub fn get_project_name(cli: &Cli, interactive: bool) -> Result<String> {
    if let Some(name) = &cli.project_name {
        return Ok(utils::format_target_dir(name));
    }

    if !interactive {
        return Ok("web3-project".to_string());
    }

    let name: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Project name")
        .default("web3-project".to_string())
        .validate_with(|input: &String| -> Result<(), &str> {
            if utils::format_target_dir(input).is_empty() {
                Err("Invalid project name")
            } else {
                Ok(())
            }
        })
        .interact_text()?;

    Ok(utils::format_target_dir(&name))
}

/// 处理目录冲突
pub fn handle_directory_conflict(
    target_dir: &str,
    arg_overwrite: bool,
    interactive: bool,
) -> Result<()> {
    let path = Path::new(target_dir);

    if !path.exists() || utils::is_empty_dir(path)? {
        return Ok(());
    }

    // 是否已经通过参数覆盖？
    if arg_overwrite {
        utils::empty_dir(path)?;
        return Ok(());
    }

    if !interactive {
        anyhow::bail!(
            "Target directory '{}' is not empty. Use --overwrite to force.",
            target_dir
        );
    }

    let dir_display = if target_dir == "." {
        "Current directory"
    } else {
        target_dir
    };

    let options = vec![
        "Cancel operation",
        "Remove existing files and continue",
        "Ignore files and continue",
    ];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt(format!(
            "{} is not empty. How would you like to proceed?",
            dir_display
        ))
        .items(&options)
        .default(0)
        .interact()?;

    match selection {
        0 => anyhow::bail!("Operation cancelled."),
        1 => utils::empty_dir(path)?,
        2 => {}
        _ => unreachable!(),
    }

    Ok(())
}

pub fn get_package_name(target_dir: &str, interactive: bool) -> Result<String> {
    let dir_name = Path::new(target_dir)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("web3-project");

    if utils::is_valid_package_name(dir_name) {
        return Ok(dir_name.to_string());
    }

    let valid_name = utils::to_valid_package_name(dir_name);

    if !interactive {
        return Ok(valid_name);
    }

    let name: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Package name")
        .default(valid_name.clone())
        .validate_with(|input: &String| -> Result<(), &str> {
            if utils::is_valid_package_name(input) {
                Ok(())
            } else {
                Err("Invalid package name")
            }
        })
        .interact_text()?;

    Ok(name)
}

pub fn select_framework_and_variant(cli: &Cli, interactive: bool) -> Result<(Framework, Variant)> {
    if let Some(template_name) = &cli.template {
        return find_template_by_name(template_name);
    }

    if !interactive {
        let framework = &FRAMEWORKS[0];
        let variant = &framework.variants[0];
        return Ok((framework.clone(), variant.clone()));
    }

    let framework_names: Vec<String> = FRAMEWORKS
        .iter()
        .map(|f| format!("{}", f.display.color(f.color)))
        .collect();

    let framework_index = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a framework")
        .items(&framework_names)
        .default(0)
        .interact()?;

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
        .interact()?;

    let variant = &framework.variants[variant_index];

    Ok((framework.clone(), variant.clone()))
}

pub fn ask_rolldown(arg_rolldown: Option<bool>, interactive: bool) -> Result<bool> {
    if let Some(use_rolldown) = arg_rolldown {
        return Ok(use_rolldown);
    }

    if !interactive {
        return Ok(false);
    }

    let use_rolldown = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Use rolldown-vite(Experimental)?")
        .default(false)
        .interact()?;

    Ok(use_rolldown)
}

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
        .interact()?;

    Ok(immediate)
}

fn find_template_by_name(template_name: &str) -> Result<(Framework, Variant)> {
    for framework in FRAMEWORKS.iter() {
        for variant in &framework.variants {
            if variant.name == template_name {
                return Ok((framework.clone(), variant.clone()));
            }
        }
    }

    anyhow::bail!("Template '{}' not found", template_name)
}
