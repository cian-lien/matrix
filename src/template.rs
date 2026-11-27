use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use include_dir::{Dir, include_dir};
use regex::Regex;
use serde_json::{Map, Value};

use crate::error::{AppError, Result};
use crate::frameworks::{TemplateTransform, Variant, VariantKind};
use crate::utils;

static TEMPLATES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates");
static HTML_TITLE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<title>.*?</title>").expect("valid html title regex"));

#[derive(Debug, Clone)]
pub struct GenerateOptions<'a> {
    pub target_dir: &'a Path,
    pub package_name: &'a str,
    pub variant: &'static Variant,
    pub use_rolldown: bool,
}

/// 生成项目文件并应用所选模板变体的后置变换
pub fn generate_project(opts: &GenerateOptions<'_>) -> Result<()> {
    let VariantKind::Embedded {
        base_template,
        transforms,
    } = opts.variant.kind
    else {
        return Err(AppError::NotEmbeddedTemplate(opts.variant.name.to_string()));
    };

    let template_dir_name = format!("template-{base_template}");
    let template_dir = TEMPLATES
        .get_dir(&template_dir_name)
        .ok_or_else(|| AppError::MissingEmbeddedTemplate(template_dir_name.clone()))?;

    println!(
        "Scaffolding project in {}...",
        opts.target_dir.display()
    );

    fs::create_dir_all(opts.target_dir)?;

    // 1. 提取嵌入模板文件
    copy_dir_recursive(template_dir, opts.target_dir, Path::new(""), opts.package_name)?;

    // 2. 更新 package.json 包名
    edit_package_json(opts.target_dir, |pkg| {
        pkg["name"] = Value::String(opts.package_name.to_string());
    })?;

    // 3. 应用变体专属变换（如 SWC / React Compiler）
    for transform in transforms {
        match transform {
            TemplateTransform::ReactSwc => setup_react_swc(opts.target_dir)?,
            TemplateTransform::ReactCompiler => setup_react_compiler(opts.target_dir)?,
        }
    }

    // 4. 按需启用实验性 rolldown-vite
    if opts.use_rolldown {
        setup_rolldown(opts.target_dir)?;
    }

    Ok(())
}

/// 检查所有声明为 Embedded 的变体在编译期模板目录中都真实存在（便于测试验证）
pub fn embedded_template_exists(base_template: &str) -> bool {
    TEMPLATES
        .get_dir(format!("template-{base_template}"))
        .is_some()
}

fn copy_dir_recursive(
    source_dir: &Dir<'_>,
    target_base: &Path,
    relative_path: &Path,
    package_name: &str,
) -> Result<()> {
    for entry in source_dir.entries() {
        match entry {
            include_dir::DirEntry::Dir(dir) => {
                let Some(dir_name) = dir.path().file_name() else {
                    continue;
                };
                let new_relative = relative_path.join(dir_name);
                let dest = target_base.join(&new_relative);
                fs::create_dir_all(&dest)?;
                copy_dir_recursive(dir, target_base, &new_relative, package_name)?;
            }
            include_dir::DirEntry::File(file) => {
                let Some(file_name) = file.path().file_name().and_then(|s| s.to_str()) else {
                    continue;
                };

                let dest_name = rename_special_file(file_name);
                let dest = target_base.join(relative_path).join(dest_name);

                if file_name == "index.html"
                    && let Some(content) = file.contents_utf8()
                {
                    let escaped = utils::escape_html(package_name);
                    let replacement = format!("<title>{escaped}</title>");
                    let updated = HTML_TITLE_RE.replace(content, replacement.as_str());
                    fs::write(&dest, updated.as_ref())?;
                    continue;
                }

                fs::write(&dest, file.contents())?;
            }
        }
    }
    Ok(())
}

fn rename_special_file(file_name: &str) -> &str {
    match file_name {
        "_gitignore" => ".gitignore",
        "_npmrc" => ".npmrc",
        "_editorconfig" => ".editorconfig",
        other => other,
    }
}

