use std::{fs, path::Path};

use anyhow::{Context, Ok, Result};
use include_dir::{Dir, include_dir};
use serde_json::Value;

static TEMPLATES: Dir = include_dir!("$CARGO_MANIFEST_DIR/templates");

pub fn generate_project(
    target_dir: &str,
    package_name: &str,
    template_name: &str,
    // use_rolldown: bool,
) -> Result<()> {
    println!("Generating project...");

    fs::create_dir_all(target_dir)?;

    let template_dir = TEMPLATES
        .get_dir(&format!("template-{}", template_name))
        .context("Template not found")?;

    // 复制所有文件
    copy_template_files(template_dir, target_dir, package_name)?;

    // 处理 package.json
    process_package_json(target_dir, package_name)?;

    if template_name.contains("-swc-") {
        setup_react_swc(target_dir)?;
    } else if template_name.contains("-compiler-") {
        setup_react_compiler(target_dir)?;
    }

    println!("Project generated successfully!");
    Ok(())
}

fn copy_template_files(template_dir: &Dir, target_dir: &str, package_name: &str) -> Result<()> {
    copy_dir_recursive(
        template_dir,
        Path::new(target_dir),
        Path::new(""),
        package_name,
    )
}

fn copy_dir_recursive(
    source_dir: &Dir,
    target_base: &Path,
    relative_path: &Path,
    package_name: &str,
) -> Result<()> {
    for entry in source_dir.entries() {
        match entry {
            include_dir::DirEntry::Dir(dir) => {
                let dir_name = dir.path().file_name().unwrap();
                let new_relative = relative_path.join(dir_name);
                let dest = target_base.join(&new_relative);
                fs::create_dir_all(&dest)?;
                copy_dir_recursive(dir, target_base, &new_relative, package_name)?;
            }
            include_dir::DirEntry::File(file) => {
                let file_name = file.path().file_name().unwrap().to_str().unwrap();

                // 重命名特殊文件
                let dest_name = match file_name {
                    "_gitignore" => ".gitignore",
                    name => name,
                };

                let dest = target_base.join(relative_path).join(dest_name);

                if file_name == "index.html" {
                    let content = file.contents_utf8().context("Invalid UTF-8")?;
                    let updated = content.replace(
                        "<title>Vite App</title>",
                        &format!("<title>{}</title>", package_name),
                    );

                    fs::write(dest, updated)?;
                } else {
                    fs::write(&dest, file.contents())?;
                }
            }
        }
    }
    Ok(())
}

fn process_package_json(target_dir: &str, package_name: &str) -> Result<()> {
    let pkg_path = Path::new(target_dir).join("package.json");
    let content = fs::read_to_string(&pkg_path)?;

    let mut pkg: Value = serde_json::from_str(&content)?;

    // 更新包名
    pkg["name"] = Value::String(package_name.to_string());

    let formatted = serde_json::to_string_pretty(&pkg)?;
    fs::write(&pkg_path, formatted + "\n")?;

    Ok(())
}

/// 设置 React SWC
fn setup_react_swc(target_dir: &str) -> Result<()> {
    // 1. 修改 package.json
    edit_package_json(target_dir, |pkg| {
        pkg["devDependencies"]
            .as_object_mut()
            .unwrap()
            .remove("@vitejs/plugin-react");
        pkg["devDependencies"]["@vitejs/plugin-react-swc"] = Value::String("^4.1.0".to_string());
    })?;

    // 2. 修改 vite.config.ts
    let config_path = Path::new(target_dir).join("vite.config.ts");
    let content = fs::read_to_string(&config_path)?;
    let updated = content.replace("@vitejs/plugin-react", "@vitejs/plugin-react-swc");
    fs::write(&config_path, updated)?;

    Ok(())
}

/// 设置 React Compiler
fn setup_react_compiler(target_dir: &str) -> Result<()> {
    // 1. 添加 babel-plugin-react-compiler
    edit_package_json(target_dir, |pkg| {
        pkg["devDependencies"]["babel-plugin-react-compiler"] =
            Value::String("^19.1.0-rc.3".to_string());
    })?;

    // 2. 修改 vite.config.ts
    let config_path = Path::new(target_dir).join("vite.config.ts");
    let content = fs::read_to_string(&config_path)?;
    let updated = content.replace(
        "plugins: [react()],",
        "plugins: [\n    react({\n      babel: {\n        plugins: [['babel-plugin-react-compiler']],\n      },\n    }),\n  ],",
    );
    fs::write(&config_path, updated)?;

    Ok(())
}

/// 编辑 package.json 的辅助函数
fn edit_package_json<F>(target_dir: &str, editor: F) -> Result<()>
where
    F: FnOnce(&mut Value),
{
    let pkg_path = Path::new(target_dir).join("package.json");
    let content = fs::read_to_string(&pkg_path)?;
    let mut pkg: Value = serde_json::from_str(&content)?;

    editor(&mut pkg);

    let formatted = serde_json::to_string_pretty(&pkg)?;
    fs::write(&pkg_path, formatted + "\n")?;

    Ok(())
}
