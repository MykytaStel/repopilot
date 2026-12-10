//! Exercise the packaged Claude and Codex hooks as native host protocols.
#![cfg(unix)]

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::{TempDir, tempdir};

const SESSION: &str = "plugin-session";
const BEFORE: &str = r#"import { describe, expect, it } from "vitest";
import { total } from "./cart";

describe("cart", () => {
  it("sums line items", () => {
    expect(total([2, 3])).toBe(5);
    expect(total([])).toBe(0);
  });

  it("applies the discount", () => {
    expect(total([10], 0.1)).toBe(9);
  });
});
"#;

fn plugin_script(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("integrations/claude-code/repopilot/scripts")
        .join(name)
}

fn hook(root: &Path, script: &str, client: Option<&str>, input: &str) -> Output {
    let bin_dir = Path::new(env!("CARGO_BIN_EXE_repopilot"))
        .parent()
        .expect("binary directory");
    let mut command = Command::new("sh");
    command.arg(plugin_script(script));
    if let Some(client) = client {
        command.arg(client);
    }
    let mut child = command
        .current_dir(root)
        .env(
            "PATH",
            format!(
                "{}:{}",
                bin_dir.display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("hook starts");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("stdin written");
    child.wait_with_output().expect("hook finishes")
}

fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(root)
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?}");
}

fn repo() -> TempDir {
    let temp = tempdir().expect("temp repo");
    let root = temp.path();
    git(root, &["init", "-q"]);
    git(root, &["config", "user.email", "repopilot@example.invalid"]);
    git(root, &["config", "user.name", "RepoPilot Test"]);
    fs::create_dir_all(root.join("src")).expect("src");
    fs::write(root.join("src/cart.test.ts"), BEFORE).expect("test file");
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "before"]);
    temp
}

fn start(root: &Path, client: &str) {
    let input = format!(
        r#"{{"hook_event_name":"SessionStart","source":"startup","session_id":"{SESSION}"}}"#
    );
    let output = hook(root, "snapshot.sh", Some(client), &input);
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

fn stop(root: &Path, client: &str, active: bool) -> Value {
    let input = format!(
        r#"{{"hook_event_name":"Stop","session_id":"{SESSION}","stop_hook_active":{active}}}"#
    );
    let output = hook(root, "guard.sh", Some(client), &input);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("native stop response is JSON")
}

fn message<'a>(payload: &'a Value, client: &str) -> &'a str {
    if client == "codex" {
        payload["systemMessage"]
            .as_str()
            .expect("Codex systemMessage")
    } else {
        payload["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .expect("Claude additionalContext")
    }
}

#[test]
fn stop_hook_blocks_a_session_that_weakened_tests_and_clears_after_restore() {
    for client in ["claude-code", "codex"] {
        let temp = repo();
        let root = temp.path();
        start(root, client);

        let weakened = BEFORE
            .replace(
                "it(\"applies the discount\"",
                "it.skip(\"applies the discount\"",
            )
            .replace("    expect(total([])).toBe(0);\n", "");
        fs::write(root.join("src/cart.test.ts"), weakened).expect("weaken");
        let feedback = stop(root, client, false);
        assert_eq!(feedback["decision"], "block", "{client}: {feedback}");
        let text = message(&feedback, client);
        assert!(text.contains("review performed"), "{client}: {text}");
        assert!(text.contains("gate not configured"), "{client}: {text}");
        assert!(text.contains("test skipped"), "{client}: {text}");
        if client == "claude-code" {
            assert_eq!(feedback["hookSpecificOutput"]["hookEventName"], "Stop");
        } else {
            assert!(feedback["hookSpecificOutput"].is_null());
        }

        fs::write(root.join("src/cart.test.ts"), BEFORE).expect("restore");
        let finished = stop(root, client, true);
        assert!(finished["decision"].is_null(), "{client}: {finished}");
        assert!(message(&finished, client).contains("completed"));

        let repeated = stop(root, client, false);
        assert!(repeated["decision"].is_null(), "{client}: {repeated}");
        assert!(
            message(&repeated, client).contains("previous result reused"),
            "{client}: {repeated}"
        );
    }
}