/// 定位项目中的 Vite 配置文件（兼容 TypeScript 与 JavaScript 变体）
fn find_vite_config(target_dir: &Path) -> Result<PathBuf> {
    for candidate in [
        "vite.config.ts",
        "vite.config.js",
        "vite.config.mts",
        "vite.config.mjs",
    ] {
        let path = target_dir.join(candidate);
        if path.exists() {
            return Ok(path);
        }
    }
    Err(AppError::MissingTemplateFile(
        target_dir.join("vite.config.ts"),
    ))
}

/// 切换 React 模板到 `@vitejs/plugin-react-swc`
fn setup_react_swc(target_dir: &Path) -> Result<()> {
    edit_package_json(target_dir, |pkg| {
        let dev_deps = ensure_object_field(pkg, "devDependencies");
        dev_deps.remove("@vitejs/plugin-react");
        dev_deps.insert(
            "@vitejs/plugin-react-swc".to_string(),
            Value::String("^4.1.0".to_string()),
        );
    })?;

    let config_path = find_vite_config(target_dir)?;
    let content = fs::read_to_string(&config_path)?;
    let updated = content.replace("@vitejs/plugin-react", "@vitejs/plugin-react-swc");
    fs::write(&config_path, updated)?;

    Ok(())
}

/// 为 React 模板配置 React Compiler（Babel 插件）
fn setup_react_compiler(target_dir: &Path) -> Result<()> {
    edit_package_json(target_dir, |pkg| {
        let dev_deps = ensure_object_field(pkg, "devDependencies");
        dev_deps.insert(
            "babel-plugin-react-compiler".to_string(),
            Value::String("^19.1.0-rc.3".to_string()),
        );
    })?;

    let config_path = find_vite_config(target_dir)?;
    let content = fs::read_to_string(&config_path)?;
    let updated = content.replace(
        "plugins: [react()],",
        "plugins: [\n    react({\n      babel: {\n        plugins: [['babel-plugin-react-compiler']],\n      },\n    }),\n  ],",
    );
    fs::write(&config_path, updated)?;

    Ok(())
}

/// 切换 Vite 依赖到实验性的 `rolldown-vite`
fn setup_rolldown(target_dir: &Path) -> Result<()> {
    const ROLLDOWN_SPEC: &str = "npm:rolldown-vite@latest";

    edit_package_json(target_dir, |pkg| {
        let dev_deps = ensure_object_field(pkg, "devDependencies");
        dev_deps.insert("vite".to_string(), Value::String(ROLLDOWN_SPEC.to_string()));

        let overrides = ensure_object_field(pkg, "overrides");
        overrides.insert("vite".to_string(), Value::String(ROLLDOWN_SPEC.to_string()));
    })
}

fn ensure_object_field<'a>(root: &'a mut Value, key: &str) -> &'a mut Map<String, Value> {
    if !root.is_object() {
        *root = Value::Object(Map::new());
    }
    let root_obj = root.as_object_mut().expect("root is object");
    if !root_obj.get(key).is_some_and(Value::is_object) {
        root_obj.insert(key.to_string(), Value::Object(Map::new()));
    }
    root_obj
        .get_mut(key)
        .and_then(Value::as_object_mut)
        .expect("field is object")
}

fn edit_package_json<F>(target_dir: &Path, editor: F) -> Result<()>
where
    F: FnOnce(&mut Value),
{
    let pkg_path = target_dir.join("package.json");
    if !pkg_path.exists() {
        return Err(AppError::MissingTemplateFile(pkg_path));
    }
    let content = fs::read_to_string(&pkg_path)?;
    let mut pkg: Value = serde_json::from_str(&content)?;

    editor(&mut pkg);

    let formatted = serde_json::to_string_pretty(&pkg)?;
    fs::write(&pkg_path, format!("{formatted}\n"))?;

    Ok(())
}
