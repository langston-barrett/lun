use std::{collections::HashMap, path::PathBuf};

use crate::config::{self, Args};

pub(crate) fn known_linters() -> Vec<config::Linter> {
    vec![
        config::Linter {
            tool: config::Tool {
                name: Some(String::from("bash -n")),
                cmd: "bash -n --".to_string(),
                files: vec!["*.sh".to_string()].into(),
                ignore: Vec::new(),
                args: Args::Many,
                cache_together: false,
                include_unchanged: false,
                configs: Vec::new(),
                cd: None,
            },
            fix: None,
        },
        config::Linter {
            tool: config::Tool {
                name: Some(String::from("cargo clippy")),
                cmd: "cargo clippy --color={{color}} --all-targets -- --deny warnings".to_string(),
                files: vec!["*.rs".to_string()].into(),
                ignore: Vec::new(),
                args: Args::None,
                cache_together: false,
                include_unchanged: false,
                configs: vec![PathBuf::from("Cargo.toml")],
                cd: None,
            },
            fix: Some("cargo clippy --color={{color}} --allow-dirty --fix".to_string()),
        },
        config::Linter {
            tool: config::Tool {
                name: Some(String::from("cargo test")),
                cmd: "cargo test --color={{color}} -- --color={{color}}".to_string(),
                files: vec!["*".to_string()].into(),
                ignore: Vec::new(),
                args: Args::None,
                cache_together: false,
                include_unchanged: false,
                configs: vec![PathBuf::from("Cargo.toml")],
                cd: None,
            },
            fix: None,
        },
        config::Linter {
            tool: config::Tool {
                name: Some("clang-tidy".to_string()),
                cmd: "clang-tidy --".to_string(),
                files: vec![
                    "*.c".to_string(),
                    "*.cc".to_string(),
                    "*.cpp".to_string(),
                    "*.cxx".to_string(),
                    "*.h".to_string(),
                    "*.hh".to_string(),
                    "*.hpp".to_string(),
                    "*.hxx".to_string(),
                ]
                .into(),
                ignore: Vec::new(),
                args: Args::One,
                cache_together: false,
                include_unchanged: false,
                configs: vec![PathBuf::from(".clang-tidy")],
                cd: None,
            },
            fix: Some("clang-tidy --fix --fix-errors --".to_string()),
        },
        config::Linter {
            tool: config::Tool {
                name: Some(String::from("hlint")),
                cmd: "hlint --".to_string(),
                files: vec!["*.hs".to_string()].into(),
                ignore: Vec::new(),
                args: Args::Many,
                cache_together: false,
                include_unchanged: false,
                configs: vec![PathBuf::from(".hlint.yml"), PathBuf::from(".hlint.yaml")],
                cd: None,
            },
            fix: None,
        },
        config::Linter {
            tool: config::Tool {
                name: Some(String::from("jq null")),
                cmd: "jq null --".to_string(),
                files: vec!["*.json".to_string()].into(),
                ignore: Vec::new(),
                args: Args::Many,
                cache_together: false,
                include_unchanged: false,
                configs: Vec::new(),
                cd: None,
            },
            fix: None,
        },
        config::Linter {
            tool: config::Tool {
                name: Some(String::from("make -n")),
                cmd: "make -n".to_string(),
                files: vec!["**/Makefile".to_string(), "*.mk".to_string()].into(),
                ignore: Vec::new(),
                args: Args::None,
                cache_together: false,
                include_unchanged: false,
                configs: Vec::new(),
                cd: None,
            },
            fix: None,
        },
        config::Linter {
            tool: config::Tool {
                name: Some(String::from("mdlynx")),
                cmd: "mdlynx --".to_string(),
                files: vec!["*.md".to_string()].into(),
                ignore: Vec::new(),
                args: Args::Many,
                cache_together: false,
                include_unchanged: false,
                configs: Vec::new(),
                cd: None,
            },
            fix: None,
        },
        config::Linter {
            tool: config::Tool {
                name: Some(String::from("mypy")),
                cmd: "mypy --strict --".to_string(),
                files: vec!["*.py".to_string()].into(),
                ignore: Vec::new(),
                args: Args::Many,
                cache_together: false,
                include_unchanged: false,
                configs: vec![
                    PathBuf::from("pyproject.toml"),
                    PathBuf::from("mypy.ini"),
                    PathBuf::from(".mypy.ini"),
                ],
                cd: None,
            },
            fix: None,
        },
        config::Linter {
            tool: config::Tool {
                name: Some(String::from("ruff check")),
                cmd: "ruff check --".to_string(),
                files: vec!["*.py".to_string()].into(),
                ignore: Vec::new(),
                args: Args::Many,
                cache_together: false,
                include_unchanged: false,
                configs: vec![
                    PathBuf::from("pyproject.toml"),
                    PathBuf::from("ruff.toml"),
                    PathBuf::from(".ruff.toml"),
                ],
                cd: None,
            },
            fix: Some("ruff check --fix --".to_string()),
        },
        config::Linter {
            tool: config::Tool {
                name: Some("shellcheck".to_string()),
                cmd: "shellcheck --color={{color}} --".to_string(),
                files: vec!["*.sh".to_string()].into(),
                ignore: Vec::new(),
                args: Args::Many,
                cache_together: false,
                include_unchanged: false,
                configs: vec![PathBuf::from(".shellcheckrc")],
                cd: None,
            },
            fix: None,
        },
        config::Linter {
            tool: config::Tool {
                name: Some("tagref".to_string()),
                cmd: "tagref check --".to_string(),
                files: vec!["*".to_string()].into(),
                ignore: Vec::new(),
                args: Args::None,
                cache_together: false,
                include_unchanged: true,
                configs: Vec::new(),
                cd: None,
            },
            fix: None,
        },
        config::Linter {
            tool: config::Tool {
                name: Some("ttlint".to_string()),
                cmd: "ttlint --".to_string(),
                files: vec!["*".to_string()].into(),
                ignore: Vec::new(),
                args: Args::Many,
                cache_together: false,
                include_unchanged: false,
                configs: Vec::new(),
                cd: None,
            },
            fix: Some("ttlint --fix --".to_string()),
        },
        config::Linter {
            tool: config::Tool {
                name: Some("ty".to_string()),
                cmd: "ty check --".to_string(),
                files: vec!["*.py".to_string()].into(),
                ignore: Vec::new(),
                args: Args::None,
                cache_together: false,
                include_unchanged: false,
                configs: vec![PathBuf::from("pyproject.toml"), PathBuf::from("ty.toml")],
                cd: None,
            },
            fix: None,
        },
        config::Linter {
            tool: config::Tool {
                name: Some("typos".to_string()),
                cmd: "typos --".to_string(),
                files: vec!["*.md".to_string()].into(),
                ignore: Vec::new(),
                args: Args::Many,
                cache_together: false,
                include_unchanged: false,
                configs: vec![
                    PathBuf::from("typos.toml"),
                    PathBuf::from("_typos.toml"),
                    PathBuf::from(".typos.toml"),
                ],
                cd: None,
            },
            fix: Some("typos --write-changes --".to_string()),
        },
        config::Linter {
            tool: config::Tool {
                name: Some("zizmor".to_string()),
                cmd: "zizmor --".to_string(),
                files: vec![".github/**/*.yml".to_string()].into(),
                ignore: Vec::new(),
                args: Args::Many,
                cache_together: false,
                include_unchanged: false,
                configs: vec![PathBuf::from("zizmor.yml"), PathBuf::from("zizmor.yaml")],
                cd: None,
            },
            fix: Some("zizmor --fix=safe --".to_string()),
        },
    ]
}

