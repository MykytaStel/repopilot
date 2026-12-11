use crate::cli::McpClientArg;
use crate::commands::init_mcp::{MCP_DIR, mcp_output_path};
use repopilot::baseline::reader::read_baseline;
use repopilot::config::loader::load_optional_config;
use std::fs;
use std::path::Path;

const BASELINE_PATH: &str = ".repopilot/baseline.json";
const MCP_CLIENTS: [McpClientArg; 6] = [
    McpClientArg::Claude,
    McpClientArg::Codex,
    McpClientArg::Copilot,
    McpClientArg::Cursor,
    McpClientArg::Gemini,
    McpClientArg::Generic,
];

pub(super) fn render(
    root: &Path,
    invocation_dir: &Path,
    config_path: &Path,
    git_root_detected: bool,
) -> String {
    let executable = std::env::current_exe()
        .map(|path| path.display().to_string())
        .unwrap_or_else(|_| "unavailable".to_string());
    let mut lines = vec!["Setup diagnostics:".to_string()];
    lines.push(format!(
        "  CLI: RepoPilot v{} ({executable})",
        env!("CARGO_PKG_VERSION")
    ));
    lines.push(repository_root_status(
        root,
        invocation_dir,
        git_root_detected,
    ));
    lines.push(config_status(config_path));
    lines.push(baseline_status(root));
    lines.extend(mcp_status(root));
    lines.extend(hook_trust_status());
    lines.join("\n")
}

fn repository_root_status(root: &Path, invocation_dir: &Path, detected: bool) -> String {
    if detected {
        format!("  Repository root: {} (Git root)", root.display())
    } else {
        format!(
            "  Repository root: no Git root found; using current directory {}",
            invocation_dir.display()
        )
    }
}

fn config_status(path: &Path) -> String {
    if !path.is_file() {
        return format!(
            "  Config: missing at {}; built-in defaults apply",
            path.display()
        );
    }
    match load_optional_config(path) {
        Ok(config) => format!(
            "  Config: valid at {} ({} verification checks configured)",
            path.display(),
            config.verification.checks.len()
        ),
        Err(error) => format!(
            "  Config: invalid at {} ({})",
            path.display(),
            one_line(&error.to_string())
        ),
    }
}

fn baseline_status(root: &Path) -> String {
    let path = root.join(BASELINE_PATH);
    match read_baseline(&path) {
        Ok(baseline) => format!(
            "  Baseline: valid at {} ({} accepted findings)",
            path.display(),
            baseline.findings.len()
        ),
        Err(_) if !path.exists() => format!(
            "  Baseline: not present at {} (optional; create after reviewing current findings)",
            path.display()
        ),
        Err(error) => format!(
            "  Baseline: invalid or unreadable at {} ({})",
            path.display(),
            one_line(&error.to_string())
        ),
    }
}

fn mcp_status(root: &Path) -> Vec<String> {
    let bootstraps: Vec<String> = MCP_CLIENTS
        .into_iter()
        .filter_map(|client| mcp_bootstrap_status(root, client))
        .collect();

    let mut lines = if bootstraps.is_empty() {
        vec![format!(
            "  MCP bootstrap: none under {}; generate with `repopilot init --mcp-client <client>`",
            root.join(MCP_DIR).display()
        )]
    } else {
        vec![format!("  MCP bootstrap: {}", bootstraps.join("; "))]
    };
    lines.push("  MCP connection: not tested by init; register or check it in the client".into());
    lines
}

fn mcp_bootstrap_status(root: &Path, client: McpClientArg) -> Option<String> {
    let path = root.join(mcp_output_path(client));
    if !path.is_file() {
        return None;
    }
    let status = match fs::read_to_string(&path) {
        Ok(contents) => parsed_bootstrap_status(client, &contents),
        Err(_) => "unreadable",
    };
    Some(format!(
        "{}: {status} at {}",
        client_name(client),
        path.display()
    ))
}

fn parsed_bootstrap_status(client: McpClientArg, contents: &str) -> &'static str {
    match serde_json::from_str::<serde_json::Value>(contents) {
        Ok(value) if has_repo_mcp_entry(client, &value) => "valid RepoPilot MCP entry",
        Ok(_) => "missing RepoPilot MCP entry",
        Err(_) => "invalid JSON",
    }
}

fn has_repo_mcp_entry(client: McpClientArg, value: &serde_json::Value) -> bool {
    if matches!(client, McpClientArg::Claude | McpClientArg::Codex) {
        let expected = match client {
            McpClientArg::Claude => "claude mcp add repopilot -- repopilot mcp",
            McpClientArg::Codex => "codex mcp add repopilot -- repopilot mcp",
            _ => return false,
        };
        return value
            .get("registration_command")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|command| starts_with_tokens(command, expected));
    }

    let Some(server) = value
        .get("mcpServers")
        .and_then(|servers| servers.get("repopilot"))
    else {
        return false;
    };
    let has_command =
        server.get("command").and_then(serde_json::Value::as_str) == Some("repopilot");
    let has_mcp_arg = server
        .get("args")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|args| args.iter().any(|arg| arg.as_str() == Some("mcp")));
    has_command && has_mcp_arg
}

