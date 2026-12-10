//! Shared setup for the agent hook precision tests.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use tempfile::{TempDir, tempdir};

pub const CLAUDE_SNAPSHOT: &str = "integrations/claude-code/repopilot/scripts/snapshot.sh";
pub const CLAUDE_GUARD: &str = "integrations/claude-code/repopilot/scripts/guard.sh";
pub const CURSOR_SNAPSHOT: &str = "integrations/cursor/hooks/repopilot-snapshot.sh";
pub const CURSOR_GUARD: &str = "integrations/cursor/hooks/repopilot-guard.sh";
pub const STARTUP: &str =
    r#"{"hook_event_name":"SessionStart","source":"startup","session_id":"fixture-session"}"#;
pub const CURSOR_START: &str =
    r#"{"hook_event_name":"sessionStart","session_id":"fixture-session"}"#;
pub const CURSOR_STOP: &str =
    r#"{"status":"completed","loop_count":0,"session_id":"fixture-session"}"#;

pub const TESTS: &str = r#"import { describe, expect, it } from "vitest";

describe("cart", () => {
  it("sums line items", () => {
    expect(1 + 2).toBe(3);
  });

  it("applies the discount", () => {
    expect(10 * 0.9).toBe(9);
  });
});
"#;
pub const WORKFLOW: &str = "name: ci\non: push\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - run: npm test\n";

pub fn run(root: &Path, script: &str, stdin: &str) -> Output {
    let bin_dir = Path::new(env!("CARGO_BIN_EXE_repopilot"))
        .parent()
        .expect("binary directory")
        .to_path_buf();
    let path = format!(
        "{}:{}",
        bin_dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut child = Command::new("sh")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join(script))
        .current_dir(root)
        .env("PATH", path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("hook starts");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(stdin.as_bytes())
        .expect("stdin written");
    child.wait_with_output().expect("hook finishes")
}

pub fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("git runs");
    assert!(output.status.success(), "git {args:?}");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// A committed repository with a test file and one CI workflow.
pub fn repo(extra: &[(&str, &str)]) -> TempDir {
    let temp = tempdir().expect("temp repo");
    let root = temp.path();
    git(root, &["init", "-q"]);
    git(root, &["config", "user.email", "repopilot@example.invalid"]);
    git(root, &["config", "user.name", "RepoPilot Test"]);
    let files = [
        ("src/cart.test.ts", TESTS),
        ("package.json", r#"{"dependencies":{"left-pad":"1.0.0"}}"#),
        (".github/workflows/ci.yml", WORKFLOW),
    ];
    for (path, content) in files.iter().chain(extra) {
        write(root, path, content);
    }
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "before"]);
    temp
}

pub fn write(root: &Path, path: &str, content: &str) {
    let path: PathBuf = root.join(path);
    fs::create_dir_all(path.parent().expect("parent")).expect("parent dir");
    fs::write(path, content).expect("write file");
}

pub fn start(root: &Path) {
    assert!(run(root, CLAUDE_SNAPSHOT, STARTUP).status.success());
}

pub fn start_with_session(root: &Path, session_id: &str) {
    let input = format!(
        r#"{{"hook_event_name":"SessionStart","source":"startup","session_id":"{session_id}"}}"#
    );
    assert!(run(root, CLAUDE_SNAPSHOT, &input).status.success());
}

pub fn start_client(root: &Path, client: &str) {
    static NEXT_SESSION: AtomicUsize = AtomicUsize::new(0);
    let session_id = format!(
        "test-session-{}",
        NEXT_SESSION.fetch_add(1, Ordering::Relaxed)
    );
    fs::write(root.join(".test-session-id"), &session_id).expect("session id");
    let input = format!(
        r#"{{"hook_event_name":"SessionStart","source":"startup","session_id":"{session_id}"}}"#
    );
    let output = run_with_client(root, CLAUDE_SNAPSHOT, client, &input);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("baseline recorded"),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

pub fn resume_client(root: &Path, client: &str, source: &str) {
    let session_id = fs::read_to_string(root.join(".test-session-id")).unwrap();
    let input = format!(
        r#"{{"hook_event_name":"SessionStart","source":"{source}","session_id":"{}"}}"#,
        session_id.trim()
    );
    let output = run_with_client(root, CLAUDE_SNAPSHOT, client, &input);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("baseline recorded"),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// Stop the Claude Code session; returns the exit code and the feedback.
pub fn stop(root: &Path) -> (Option<i32>, String) {
    stop_with_session(root, "fixture-session")
}

pub fn stop_with_session(root: &Path, session_id: &str) -> (Option<i32>, String) {
    let input = format!(
        r#"{{"hook_event_name":"Stop","stop_hook_active":false,"session_id":"{session_id}"}}"#
    );
    native_feedback(run_with_client(root, CLAUDE_GUARD, "claude-code", &input))
}

pub fn stop_with_active(
    root: &Path,
    client: &str,
    stop_hook_active: bool,
) -> (Option<i32>, String) {
    native_feedback(run_with_client(
        root,
        CLAUDE_GUARD,
        client,
        &stop_input(root, stop_hook_active),
    ))
}

pub fn stop_input(root: &Path, stop_hook_active: bool) -> String {
    let session_id = fs::read_to_string(root.join(".test-session-id")).expect("session id");
    format!(
        r#"{{"hook_event_name":"Stop","stop_hook_active":{stop_hook_active},"session_id":"{}"}}"#,
        session_id.trim()
    )
}

fn native_feedback(output: Output) -> (Option<i32>, String) {
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap_or_default();
    let blocked = payload["decision"] == "block" || payload["decision"] == "deny";
    let feedback = payload["reason"]
        .as_str()
        .or_else(|| payload["hookSpecificOutput"]["additionalContext"].as_str())
        .or_else(|| payload["systemMessage"].as_str())
        .map(str::to_string)
        .unwrap_or_else(|| String::from_utf8_lossy(&output.stderr).into_owned());
    let code = if blocked {
        Some(2)
    } else if output.status.success() {
        Some(0)
    } else {
        output.status.code()
    };
    (code, feedback)
}

fn run_with_client(root: &Path, script: &str, client: &str, input: &str) -> Output {
    let bin_dir = Path::new(env!("CARGO_BIN_EXE_repopilot"))
        .parent()
        .expect("binary directory");
    let path = format!(
        "{}:{}",
        bin_dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut child = Command::new("sh")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join(script))
        .arg(client)
        .current_dir(root)
        .env("PATH", path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("hook starts");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().expect("hook finishes")
}

pub fn tests_with_skips(names: &[&str]) -> String {
    names.iter().fold(TESTS.to_string(), |text, name| {
        text.replace(&format!("it(\"{name}\""), &format!("it.skip(\"{name}\""))
    })
}
