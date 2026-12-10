use crate::support::*;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

#[test]
fn a_tool_failure_and_timeout_are_never_reported_as_successful_reviews() {
    let failed = repo(&[]);
    start_client(failed.path(), "codex");
    let failure_dir = fake_cli("exit 1\necho 'simulated review failure' >&2\n", false);
    let failure = run_guard_with_path(failed.path(), "codex", true, failure_dir.path(), None);
    let failure_json: Value = serde_json::from_slice(&failure.stdout).unwrap();
    let failure_message = failure_json["systemMessage"].as_str().unwrap();
    assert!(failure_message.contains("review not run"));
    assert!(failure_message.contains("gate not run"));
    assert!(!failure_message.contains("review performed"));

    let timed = repo(&[]);
    start_client(timed.path(), "codex");
    let real_cli = env!("CARGO_BIN_EXE_repopilot");
    let timeout_dir = fake_cli(&format!("exec \"{real_cli}\" \"$@\"\n"), true);
    let timeout = run_guard_with_path(timed.path(), "codex", false, timeout_dir.path(), Some("1"));
    let timeout_json: Value = serde_json::from_slice(&timeout.stdout).unwrap();
    let message = timeout_json["systemMessage"].as_str().unwrap();
    assert_eq!(timeout_json["decision"], "block");
    assert!(
        timeout_json["reason"]
            .as_str()
            .unwrap()
            .contains("hook timed out")
    );
    assert!(message.contains("hook timed out"));
    assert!(message.contains("review not run"));
    assert!(message.contains("gate not run"));
}

fn fake_cli(command: &str, timeout_mode: bool) -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let script = if timeout_mode {
        format!(
            "#!/bin/sh\ncase \" $* \" in\n  *\" --help \"*) printf '%s\\n' '  --hook-client <CLIENT>'; exit 0;;\nesac\ncase \" $* \" in\n  *\" --hook-timeout \"*)\n{command};;\nesac\nsleep 10\n"
        )
    } else {
        format!(
            "#!/bin/sh\ncase \" $* \" in *\" --help \"*) printf '%s\\n' '  --hook-client <CLIENT>'; exit 0;; esac\n{command}\n"
        )
    };
    let path = directory.path().join("repopilot");
    fs::write(&path, script).unwrap();
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).unwrap();
    directory
}

fn run_guard_with_path(
    root: &Path,
    client: &str,
    active: bool,
    fake_bin: &Path,
    timeout: Option<&str>,
) -> std::process::Output {
    let input = stop_input(root, active);
    let real_bin = Path::new(env!("CARGO_BIN_EXE_repopilot")).parent().unwrap();
    let mut command = std::process::Command::new("sh");
    command
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join(CLAUDE_GUARD))
        .arg(client)
        .current_dir(root)
        .env(
            "PATH",
            format!(
                "{}:{}:{}",
                fake_bin.display(),
                real_bin.display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        )
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    if let Some(timeout) = timeout {
        command.env("REPOPILOT_HOOK_TIMEOUT_SECONDS", timeout);
    }
    let mut child = command.spawn().unwrap();
    use std::io::Write;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}
