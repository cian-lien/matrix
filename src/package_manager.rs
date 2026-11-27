use std::env;
use std::fmt;
use std::path::Path;
use std::process::Command;

use clap::ValueEnum;
use colored::Colorize;

use crate::error::{AppError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum PackageManager {
    Npm,
    Pnpm,
    Yarn,
    Bun,
    Deno,
}

impl fmt::Display for PackageManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl PackageManager {
    /// 自动探测包管理器：
    /// 1. 优先使用 CLI 显式指定的包管理器
    /// 2. 其次解析 `npm_config_user_agent` 环境变量
    /// 3. 最后按系统 PATH 可用性回退（默认优先 `npm`）
    pub fn detect(preferred: Option<Self>) -> Self {
        if let Some(pm) = preferred {
            return pm;
        }

        if let Ok(user_agent) = env::var("npm_config_user_agent")
            && let Some(pm) = Self::from_user_agent(&user_agent)
        {
            return pm;
        }

        Self::detect_from_path()
    }

    /// 从 `npm_config_user_agent` 字符串中解析包管理器
    pub fn from_user_agent(user_agent: &str) -> Option<Self> {
        let token = user_agent.split_whitespace().next()?;
        let name = token.split('/').next()?;
        match name {
            "pnpm" => Some(Self::Pnpm),
            "yarn" => Some(Self::Yarn),
            "bun" => Some(Self::Bun),
            "deno" => Some(Self::Deno),
            "npm" => Some(Self::Npm),
            _ => None,
        }
    }

    fn detect_from_path() -> Self {
        const FALLBACK_ORDER: &[PackageManager] = &[
            PackageManager::Npm,
            PackageManager::Pnpm,
            PackageManager::Yarn,
            PackageManager::Bun,
            PackageManager::Deno,
        ];

        for &pm in FALLBACK_ORDER {
            if which::which(pm.name()).is_ok() {
                return pm;
            }
        }

        Self::Npm
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Npm => "npm",
            Self::Pnpm => "pnpm",
            Self::Yarn => "yarn",
            Self::Bun => "bun",
            Self::Deno => "deno",
        }
    }

    pub fn install_command(&self) -> String {
        match self {
            Self::Yarn => "yarn".to_string(),
            Self::Deno => "deno install".to_string(),
            _ => format!("{} install", self.name()),
        }
    }

    pub fn dev_command(&self) -> String {
        match self {
            Self::Deno => "deno task dev".to_string(),
            Self::Npm => "npm run dev".to_string(),
            _ => format!("{} dev", self.name()),
        }
    }

    /// 检查当前包管理器可执行文件是否在 PATH 中可用
    pub fn ensure_available(&self) -> Result<()> {
        which::which(self.name()).map_err(|_| AppError::PackageManagerNotFound {
            name: self.name().to_string(),
        })?;
        Ok(())
    }

    /// 安装依赖
    pub fn install(&self, target_dir: &Path) -> Result<()> {
        self.ensure_available()?;

        println!(
            "{}",
            format!("Installing dependencies with {}...", self.name()).bright_blue()
        );

        let mut cmd = Command::new(self.name());
        match self {
            Self::Yarn => {}
            _ => {
                cmd.arg("install");
            }
        }

        let status = cmd.current_dir(target_dir).status()?;
        if !status.success() {
            return Err(AppError::CommandFailed {
                command: self.install_command(),
                code: status.code(),
            });
        }

        Ok(())
    }

    /// 启动开发服务器
    pub fn run_dev(&self, target_dir: &Path) -> Result<()> {
        self.ensure_available()?;

        println!("{}", "Starting dev server...".bright_green());

        let mut cmd = Command::new(self.name());
        match self {
            Self::Deno => {
                cmd.args(["task", "dev"]);
            }
            Self::Npm => {
                cmd.args(["run", "dev"]);
            }
            _ => {
                cmd.arg("dev");
            }
        }

        let status = cmd.current_dir(target_dir).status()?;
        if !status.success() {
            return Err(AppError::CommandFailed {
                command: self.dev_command(),
                code: status.code(),
            });
        }

        Ok(())
    }

    /// 将声明式自定义脚手架命令安全解析为 `(program, args)`，保证 `target_dir` 中的空格不被拆分
    ///
    /// 支持两种声明格式：
    /// - `create <pkg> [args...]`
    /// - `exec <pkg> [args...]`
    pub fn build_custom_command(
        &self,
        template_cmd: &str,
        target_dir: &str,
    ) -> Result<(String, Vec<String>)> {
        let tokens: Vec<&str> = template_cmd.split_whitespace().collect();
        if tokens.len() < 2 {
            return Err(AppError::InvalidCustomCommand(template_cmd.to_string()));
        }

        let action = tokens[0];
        let pkg = tokens[1];
        let rest: Vec<String> = tokens[2..]
            .iter()
            .map(|token| {
                if *token == "TARGET_DIR" {
                    target_dir.to_string()
                } else {
                    token.replace("TARGET_DIR", target_dir)
                }
            })
            .collect();

        match action {
            "create" => {
                let (program, mut args) = match self {
                    Self::Npm => ("npm".to_string(), vec!["create".to_string(), pkg.to_string()]),
                    Self::Pnpm => (
                        "pnpm".to_string(),
                        vec!["create".to_string(), pkg.to_string()],
                    ),
                    Self::Yarn => {
                        // yarn create 不支持 @latest 后缀
                        let yarn_pkg = pkg.strip_suffix("@latest").unwrap_or(pkg);
                        (
                            "yarn".to_string(),
                            vec!["create".to_string(), yarn_pkg.to_string()],
                        )
                    }
                    Self::Bun => (
                        "bun".to_string(),
                        vec!["create".to_string(), pkg.to_string()],
                    ),
                    Self::Deno => (
                        "deno".to_string(),
                        vec!["init".to_string(), "--npm".to_string(), pkg.to_string()],
                    ),
                };
                args.extend(rest);
                Ok((program, args))
            }
            "exec" => {
                let (program, mut args) = match self {
                    Self::Npm => ("npx".to_string(), vec![pkg.to_string()]),
                    Self::Pnpm => ("pnpm".to_string(), vec!["dlx".to_string(), pkg.to_string()]),
                    Self::Yarn => ("yarn".to_string(), vec!["dlx".to_string(), pkg.to_string()]),
                    Self::Bun => ("bunx".to_string(), vec![pkg.to_string()]),
                    Self::Deno => (
                        "deno".to_string(),
                        vec!["run".to_string(), "-A".to_string(), format!("npm:{pkg}")],
                    ),
                };
                args.extend(rest);
                Ok((program, args))
            }
            _ => Err(AppError::InvalidCustomCommand(template_cmd.to_string())),
        }
    }

    /// 执行官方脚手架子命令
    pub fn execute_custom_command(&self, template_cmd: &str, target_dir: &str) -> Result<()> {
        let (program, args) = self.build_custom_command(template_cmd, target_dir)?;

        which::which(&program).map_err(|_| AppError::PackageManagerNotFound {
            name: program.clone(),
        })?;

        let display_cmd = std::iter::once(program.as_str())
            .chain(args.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join(" ");

        println!("{}", format!("Running: {display_cmd}").bright_blue());

        let status = Command::new(&program).args(&args).status()?;
        if !status.success() {
            return Err(AppError::CommandFailed {
                command: display_cmd,
                code: status.code(),
            });
        }

        Ok(())
    }
}
