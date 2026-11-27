# matrix (`create-vite`)

用 Rust 编写的 Vite 前端项目脚手架 CLI：交互式选择框架与变体，自动检测本地包管理器，将编译期嵌入的模板生成到目标目录，并支持 SWC / React Compiler / `rolldown-vite` 变换及外部官方脚手架委托。

## 功能特性

- **交互式与非交互式双模式**：自动检测 `stdin` / `stdout` TTY 状态，也支持通过 `--interactive=true|false` 显式控制。
- **内置模板与变换流水线**：
  - **Vanilla**：`vanilla-ts`、`vanilla`
  - **React**：`react-ts`、`react-compiler-ts`、`react-swc-ts`、`react`、`react-compiler`、`react-swc`
  - **Vue**：`vue-ts`、`vue`
  - 所有基础模板在编译期通过 `include_dir` 打包进单个二进制，支持自动重命名 `_gitignore` → `.gitignore`、动态替换 `index.html` `<title>` 及 `package.json` 包名。
- **官方脚手架委托**：
  - `react-router`（React Router v7）、`vue-official`（`create-vue`）、`vue-nuxt`（Nuxt）会根据当前包管理器安全构造参数并调用官方 CLI，不会拆断含空格路径。
- **实验性 Rolldown 支持**：通过 `--rolldown`（或交互提示）自动将 `package.json` 切换为 `npm:rolldown-vite@latest`。
- **安全的目录冲突处理**：检测目标是否为文件、是否仅含 `.git`；在覆盖清空目录时自动**保留 `.git`**，避免误删仓库历史。
- **智能包管理器探测**：按 `--package-manager` → `npm_config_user_agent` → 系统 `PATH`（`which`）顺序识别 `npm`、`pnpm`、`yarn`、`bun`、`deno`。

## 技术栈

- **语言**：Rust 2024 edition
- **CLI 与交互**：`clap`（derive + ValueEnum）、`dialoguer`、`colored`
- **模板与数据处理**：`include_dir`、`serde_json`、`regex`
- **错误与进程**：`thiserror`、`which`、`std::process::Command`

## 目录结构

```text
src/
  main.rs            # 二进制入口与退出码处理（区分取消退出 130 与常规错误）
  lib.rs             # 核心脚手架编排流程与模块导出
  cli.rs             # clap 参数定义（支持无值布尔标志与显式键值）
  error.rs           # 基于 thiserror 的结构化错误类型 AppError
  frameworks.rs      # 编译期声明式框架、变体与变换定义
  package_manager.rs # 包管理器探测、命令构造与外部脚手架安全调用
  prompts.rs         # 交互式提示、包名推导与目录冲突处理
  template.rs        # 嵌入模板落盘与 SWC / React Compiler / Rolldown 变换流水线
  utils.rs           # 路径规范化、npm 包名校验/清洗、安全清空目录（保留 .git）
templates/           # Vanilla / React / Vue 基础模板（编译期嵌入）
tests/
  scaffolding.rs     # 单元测试与端到端脚手架集成测试
```

## 使用

```bash
# 交互模式（推荐）
create-vite

# 查看所有可用模板
create-vite --list-templates

# 指定项目名与模板
create-vite my-react-app --template react-swc-ts

# 启用 rolldown-vite 并立即安装依赖、启动开发服务
create-vite my-app --template vue-ts --rolldown --immediate

# 指定包管理器并覆盖已有目录（自动保留 .git）
create-vite my-app --template vanilla-ts -p pnpm --overwrite
```

## 开发与验证

```bash
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
```
