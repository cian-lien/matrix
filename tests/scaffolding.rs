use std::fs;

use clap::Parser;
use serde_json::Value;
use tempfile::tempdir;

use create_vite_rs::cli::Cli;
use create_vite_rs::error::AppError;
use create_vite_rs::frameworks::{
    FRAMEWORKS, VariantKind, all_template_names, embedded_template_names, find_variant_by_name,
};
use create_vite_rs::package_manager::PackageManager;
use create_vite_rs::template::{self, GenerateOptions};
use create_vite_rs::utils;

#[test]
fn cli_parses_boolean_flags_with_and_without_explicit_values() {
    let cli = Cli::try_parse_from([
        "create-vite",
        "my-app",
        "--template",
        "react-ts",
        "--immediate",
        "--rolldown",
        "--overwrite",
        "--interactive=false",
        "-p",
        "pnpm",
    ])
    .expect("valid CLI arguments");

    assert_eq!(cli.project_name.as_deref(), Some("my-app"));
    assert_eq!(cli.template.as_deref(), Some("react-ts"));
    assert_eq!(cli.immediate, Some(true));
    assert_eq!(cli.rolldown, Some(true));
    assert!(cli.overwrite);
    assert_eq!(cli.interactive, Some(false));
    assert_eq!(cli.package_manager, Some(PackageManager::Pnpm));
    assert!(!cli.list_templates);

    let cli_false = Cli::try_parse_from([
        "create-vite",
        "demo",
        "--immediate=false",
        "--rolldown=false",
    ])
    .expect("explicit false values");
    assert_eq!(cli_false.immediate, Some(false));
    assert_eq!(cli_false.rolldown, Some(false));

    let cli_list = Cli::try_parse_from(["create-vite", "--list-templates"]).expect("list flag");
    assert!(cli_list.list_templates);
}

#[test]
fn format_target_dir_trims_whitespace_and_trailing_slashes() {
    assert_eq!(utils::format_target_dir("  my-app/// "), "my-app");
    assert_eq!(utils::format_target_dir("."), ".");
    assert_eq!(utils::format_target_dir("/"), "/");
    assert_eq!(utils::format_target_dir("   "), "");
    assert_eq!(utils::format_target_dir("nested/path/"), "nested/path");
}

#[test]
fn package_name_validation_and_sanitization() {
    assert!(utils::is_valid_package_name("my-vite-app"));
    assert!(utils::is_valid_package_name("@scope/my-pkg"));
    assert!(!utils::is_valid_package_name("My App"));
    assert!(!utils::is_valid_package_name(".hidden"));
    assert!(!utils::is_valid_package_name(""));
    assert!(!utils::is_valid_package_name(&"a".repeat(215)));

    assert_eq!(utils::to_valid_package_name("  My Cool App "), "my-cool-app");
    assert_eq!(utils::to_valid_package_name("._demo"), "demo");
    assert_eq!(utils::to_valid_package_name("@MyOrg/My App"), "@myorg/my-app");
    assert_eq!(utils::to_valid_package_name("我的项目"), "vite-project");
    assert_eq!(utils::to_valid_package_name("___"), "vite-project");
}

#[test]
fn empty_dir_and_is_empty_dir_preserve_git_directory() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();

    assert!(utils::is_empty_dir(root).unwrap());

    // 仅包含 .git 仍视为空目录
    let git_dir = root.join(".git");
    fs::create_dir(&git_dir).unwrap();
    fs::write(git_dir.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    assert!(utils::is_empty_dir(root).unwrap());

    // 放入普通文件后不再为空
    fs::write(root.join("README.md"), "hello").unwrap();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("src/index.js"), "console.log(1)").unwrap();
    assert!(!utils::is_empty_dir(root).unwrap());

    // 清空目录但必须保留 .git 及其内容
    utils::empty_dir(root).unwrap();
    assert!(utils::is_empty_dir(root).unwrap());
    assert!(git_dir.join("HEAD").exists());
    assert!(!root.join("README.md").exists());
    assert!(!root.join("src").exists());

    // 对普通文件调用应报错 TargetIsFile
    let file_path = root.join("plain-file");
    fs::write(&file_path, "content").unwrap();
    let err = utils::is_empty_dir(&file_path).unwrap_err();
    assert!(matches!(err, AppError::TargetIsFile(_)));
}