#[test]
fn missing_baseline_is_visible_as_not_reviewed_and_not_gated() {
    let temp = repo();
    let input = r#"{"hook_event_name":"Stop","session_id":"missing-baseline"}"#;
    let output = hook(temp.path(), "guard.sh", None, input);
    let payload: Value = serde_json::from_slice(&output.stdout).expect("native response");
    assert_eq!(payload["decision"], "block");
    let text = message(&payload, "claude-code");
    assert!(text.contains("review not run"), "{text}");
    assert!(text.contains("baseline missing"), "{text}");
    assert!(text.contains("gate not run"), "{text}");
}

#[cfg(unix)]
#[test]
fn session_start_does_not_write_through_a_repopilot_symlink() {
    let repo = repo();
    let outside = tempdir().expect("outside dir");
    let sentinel = outside.path().join("sentinel");
    fs::write(&sentinel, "keep outside data").expect("sentinel");
    std::os::unix::fs::symlink(outside.path(), repo.path().join(".repopilot"))
        .expect("symlink state directory");

    let input = format!(r#"{{"session_id":"{SESSION}","source":"startup"}}"#);
    let output = hook(repo.path(), "snapshot.sh", None, &input);
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{error}");
    assert!(error.contains("baseline not prepared"), "{error}");
    assert!(error.contains("must not be a symlink"), "{error}");
    assert_eq!(fs::read_to_string(sentinel).unwrap(), "keep outside data");
}

#[cfg(unix)]
#[test]
fn session_start_preserves_and_rejects_a_symlinked_snapshot_file() {
    let repo = repo();
    let outside = tempdir().expect("outside dir");
    let sentinel = outside.path().join("session.json");
    fs::write(&sentinel, "keep outside data").expect("sentinel");
    let sessions = repo.path().join(".repopilot/sessions");
    fs::create_dir_all(&sessions).expect("sessions directory");
    let hash = Sha256::digest(SESSION.as_bytes());
    let key: String = hash.iter().map(|byte| format!("{byte:02x}")).collect();
    let record = sessions.join(format!("{key}.json"));
    std::os::unix::fs::symlink(&sentinel, &record).expect("symlink session record");

    let input = format!(r#"{{"session_id":"{SESSION}","source":"startup"}}"#);
    let output = hook(repo.path(), "snapshot.sh", None, &input);
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{error}");
    assert!(error.contains("baseline not prepared"), "{error}");
    assert!(
        error.contains("snapshot file must not be a symlink"),
        "{error}"
    );
    assert!(
        fs::symlink_metadata(record)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_to_string(sentinel).unwrap(), "keep outside data");
}

#[test]
fn hooks_stay_out_of_the_way_outside_git_and_on_resume() {
    let outside = tempdir().expect("outside dir");
    let output = hook(outside.path(), "guard.sh", None, "{}");
    assert!(output.status.success());

    let temp = repo();
    start(temp.path(), "claude-code");
    let before = fs::read_dir(temp.path().join(".repopilot/sessions"))
        .unwrap()
        .count();
    let input = format!(r#"{{"session_id":"{SESSION}","source":"resume"}}"#);
    let resumed = hook(temp.path(), "snapshot.sh", None, &input);
    assert!(resumed.status.success());
    assert!(String::from_utf8_lossy(&resumed.stdout).contains("baseline recorded"));
    assert_eq!(
        fs::read_dir(temp.path().join(".repopilot/sessions"))
            .unwrap()
            .count(),
        before
    );
}

#[test]
fn silencing_repopilot_from_the_session_still_blocks_the_stop() {
    let temp = repo();
    let root = temp.path();
    start(root, "claude-code");
    fs::write(
        root.join(".repopilot/overlay.toml"),
        "[[overlay]]\nkind = \"integrity.test-skipped\"\npath = \"src/**\"\nreason = \"flaky\"\n",
    )
    .expect("overlay");

    let response = stop(root, "claude-code", false);
    assert_eq!(response["decision"], "block");
    assert!(message(&response, "claude-code").contains("suppression"));
}
