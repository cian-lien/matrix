# matrix（create-vite）

用 Rust 编写的 Vite 前端项目脚手架 CLI：交互式选择框架与模板，检测本地包管理器，生成项目并可选择立即安装依赖、启动开发服务。

## 功能

- 交互式项目命名、框架与变体选择（TTY 环境自动进入交互模式，非 TTY 可通过参数指定）
- 内置 React、Vue 及对应 TypeScript 模板，模板在编译期嵌入二进制
- 自动探测本地包管理器：npm、pnpm、yarn、bun、deno
- 目录冲突时支持覆盖写入；可选择脚手架完成后立即安装依赖并启动 dev server
- 部分框架变体委托官方脚手架命令生成

## 技术栈

- **语言**：Rust 2024 edition
- **CLI**：clap（参数解析）、dialoguer（交互式选择）、console / colored（终端输出）
- **文件与模板**：fs_extra、walkdir、include_dir、once_cell
- **数据与错误处理**：serde / serde_json、anyhow、thiserror
- **进程调用**：which（查找可执行文件）、duct（执行外部命令）、regex

## 目录结构

```
src/
  main.rs            # 入口：解析 CLI、编排脚手架流程
  cli.rs             # clap 参数定义
  frameworks.rs      # 框架与变体定义
  package_manager.rs # 包管理器探测与安装 / dev 命令
  prompts.rs         # 交互式提示与目录冲突处理
  template.rs        # 模板生成与文件落盘
  utils.rs           # 通用工具函数
templates/           # React / Vue 模板目录（编译期打包进二进制）
```

## 使用

```bash
# 交互模式（推荐）
create-vite

# 指定项目名
create-vite my-vue-app

# 指定模板
create-vite my-react-app --template react-ts

# 脚手架完成后立即安装依赖并启动
create-vite my-app --template vue-ts --immediate

# 覆盖已存在的目录
create-vite my-app --overwrite
```

包管理器由本地环境自动探测；安装与 dev 命令通过探测到的管理器执行。

## 开发

```bash
cargo build
cargo run
cargo test
```

## 说明

- 仓库 Cargo 包名为 `create-vite-rs`，二进制名 `create-vite`；目录名 `matrix` 为工程代号。
- 这是对 Vite 官方脚手架流程的 Rust 复刻练习，用于熟悉 CLI 工程结构、模板嵌入与外部进程调用。
