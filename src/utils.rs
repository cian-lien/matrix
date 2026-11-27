use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use crate::error::{AppError, Result};

pub const DEFAULT_PROJECT_NAME: &str = "vite-project";

static PACKAGE_NAME_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:@[a-z\d\-*~][a-z\d\-*._~]*/)?[a-z\d\-~][a-z\d\-._~]*$")
        .expect("valid package name regex")
});
static SPACES_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").expect("valid regex"));
static LEADING_DOT_OR_UNDERSCORE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[._]+").expect("valid regex"));
static INVALID_PKG_CHARS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[^a-z\d\-~._]+").expect("valid regex"));
static MULTI_DASH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"-{2,}").expect("valid regex"));

/// 规范化目标目录字符串：去除首尾空白及多余的末尾斜杠（保留 `/` 和 `.`）
pub fn format_target_dir(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed == "/" || trimmed == "\\" {
        return trimmed.to_string();
    }
    let stripped = trimmed.trim_end_matches(['/', '\\']);
    if stripped.is_empty() && !trimmed.is_empty() {
        "/".to_string()
    } else {
        stripped.to_string()
    }
}

/// 判断目标目录是否可视为空目录（不存在、完全为空，或仅包含 `.git`）
pub fn is_empty_dir(path: &Path) -> Result<bool> {
    if !path.exists() {
        return Ok(true);
    }

    if !path.is_dir() {
        return Err(AppError::TargetIsFile(path.to_path_buf()));
    }

    let mut entries = fs::read_dir(path)?;
    let Some(first) = entries.next().transpose()? else {
        return Ok(true);
    };

    if entries.next().transpose()?.is_some() {
        return Ok(false);
    }

    Ok(first.file_name() == ".git")
}

/// 清空目录内所有文件与子目录，但保留 `.git` 目录以保护仓库历史
pub fn empty_dir(path: &Path) -> Result<()> {
    if !path.exists() {
        return Ok(());
    }

    if !path.is_dir() {
        return Err(AppError::TargetIsFile(path.to_path_buf()));
    }

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        if entry.file_name() == ".git" {
            continue;
        }

        let entry_path = entry.path();
        if entry_path.is_dir() {
            fs::remove_dir_all(&entry_path)?;
        } else {
            fs::remove_file(&entry_path)?;
        }
    }

    Ok(())
}

/// 检查字符串是否为合法的 npm 包名
pub fn is_valid_package_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 214 && PACKAGE_NAME_RE.is_match(name)
}

/// 将任意目录名转换为合法的 npm 包名
pub fn to_valid_package_name(name: &str) -> String {
    let trimmed = name.trim().to_lowercase();

    // 支持 scoped package 形式 (@scope/pkg)
    if let Some(rest) = trimmed.strip_prefix('@')
        && let Some((scope, pkg)) = rest.split_once('/')
    {
        let clean_scope = sanitize_segment(scope);
        let clean_pkg = sanitize_segment(pkg);
        if !clean_scope.is_empty() && !clean_pkg.is_empty() {
            let scoped = format!("@{clean_scope}/{clean_pkg}");
            if is_valid_package_name(&scoped) {
                return scoped;
            }
        }
    }

    let cleaned = sanitize_segment(&trimmed);
    if is_valid_package_name(&cleaned) {
        cleaned
    } else {
        DEFAULT_PROJECT_NAME.to_string()
    }
}

fn sanitize_segment(input: &str) -> String {
    let s = SPACES_RE.replace_all(input.trim(), "-");
    let s = LEADING_DOT_OR_UNDERSCORE_RE.replace(&s, "");
    let s = INVALID_PKG_CHARS_RE.replace_all(&s, "-");
    let s = MULTI_DASH_RE.replace_all(&s, "-");
    let s = s.trim_matches(['-', '.']);
    let s = LEADING_DOT_OR_UNDERSCORE_RE.replace(s, "");
    s.chars().take(214).collect()
}

/// 从目标目录路径推导默认包名（当目标为 `.` 时解析当前工作目录名）
pub fn resolve_default_dir_name(target_dir: &str) -> String {
    let path = Path::new(target_dir);
    if let Some(name) = path.file_name().and_then(|s| s.to_str())
        && !name.is_empty()
    {
        return name.to_string();
    }

    if let Ok(cwd) = std::env::current_dir()
        && let Some(name) = cwd.file_name().and_then(|s| s.to_str())
        && !name.is_empty()
    {
        return name.to_string();
    }

    DEFAULT_PROJECT_NAME.to_string()
}

/// 格式化用于终端展示的路径（包含空格时自动加引号）
pub fn format_shell_path(dir: &str) -> String {
    if dir.chars().any(char::is_whitespace) {
        format!("\"{dir}\"")
    } else {
        dir.to_string()
    }
}

/// HTML 文本内容转义，避免包名破坏 index.html 标记
pub fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