#[test]
fn package_manager_detection_and_custom_commands() {
    assert_eq!(
        PackageManager::from_user_agent("pnpm/9.12.0 npm/? node/v22.0.0 darwin arm64"),
        Some(PackageManager::Pnpm)
    );
    assert_eq!(
        PackageManager::from_user_agent("yarn/4.5.0 npm/? node/v22.0.0"),
        Some(PackageManager::Yarn)
    );
    assert_eq!(
        PackageManager::from_user_agent("bun/1.1.30"),
        Some(PackageManager::Bun)
    );
    assert_eq!(
        PackageManager::from_user_agent("deno/2.0.0"),
        Some(PackageManager::Deno)
    );
    assert_eq!(
        PackageManager::from_user_agent("npm/10.9.0 node/v22.0.0"),
        Some(PackageManager::Npm)
    );
    assert_eq!(PackageManager::from_user_agent("unknown/1.0"), None);

    // 含空格目录名必须保持为单个参数
    let (prog, args) = PackageManager::Npm
        .build_custom_command("create react-router@latest TARGET_DIR", "my cool app")
        .unwrap();
    assert_eq!(prog, "npm");
    assert_eq!(args, vec!["create", "react-router@latest", "my cool app"]);

    // yarn create 自动去掉 @latest
    let (prog, args) = PackageManager::Yarn
        .build_custom_command("create vue@latest TARGET_DIR", "my-vue")
        .unwrap();
    assert_eq!(prog, "yarn");
    assert_eq!(args, vec!["create", "vue", "my-vue"]);

    // exec 命令按包管理器正确映射
    let (prog, args) = PackageManager::Pnpm
        .build_custom_command("exec nuxi@latest init TARGET_DIR", "my nuxt app")
        .unwrap();
    assert_eq!(prog, "pnpm");
    assert_eq!(args, vec!["dlx", "nuxi@latest", "init", "my nuxt app"]);

    let (prog, args) = PackageManager::Deno
        .build_custom_command("exec nuxi@latest init TARGET_DIR", "my-nuxt")
        .unwrap();
    assert_eq!(prog, "deno");
    assert_eq!(args, vec!["run", "-A", "npm:nuxi@latest", "init", "my-nuxt"]);
}

#[test]
fn all_embedded_variants_have_backing_templates_and_are_documented() {
    let help_text = include_str!("../HELP.txt");

    for framework in FRAMEWORKS {
        for variant in framework.variants {
            assert!(
                help_text.contains(variant.name),
                "HELP.txt is missing template '{}'",
                variant.name
            );

            if let VariantKind::Embedded { base_template, .. } = variant.kind {
                assert!(
                    template::embedded_template_exists(base_template),
                    "Missing embedded template directory for '{}'",
                    base_template
                );
            }
        }
    }

    assert!(find_variant_by_name("REACT-SWC-TS").is_some());
    assert!(all_template_names().contains(&"react-router"));
    assert!(embedded_template_names().contains(&"vanilla-ts"));
}

