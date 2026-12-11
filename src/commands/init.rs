use crate::cli::{InitOptions, McpClientArg};
use crate::commands::init_diagnostics;
use crate::commands::init_mcp::{mcp_bootstrap, mcp_output_path};
use crate::commands::init_suggestions::{detect, render as render_init_suggestions};
use crate::commands::init_suggestions_export::render as render_init_suggestions_toml;
use repopilot::config::loader::load_optional_config;
use repopilot::config::template::default_config_toml;
use repopilot::review::diff::resolve_git_root;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const ACTION_PATH: &str = ".github/workflows/repopilot-review.yml";

pub fn run(options: InitOptions) -> Result<(), Box<dyn std::error::Error>> {
    let invocation_dir = std::env::current_dir()?;
    run_at(options, &invocation_dir)
}

fn run_at(options: InitOptions, invocation_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let resolved_git_root = resolve_git_root(invocation_dir).ok();
    let root = resolved_git_root
        .clone()
        .unwrap_or_else(|| invocation_dir.to_path_buf());
    let generate_action = options.github_action || options.all;
    let mcp_client = options
        .mcp_client
        .or(options.all.then_some(McpClientArg::Generic));

    let config_path =
        explicit_or_default_config_path(options.path.as_deref(), invocation_dir, &root);
    let suggestions_path = options
        .suggestions_output
        .as_deref()
        .map(|path| explicit_or_default_config_path(Some(path), invocation_dir, &root));
    if suggestions_path.as_ref() == Some(&config_path) {
        return Err("suggestions output must be different from the RepoPilot config path".into());
    }
    let config = default_config_toml();
    write_owned_file(&config_path, &config, options.force, "RepoPilot config")?;
    write_requested_integrations(&root, options.force, generate_action, mcp_client)?;

    let configured_check_ids = load_configured_check_ids(&config_path);
    let suggestions = detect(&root, configured_check_ids.as_ref());
    write_suggestions_output(suggestions_path.as_deref(), &suggestions, options.force)?;

    println!();
    println!(
        "{}",
        init_diagnostics::render(
            &root,
            invocation_dir,
            &config_path,
            resolved_git_root.is_some()
        )
    );
    print_next_steps(
        &config_path,
        &root,
        invocation_dir,
        generate_action,
        mcp_client,
    );
    println!();
    print!("{}", render_init_suggestions(&suggestions));
    Ok(())
}

fn write_requested_integrations(
    root: &Path,
    force: bool,
    action: bool,
    mcp: Option<McpClientArg>,
) -> Result<(), Box<dyn std::error::Error>> {
    if action {
        write_owned_file(
            &root.join(ACTION_PATH),
            &github_action_workflow(),
            force,
            "GitHub Actions workflow",
        )?;
    }
    if let Some(client) = mcp {
        let path = root.join(mcp_output_path(client));
        write_owned_file(&path, &mcp_bootstrap(client), force, "MCP bootstrap")?;
    }
    Ok(())
}

fn load_configured_check_ids(config_path: &Path) -> Option<BTreeSet<String>> {
    load_optional_config(config_path).ok().map(|config| {
        config
            .verification
            .checks
            .into_iter()
            .map(|check| check.id)
            .collect()
    })
}

fn write_suggestions_output(
    path: Option<&Path>,
    suggestions: &crate::commands::init_suggestions::InitSuggestions,
    force: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = path {
        write_owned_file(
            path,
            &render_init_suggestions_toml(suggestions),
            force,
            "init suggestions",
        )?;
    }
    Ok(())
}

fn explicit_or_default_config_path(
    explicit: Option<&Path>,
    invocation_dir: &Path,
    root: &Path,
) -> PathBuf {
    match explicit {
        Some(path) if path.is_absolute() => path.to_path_buf(),
        Some(path) => invocation_dir.join(path),
        None => root.join("repopilot.toml"),
    }
}

fn write_owned_file(
    path: &Path,
    content: &str,
    force: bool,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if path.exists() && !force {
        println!(
            "{label} already exists at {}. Use `repopilot init --force` to overwrite RepoPilot-owned generated files.",
            path.display()
        );
        return Ok(());
    }

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)?;
    println!("Created {label} at {}", path.display());
    Ok(())
}

fn github_action_workflow() -> String {
    format!(
        r#"name: RepoPilot review

on:
  pull_request:

permissions:
  contents: read
  pull-requests: write
  security-events: write

jobs:
  repopilot:
    uses: MykytaStel/repopilot/.github/workflows/repopilot-pr-review.yml@v{}
    with:
      fail-on-review: none
      upload-sarif: true
"#,
        env!("CARGO_PKG_VERSION")
    )
}

fn print_next_steps(
    config: &Path,
    root: &Path,
    invocation_dir: &Path,
    action: bool,
    mcp: Option<McpClientArg>,
) {
    println!();
    println!("Next:");
    if invocation_dir != root {
        println!("  cd {}", root.display());
    }
    println!("Review current changes:");
    println!("  {}", review_command(config, root));
    println!("Audit the full repository:");
    println!("  repopilot scan . --config {}", config.display());

    if action {
        println!("  git add {ACTION_PATH}");
        println!("  open a pull request to verify the generated RepoPilot workflow");
    }
    if let Some(client) = mcp {
        println!("  review {}", mcp_output_path(client).display());
        println!("  copy or register the MCP entry in your client explicitly");
    }
}

fn review_command(config: &Path, root: &Path) -> String {
    if config == root.join("repopilot.toml") {
        "repopilot review .".to_string()
    } else {
        format!("repopilot review . --config {}", config.display())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::init_mcp::MCP_DIR;
    use tempfile::tempdir;

    fn options(root: &Path) -> InitOptions {
        InitOptions {
            force: false,
            path: Some(root.join("repopilot.toml")),
            suggestions_output: None,
            github_action: false,
            mcp_client: None,
            all: false,
        }
    }

    #[test]
    fn init_generates_config_action_and_generic_mcp_bootstrap() {
        let temp = tempdir().expect("temp dir");
        let mut options = options(temp.path());
        options.github_action = true;
        options.mcp_client = Some(McpClientArg::Generic);

        run_at(options, temp.path()).expect("init succeeds");

        assert!(temp.path().join("repopilot.toml").is_file());
        let action = fs::read_to_string(temp.path().join(ACTION_PATH)).expect("action");
        assert!(action.contains(&format!(
            "repopilot-pr-review.yml@v{}",
            env!("CARGO_PKG_VERSION")
        )));
        assert!(action.contains("upload-sarif: true"));

        let mcp = fs::read_to_string(temp.path().join(MCP_DIR).join("generic.json")).expect("mcp");
        assert!(mcp.contains("\"repopilot\""));
        assert!(mcp.contains("\"--root\""));
    }

    #[test]
    fn init_preserves_existing_generated_files_without_force() {
        let temp = tempdir().expect("temp dir");
        let path = temp.path().join("repopilot.toml");
        fs::write(&path, "custom = true\n").expect("existing config");

        run_at(options(temp.path()), temp.path()).expect("init succeeds");

        assert_eq!(fs::read_to_string(path).expect("config"), "custom = true\n");
    }

    #[test]
    fn force_replaces_existing_config() {
        let temp = tempdir().expect("temp dir");
        let path = temp.path().join("repopilot.toml");
        fs::write(&path, "custom = true\n").expect("existing config");
        let mut options = options(temp.path());
        options.force = true;

        run_at(options, temp.path()).expect("init succeeds");

        assert_ne!(fs::read_to_string(path).expect("config"), "custom = true\n");
    }
}