pub(crate) fn known_formatters() -> Vec<config::Formatter> {
    vec![
        config::Formatter {
            tool: config::Tool {
                name: Some(String::from("cargo fmt")),
                cmd: "cargo fmt -- --color={{color}} --".to_string(),
                files: vec!["*.rs".to_string()].into(),
                ignore: Vec::new(),
                // This is usually faster as a batch, Cargo is magic
                args: Args::None,
                cache_together: false,
                include_unchanged: false,
                configs: vec![
                    PathBuf::from("Cargo.toml"),
                    PathBuf::from("rustfmt.toml"),
                    PathBuf::from(".rustfmt.toml"),
                ],
                cd: None,
            },
            check: Some("cargo fmt -- --check --color={{color}} --".to_string()),
        },
        config::Formatter {
            tool: config::Tool {
                name: Some("clang-format".to_string()),
                cmd: "clang-format -i --".to_string(),
                files: vec![
                    "*.c".to_string(),
                    "*.cc".to_string(),
                    "*.cpp".to_string(),
                    "*.cxx".to_string(),
                    "*.h".to_string(),
                    "*.hh".to_string(),
                    "*.hpp".to_string(),
                    "*.hxx".to_string(),
                ]
                .into(),
                ignore: Vec::new(),
                args: Args::Many,
                cache_together: false,
                include_unchanged: false,
                configs: vec![
                    PathBuf::from(".clang-format"),
                    PathBuf::from("_clang-format"),
                ],
                cd: None,
            },
            check: Some("clang-format --dry-run --Werror --".to_string()),
        },
        config::Formatter {
            tool: config::Tool {
                name: Some("ruff format".to_string()),
                cmd: "ruff format --".to_string(),
                files: vec!["*.py".to_string()].into(),
                ignore: Vec::new(),
                args: Args::Many,
                cache_together: false,
                include_unchanged: false,
                configs: vec![PathBuf::from("ruff.toml"), PathBuf::from(".ruff.toml")],
                cd: None,
            },
            check: Some("ruff format --check --".to_string()),
        },
        config::Formatter {
            tool: config::Tool {
                name: Some("taplo".to_string()),
                cmd: "taplo format --".to_string(),
                files: vec!["*.toml".to_string()].into(),
                ignore: Vec::new(),
                args: Args::Many,
                cache_together: false,
                include_unchanged: false,
                configs: vec![],
                cd: None,
            },
            check: Some("taplo format --check --".to_string()),
        },
    ]
}