fn starts_with_tokens(value: &str, expected: &str) -> bool {
    let mut actual = value.split_whitespace();
    expected
        .split_whitespace()
        .all(|token| actual.next() == Some(token))
}

fn hook_trust_status() -> Vec<String> {
    vec![
        "  Hook trust (client-only): this CLI cannot inspect client trust decisions".into(),
        "    Codex: use `/hooks` to review, trust, or disable hooks; changed non-managed definitions remain skipped until trusted".into(),
        "    Claude Code: handle project/plugin trust in the client and use `/status` to inspect active settings sources".into(),
    ]
}

fn client_name(client: McpClientArg) -> &'static str {
    match client {
        McpClientArg::Claude => "Claude Code",
        McpClientArg::Codex => "Codex",
        McpClientArg::Copilot => "Copilot",
        McpClientArg::Cursor => "Cursor",
        McpClientArg::Gemini => "Gemini",
        McpClientArg::Generic => "generic client",
    }
}

fn one_line(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::init_mcp::mcp_bootstrap;
    use repopilot::config::template::default_config_toml;
    use tempfile::tempdir;

    fn render_at(root: &Path, config: &Path) -> String {
        render(root, root, config, false)
    }

    #[test]
    fn reports_missing_baseline_mcp_and_client_only_trust() {
        let temp = tempdir().expect("temp dir");
        let output = render_at(temp.path(), &temp.path().join("repopilot.toml"));

        assert!(output.contains("Repository root: no Git root found"));
        assert!(output.contains("Config: missing"));
        assert!(output.contains("Baseline: not present"));
        assert!(output.contains("MCP bootstrap: none"));
        assert!(output.contains("MCP connection: not tested by init"));
        assert!(output.contains("Hook trust (client-only)"));
        assert!(output.contains("/hooks"));
        assert!(output.contains("/status"));
    }

    #[test]
    fn reports_valid_config_baseline_and_mcp_bootstrap() {
        let temp = tempdir().expect("temp dir");
        let config = temp.path().join("repopilot.toml");
        fs::write(&config, default_config_toml()).expect("config");
        let baseline = temp.path().join(BASELINE_PATH);
        fs::create_dir_all(baseline.parent().expect("baseline parent")).expect("baseline dir");
        fs::write(
            &baseline,
            r#"{"schema_version":1,"tool":"repopilot","created_at":"2026-12-11T00:00:00Z","root":".","findings":[]}"#,
        )
        .expect("baseline");
        let bootstrap = temp.path().join(mcp_output_path(McpClientArg::Generic));
        fs::create_dir_all(bootstrap.parent().expect("bootstrap parent")).expect("mcp dir");
        fs::write(&bootstrap, mcp_bootstrap(McpClientArg::Generic)).expect("mcp bootstrap");

        let output = render_at(temp.path(), &config);

        assert!(output.contains("Config: valid"));
        assert!(output.contains("Baseline: valid"));
        assert!(output.contains("generic client: valid RepoPilot MCP entry"));
    }

    #[test]
    fn reports_invalid_config_baseline_and_mcp_bootstrap_without_failing() {
        let temp = tempdir().expect("temp dir");
        let config = temp.path().join("repopilot.toml");
        fs::write(&config, "invalid = [\n").expect("invalid config");
        let baseline = temp.path().join(BASELINE_PATH);
        fs::create_dir_all(baseline.parent().expect("baseline parent")).expect("baseline dir");
        fs::write(&baseline, "not json").expect("invalid baseline");
        let bootstrap = temp.path().join(mcp_output_path(McpClientArg::Generic));
        fs::create_dir_all(bootstrap.parent().expect("bootstrap parent")).expect("mcp dir");
        fs::write(&bootstrap, "not json").expect("invalid bootstrap");
        let incomplete = temp.path().join(mcp_output_path(McpClientArg::Cursor));
        fs::write(&incomplete, "{}").expect("incomplete bootstrap");

        let output = render_at(temp.path(), &config);

        assert!(output.contains("Config: invalid"));
        assert!(output.contains("Baseline: invalid or unreadable"));
        assert!(output.contains("generic client: invalid JSON"));
        assert!(output.contains("Cursor: missing RepoPilot MCP entry"));
    }

    #[test]
    fn does_not_mistake_unrelated_text_for_an_mcp_entry() {
        let temp = tempdir().expect("temp dir");
        let bootstrap = temp.path().join(mcp_output_path(McpClientArg::Generic));
        fs::create_dir_all(bootstrap.parent().expect("mcp dir parent")).expect("mcp dir");
        fs::write(&bootstrap, r#"{"note":"repopilot mcp is useful"}"#).expect("bootstrap");

        let output = render_at(temp.path(), &temp.path().join("repopilot.toml"));

        assert!(output.contains("generic client: missing RepoPilot MCP entry"));
        for client in [McpClientArg::Claude, McpClientArg::Codex] {
            let unrelated = serde_json::json!({
                "registration_command": "echo repopilot mcp"
            });
            assert!(!has_repo_mcp_entry(client, &unrelated));
        }
    }
}
