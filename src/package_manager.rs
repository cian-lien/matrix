use std::{env, process::Command};

use anyhow::Result;
use colored::Colorize;

#[derive(Debug, Clone, Copy)]
pub enum PackageManager {
    Npm,
    Pnpm,
    Yarn,
    Bun,
    Deno,
}

impl PackageManager {
    /// 自动检测包管理器
    pub fn detect() -> Self {
        if let Ok(user_agent) = env::var("npm_config_user_agent") {
            println!("user_agent:{:?}", user_agent);
            if user_agent.starts_with("pnpm") {
                return Self::Pnpm;
            } else if user_agent.starts_with("yarn") {
                return Self::Yarn;
            } else if user_agent.starts_with("bun") {
                return Self::Bun;
            } else if user_agent.starts_with("deno") {
                return Self::Deno;
            }
        }

        Self::Npm
    }

    pub fn name(&self) -> &str {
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

    pub fn install(&self, target_dir: &str) -> Result<()> {
        println!(
            "{}",
            format!("Installing dependencies with {}...", self.name()).bright_blue()
        );

        // 创建子进程命令
        let mut cmd = Command::new(self.name());

        // 构建命令
        match self {
            // yarn 不需要 install 参数
            Self::Yarn => {}
            _ => {
                cmd.arg("install");
            }
        }

        // 检查命令执行状态
        let status = cmd.current_dir(target_dir).status()?;

        if !status.success() {
            anyhow::bail!("Failed to install dependencies")
        }

        Ok(())
    }

    /// 运行开发服务器
    pub fn run_dev(&self, target_dir: &str) -> Result<()> {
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
            anyhow::bail!("Failed to start dev server");
        }

        Ok(())
    }
}
