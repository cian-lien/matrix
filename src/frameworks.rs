use colored::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateTransform {
    ReactSwc,
    ReactCompiler,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VariantKind {
    Embedded {
        base_template: &'static str,
        transforms: &'static [TemplateTransform],
    },
    CustomCommand(&'static str),
}

#[derive(Debug, Clone, Copy)]
pub struct Variant {
    pub name: &'static str,
    pub display: &'static str,
    pub color: Color,
    pub kind: VariantKind,
}

impl Variant {
    pub fn custom_command(&self) -> Option<&'static str> {
        match self.kind {
            VariantKind::CustomCommand(cmd) => Some(cmd),
            VariantKind::Embedded { .. } => None,
        }
    }

    pub fn is_embedded(&self) -> bool {
        matches!(self.kind, VariantKind::Embedded { .. })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Framework {
    pub name: &'static str,
    pub display: &'static str,
    pub color: Color,
    pub variants: &'static [Variant],
}

pub const FRAMEWORKS: &[Framework] = &[
    Framework {
        name: "vanilla",
        display: "Vanilla",
        color: Color::Yellow,
        variants: &[
            Variant {
                name: "vanilla-ts",
                display: "TypeScript",
                color: Color::Blue,
                kind: VariantKind::Embedded {
                    base_template: "vanilla-ts",
                    transforms: &[],
                },
            },
            Variant {
                name: "vanilla",
                display: "JavaScript",
                color: Color::Yellow,
                kind: VariantKind::Embedded {
                    base_template: "vanilla",
                    transforms: &[],
                },
            },
        ],
    },
    Framework {
        name: "react",
        display: "React",
        color: Color::Cyan,
        variants: &[
            Variant {
                name: "react-ts",
                display: "TypeScript",
                color: Color::Blue,
                kind: VariantKind::Embedded {
                    base_template: "react-ts",
                    transforms: &[],
                },
            },
            Variant {
                name: "react-compiler-ts",
                display: "TypeScript + React Compiler",
                color: Color::Cyan,
                kind: VariantKind::Embedded {
                    base_template: "react-ts",
                    transforms: &[TemplateTransform::ReactCompiler],
                },
            },
            Variant {
                name: "react-swc-ts",
                display: "TypeScript + SWC",
                color: Color::Blue,
                kind: VariantKind::Embedded {
                    base_template: "react-ts",
                    transforms: &[TemplateTransform::ReactSwc],
                },
            },
            Variant {
                name: "react",
                display: "JavaScript",
                color: Color::Yellow,
                kind: VariantKind::Embedded {
                    base_template: "react",
                    transforms: &[],
                },
            },
            Variant {
                name: "react-compiler",
                display: "JavaScript + React Compiler",
                color: Color::Yellow,
                kind: VariantKind::Embedded {
                    base_template: "react",
                    transforms: &[TemplateTransform::ReactCompiler],
                },
            },
            Variant {
                name: "react-swc",
                display: "JavaScript + SWC",
                color: Color::Yellow,
                kind: VariantKind::Embedded {
                    base_template: "react",
                    transforms: &[TemplateTransform::ReactSwc],
                },
            },
            Variant {
                name: "react-router",
                display: "React Router v7 ↗",
                color: Color::Red,
                kind: VariantKind::CustomCommand("create react-router@latest TARGET_DIR"),
            },
        ],
    },
    Framework {
        name: "vue",
        display: "Vue",
        color: Color::Green,
        variants: &[
            Variant {
                name: "vue-ts",
                display: "TypeScript",
                color: Color::Blue,
                kind: VariantKind::Embedded {
                    base_template: "vue-ts",
                    transforms: &[],
                },
            },
            Variant {
                name: "vue",
                display: "JavaScript",
                color: Color::Yellow,
                kind: VariantKind::Embedded {
                    base_template: "vue",
                    transforms: &[],
                },
            },
            Variant {
                name: "vue-official",
                display: "Official Vue Starter ↗",
                color: Color::Green,
                kind: VariantKind::CustomCommand("create vue@latest TARGET_DIR"),
            },
            Variant {
                name: "vue-nuxt",
                display: "Nuxt ↗",
                color: Color::BrightGreen,
                kind: VariantKind::CustomCommand("exec nuxi@latest init TARGET_DIR"),
            },
        ],
    },
];

/// 按名称查找模板变体及其所属框架
pub fn find_variant_by_name(template_name: &str) -> Option<(&'static Framework, &'static Variant)> {
    let needle = template_name.trim().to_lowercase();
    for framework in FRAMEWORKS {
        for variant in framework.variants {
            if variant.name == needle {
                return Some((framework, variant));
            }
        }
    }
    None
}

/// 返回所有可用的模板名称（含内置与外部脚手架）
pub fn all_template_names() -> Vec<&'static str> {
    FRAMEWORKS
        .iter()
        .flat_map(|f| f.variants.iter())
        .map(|v| v.name)
        .collect()
}

/// 返回所有内置嵌入模板名称
pub fn embedded_template_names() -> Vec<&'static str> {
    FRAMEWORKS
        .iter()
        .flat_map(|f| f.variants.iter())
        .filter(|v| v.is_embedded())
        .map(|v| v.name)
        .collect()
}

/// 格式化所有模板列表，便于 `--list-templates` 输出
pub fn format_template_list() -> String {
    let mut lines = Vec::new();
    lines.push("Available templates:".to_string());
    for framework in FRAMEWORKS {
        lines.push(format!("\n  {}", framework.display));
        for variant in framework.variants {
            let tag = match variant.kind {
                VariantKind::Embedded { .. } => "built-in",
                VariantKind::CustomCommand(_) => "official CLI",
            };
            lines.push(format!(
                "    - {:<20} {} ({})",
                variant.name, variant.display, tag
            ));
        }
    }
    lines.join("\n")
}
