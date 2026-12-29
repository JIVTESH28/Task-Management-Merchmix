//! Fails when a layer uses something `docs/ARCHITECTURE.md` forbids.

use std::{fs, path::Path};

/// Modules and crates each layer must not use.
const FORBIDDEN_MODULES: &[(&str, &[&str])] = &[
    (
        "handlers",
        &["repositories", "helpers", "infra", "sqlx", "redis"],
    ),
    (
        "workflows",
        &[
            "handlers",
            "extractors",
            "router",
            "openapi",
            "axum",
            "tower_http",
            "redis",
        ],
    ),
    (
        "repositories",
        &[
            "handlers",
            "extractors",
            "workflows",
            "helpers",
            "infra",
            "state",
            "axum",
            "redis",
        ],
    ),
    (
        "infra",
        &[
            "handlers",
            "extractors",
            "workflows",
            "repositories",
            "axum",
            "sqlx",
        ],
    ),
    (
        "helpers",
        &[
            "handlers",
            "extractors",
            "workflows",
            "repositories",
            "infra",
            "state",
            "axum",
            "sqlx",
            "redis",
        ],
    ),
    (
        "extractors",
        &["handlers", "repositories", "infra", "sqlx", "redis"],
    ),
    (
        "models",
        &[
            "handlers",
            "extractors",
            "workflows",
            "repositories",
            "helpers",
            "infra",
            "state",
            "axum",
            "redis",
        ],
    ),
];

/// Shared handles that handlers reach only through workflows.
const FORBIDDEN_IN_HANDLERS: &[&str] =
    &[".db", ".redis", ".mailbox", ".task_cache", ".login_limiter"];

/// Ways to run SQL, which only repositories may use.
const SQL_CALLS: &[&str] = &["sqlx::query", "sqlx::raw_sql", "query_as(", "query_scalar("];

/// Returns what a source file in the layer uses against the rules.
fn violations(layer: &str, source: &str) -> Vec<String> {
    let code: String = source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    let forbidden = FORBIDDEN_MODULES
        .iter()
        .find(|(name, _)| *name == layer)
        .map_or(&[][..], |(_, modules)| modules);
    let mut found: Vec<String> = forbidden
        .iter()
        .filter(|module| uses_module(&code, module))
        .map(|module| format!("uses {module}"))
        .collect();
    let mut calls: Vec<&str> = Vec::new();
    if layer == "handlers" {
        calls.extend(FORBIDDEN_IN_HANDLERS);
    }
    if layer != "repositories" {
        calls.extend(SQL_CALLS);
    }
    found.extend(
        calls
            .into_iter()
            .filter(|call| code.contains(*call))
            .map(|call| format!("contains {call}")),
    );
    found
}

/// Reports whether the code imports the module or names a path through it.
fn uses_module(code: &str, module: &str) -> bool {
    let is_word = |character: char| character.is_alphanumeric() || character == '_';
    let imports: Vec<&str> = code
        .split("use ")
        .skip(1)
        .filter_map(|rest| rest.split(';').next())
        .filter(|import| import.starts_with("crate") || import.starts_with(module))
        .collect();
    let imported = imports
        .iter()
        .any(|import| import.split(|c| !is_word(c)).any(|word| word == module));
    imported
        || code
            .match_indices(&format!("{module}::"))
            .any(|(at, _)| !code[..at].ends_with(is_word))
}

/// Collects violations from every source file below the directory.
fn scan(layer: &str, directory: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(directory).expect("layer directory exists") {
        let path = entry.expect("readable entry").path();
        if path.is_dir() {
            scan(layer, &path, found);
        } else {
            let source = fs::read_to_string(&path).expect("readable source");
            found.extend(
                violations(layer, &source)
                    .into_iter()
                    .map(|violation| format!("{} {violation}", path.display())),
            );
        }
    }
}

#[test]
fn layers_follow_the_architecture() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    for (layer, _) in FORBIDDEN_MODULES {
        scan(layer, &root.join(layer), &mut found);
    }
    assert!(found.is_empty(), "\n{}", found.join("\n"));
}

#[test]
fn violations_are_detected() {
    for (layer, source) in [
        (
            "handlers",
            "use crate::{\n    repositories::users,\n    state::AppState,\n};",
        ),
        ("handlers", "let user = crate::repositories::users::find();"),
        ("handlers", "ping(&state.db).await"),
        ("workflows", "use axum::Json;"),
        ("workflows", "sqlx::query(\"SELECT 1\")"),
        ("repositories", "use crate::{helpers};"),
        ("infra", "use sqlx::PgPool;"),
        ("helpers", "use crate::state::AppState;"),
    ] {
        assert!(!violations(layer, source).is_empty(), "{layer}: {source}");
    }
}

#[test]
fn allowed_code_passes() {
    for (layer, source) in [
        (
            "handlers",
            "// Skips repositories::users.\nuse crate::workflows::users;",
        ),
        (
            "workflows",
            "use crate::repositories::users;\nlet e: sqlx::Error;",
        ),
        ("models", "pub struct Health { pub redis: String }"),
    ] {
        assert_eq!(violations(layer, source), Vec::<String>::new());
    }
}
