use std::vec;

use colored::Color;
use once_cell::sync::Lazy;

#[derive(Debug, Clone)]
pub struct Framework {
    pub name: String,
    pub display: String,
    pub color: Color,
    pub variants: Vec<Variant>,
}

#[derive(Debug, Clone)]
pub struct Variant {
    pub name: String,
    pub display: String,
    pub color: Color,
    pub custom_command: Option<String>,
}

// 使用 Lazy 实现延迟初始化
pub static FRAMEWORKS: Lazy<Vec<Framework>> = Lazy::new(|| {
    vec![
        Framework {
            name: "react".to_string(),
            display: "React".to_string(),
            color: Color::Cyan,
            variants: vec![
                Variant {
                    name: "react-ts".to_string(),
                    display: "TypeScript".to_string(),
                    color: Color::Blue,
                    custom_command: None,
                },
                Variant {
                    name: "react".to_string(),
                    display: "JavaScript".to_string(),
                    color: Color::Yellow,
                    custom_command: None,
                },
            ],
        },
        Framework {
            name: "vue".to_string(),
            display: "Vue".to_string(),
            color: Color::Green,
            variants: vec![
                Variant {
                    name: "vue-ts".to_string(),
                    display: "TypeScript".to_string(),
                    color: Color::Blue,
                    custom_command: None,
                },
                Variant {
                    name: "vue".to_string(),
                    display: "JavaScript".to_string(),
                    color: Color::Yellow,
                    custom_command: None,
                },
            ],
        },
    ]
});

pub fn get_all_templates() -> Vec<String> {
    FRAMEWORKS
        .iter()
        .flat_map(|f| f.variants.iter())
        .filter(|v| v.custom_command.is_none())
        .map(|v| v.name.clone())
        .collect()
}