pub(crate) fn known_tools_by_name() -> HashMap<String, config::Tool> {
    let mut m = HashMap::new();
    for linter in known_linters() {
        if let Some(name) = &linter.tool.name {
            debug_assert!(!m.contains_key(name));
            m.insert(name.clone(), linter.tool);
        }
    }
    for formatter in known_formatters() {
        if let Some(name) = &formatter.tool.name {
            debug_assert!(!m.contains_key(name));
            m.insert(name.clone(), formatter.tool);
        }
    }
    m
}

pub(crate) fn known_linter_by_name(name: &str) -> Option<config::Linter> {
    known_linters()
        .into_iter()
        .find(|l| l.tool.name.as_deref() == Some(name))
}

pub(crate) fn known_formatter_by_name(name: &str) -> Option<config::Formatter> {
    known_formatters()
        .into_iter()
        .find(|f| f.tool.name.as_deref() == Some(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_md_lists_all_known_tools() {
        let config_md = std::fs::read_to_string("doc/config.md").unwrap();

        // Collect all known linter names
        for linter in known_linters() {
            if let Some(name) = &linter.tool.name {
                let expected = format!("- `{name}`");
                assert!(
                    config_md.lines().any(|line| line.trim() == expected),
                    "doc/config.md is missing linter: {name}"
                );
            }
        }

        // Collect all known formatter names
        for formatter in known_formatters() {
            if let Some(name) = &formatter.tool.name {
                let expected = format!("- `{name}`");
                assert!(
                    config_md.lines().any(|line| line.trim() == expected),
                    "doc/config.md is missing formatter: {name}"
                );
            }
        }
    }
}
