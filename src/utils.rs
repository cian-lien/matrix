use std::{fs, path::Path};

use anyhow::{Ok, Result};
use regex::Regex;

pub fn format_target_dir(name: &str) -> String {
    name.trim().to_string()
}

/// 判断目录是否为空
pub fn is_empty_dir(path: &Path) -> Result<bool> {
    if !path.exists() {
        return Ok(true);
    }

    let entries = fs::read_dir(path)?;

    Ok(entries.count() == 0)
}

/// 清空目录
pub fn empty_dir(path: &Path) -> Result<()> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;

        let path = entry.path();

        if path.is_dir() {
            fs::remove_dir_all(&path)?;
        } else {
            fs::remove_file(&path)?;
        }
    }

    Ok(())
}

/// 包名是否合法
pub fn is_valid_package_name(name: &str) -> bool {
    // 使用正则表达式
    let re = Regex::new(r"^(?:@[a-z\d\-*~][a-z\d\-*._~]*/)?[a-z\d\-~][a-z\d\-._~]*$").unwrap();

    re.is_match(name)
}

pub fn to_valid_package_name(name: &str) -> String {
    let re_spaces = Regex::new(r"\s+").unwrap();
    let re_leading = Regex::new(r"^[._]").unwrap();
    let re_invalid = Regex::new(r"[^a-z\d\-~]+").unwrap();

    let name = name.trim().to_lowercase();
    let name = re_spaces.replace_all(&name, "-");
    let name = re_leading.replace(&name, "");
    let name = re_invalid.replace_all(&name, "-");

    name.to_string()
}