#[test]
fn generate_every_embedded_template_correctly() {
    let workspace = tempdir().expect("tempdir");

    for name in embedded_template_names() {
        let (_, variant) = find_variant_by_name(name).expect("variant exists");
        let target_dir = workspace.path().join(name);
        let pkg_name = format!("demo-{name}");

        template::generate_project(&GenerateOptions {
            target_dir: &target_dir,
            package_name: &pkg_name,
            variant,
            use_rolldown: false,
        })
        .unwrap_or_else(|e| panic!("failed to scaffold {name}: {e}"));

        // .gitignore 正确重命名
        assert!(target_dir.join(".gitignore").exists(), "{name}: missing .gitignore");
        assert!(!target_dir.join("_gitignore").exists(), "{name}: _gitignore should not exist");

        // package.json 合法且 name 正确更新
        let pkg_str = fs::read_to_string(target_dir.join("package.json")).unwrap();
        let pkg: Value = serde_json::from_str(&pkg_str).unwrap();
        assert_eq!(pkg["name"], pkg_name);

        // index.html title 被正确替换
        let html = fs::read_to_string(target_dir.join("index.html")).unwrap();
        assert!(
            html.contains(&format!("<title>{pkg_name}</title>")),
            "{name}: title not replaced in index.html:\n{html}"
        );

        // 验证 SWC 变换（同时覆盖 JS 和 TS）
        if name.contains("swc") {
            assert!(pkg["devDependencies"].get("@vitejs/plugin-react").is_none());
            assert!(pkg["devDependencies"].get("@vitejs/plugin-react-swc").is_some());
            let config_file = if name.ends_with("-ts") {
                target_dir.join("vite.config.ts")
            } else {
                target_dir.join("vite.config.js")
            };
            let config = fs::read_to_string(config_file).unwrap();
            assert!(config.contains("@vitejs/plugin-react-swc"));
        }

        // 验证 React Compiler 变换（同时覆盖 JS 和 TS）
        if name.contains("compiler") {
            assert!(pkg["devDependencies"].get("babel-plugin-react-compiler").is_some());
            let config_file = if name.ends_with("-ts") {
                target_dir.join("vite.config.ts")
            } else {
                target_dir.join("vite.config.js")
            };
            let config = fs::read_to_string(config_file).unwrap();
            assert!(config.contains("babel-plugin-react-compiler"));
        }
    }
}

#[test]
fn rolldown_option_updates_package_json() {
    let dir = tempdir().expect("tempdir");
    let (_, variant) = find_variant_by_name("vue-ts").unwrap();

    template::generate_project(&GenerateOptions {
        target_dir: dir.path(),
        package_name: "rolldown-demo",
        variant,
        use_rolldown: true,
    })
    .unwrap();

    let pkg_str = fs::read_to_string(dir.path().join("package.json")).unwrap();
    let pkg: Value = serde_json::from_str(&pkg_str).unwrap();
    assert_eq!(pkg["devDependencies"]["vite"], "npm:rolldown-vite@latest");
    assert_eq!(pkg["overrides"]["vite"], "npm:rolldown-vite@latest");
}

#[test]
fn end_to_end_non_interactive_run_and_conflict_handling() {
    let workspace = tempdir().expect("tempdir");
    let project_path = workspace.path().join("my-app");
    let project_str = project_path.to_str().unwrap().to_string();

    // 1. 首次创建
    let cli = Cli::try_parse_from([
        "create-vite",
        &project_str,
        "--template",
        "react-ts",
        "--rolldown",
    ])
    .unwrap();
    create_vite_rs::run(cli, false).unwrap();
    assert!(project_path.join("src/App.tsx").exists());

    // 在项目中放置 .git 目录和一个旧文件
    fs::create_dir(project_path.join(".git")).unwrap();
    fs::write(project_path.join(".git/config"), "[core]\n").unwrap();
    fs::write(project_path.join("stale.txt"), "old").unwrap();

    // 2. 非交互模式下未传 --overwrite 必须报错
    let cli_conflict =
        Cli::try_parse_from(["create-vite", &project_str, "--template", "vue"]).unwrap();
    let err = create_vite_rs::run(cli_conflict, false).unwrap_err();
    assert!(matches!(err, AppError::TargetDirNotEmpty(_)));

    // 3. 传入 --overwrite 覆盖生成，且保留 .git
    let cli_overwrite = Cli::try_parse_from([
        "create-vite",
        &project_str,
        "--template",
        "vue-ts",
        "--overwrite",
    ])
    .unwrap();
    create_vite_rs::run(cli_overwrite, false).unwrap();
    assert!(project_path.join("src/App.vue").exists());
    assert!(!project_path.join("stale.txt").exists());
    assert!(project_path.join(".git/config").exists());

    // 4. 传入未知模板返回 TemplateNotFound
    let cli_bad = Cli::try_parse_from([
        "create-vite",
        &project_str,
        "--template",
        "nonexistent",
        "--overwrite",
    ])
    .unwrap();
    let err = create_vite_rs::run(cli_bad, false).unwrap_err();
    assert!(matches!(err, AppError::TemplateNotFound { .. }));
}
