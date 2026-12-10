use crate::support::*;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

#[test]
fn codex_and_claude_complete_feedback_fix_and_repeated_stop_without_a_loop() {
    for (client, expected_event) in [("claude-code", "Stop"), ("codex", "Stop")] {
        let temp = repo(&[]);
        let root = temp.path();
        start_client(root, client);
        let baseline_ref = session_record(root)["session"]["review_boundary"]["baseline_ref"]
            .as_str()
            .unwrap()
            .to_string();
        resume_client(root, client, "resume");
        resume_client(root, client, "compact");
        assert_eq!(
            session_record(root)["session"]["review_boundary"]["baseline_ref"]
                .as_str()
                .unwrap(),
            baseline_ref
        );
        write(
            root,
            "src/cart.test.ts",
            &tests_with_skips(&["applies the discount"]),
        );

        let first = native_stop(root, client, false);
        let first_json: Value = serde_json::from_slice(&first.stdout).expect("native stop JSON");
        assert_eq!(first_json["decision"], "block");
        let feedback = first_json["reason"].as_str().unwrap();
        assert!(
            feedback.contains("review performed"),
            "{client}: {feedback}"
        );
        assert!(feedback.contains("Restore the reported safeguard"));
        if client == "claude-code" {
            assert_eq!(
                first_json["hookSpecificOutput"]["hookEventName"],
                expected_event
            );
        }

        write(root, "src/cart.test.ts", TESTS);
        let (code, fixed) = stop_with_active(root, client, true);
        assert_eq!(code, Some(0), "{client}: {fixed}");
        assert!(fixed.contains("review performed"), "{client}: {fixed}");
        assert!(fixed.contains("completed"), "{client}: {fixed}");

        let result_ref = session_record(root)["session"]["result_ref"]
            .as_str()
            .unwrap()
            .to_string();
        let (code, repeated) = stop_with_active(root, client, false);
        assert_eq!(code, Some(0), "{client}: {repeated}");
        assert!(
            repeated.contains("previous result reused"),
            "{client}: {repeated}"
        );
        assert_eq!(session_record(root)["session"]["result_ref"], result_ref);
    }
}

#[test]
fn a_confirmed_failing_gate_is_reported_without_a_second_continuation() {
    let temp = repo(&[("repopilot.toml", "[review]\nfail_on = \"definitely\"\n")]);
    let root = temp.path();
    start_client(root, "claude-code");
    write(root, "src/auth/session.ts", "export const session = {};\n");

    let (code, first) = stop_with_active(root, "claude-code", false);
    assert_eq!(code, Some(2), "{first}");
    assert!(first.contains("gate fired"), "{first}");
    let (code, confirmed) = stop_with_active(root, "claude-code", true);
    assert_eq!(code, Some(0), "{confirmed}");
    assert!(confirmed.contains("gate fired"), "{confirmed}");
    assert!(confirmed.contains("acknowledged after one feedback pass"));

    let (code, repeated) = stop_with_active(root, "claude-code", false);
    assert_eq!(code, Some(0), "{repeated}");
    assert!(repeated.contains("previous result reused"), "{repeated}");
    assert!(repeated.contains("gate fired"), "{repeated}");
}

#[test]
fn missing_baseline_stale_session_and_busy_are_distinct_non_success_results() {
    let missing = repo(&[]);
    start_client(missing.path(), "claude-code");
    let missing_record = session_record_path(missing.path());
    fs::remove_file(missing_record).unwrap();
    let missing_result = native_stop(missing.path(), "claude-code", false);
    let missing_payload: Value = serde_json::from_slice(&missing_result.stdout).unwrap();
    assert_eq!(missing_payload["decision"], "block");
    let missing_text = hook_context(&missing_result.stdout);
    assert!(missing_text.contains("baseline missing"), "{missing_text}");
    assert!(missing_text.contains("review not run"));
    assert!(missing_text.contains("gate not run"));

    let stale = repo(&[]);
    start_client(stale.path(), "claude-code");
    let stale_record = session_record_path(stale.path());
    let value: Value = serde_json::from_slice(&fs::read(&stale_record).unwrap()).unwrap();
    let baseline_ref = value["session"]["review_boundary"]["baseline_ref"]
        .as_str()
        .unwrap();
    git(stale.path(), &["update-ref", "-d", baseline_ref]);
    let stale_result = native_stop(stale.path(), "claude-code", true);
    let stale_text = hook_context(&stale_result.stdout);
    assert!(stale_text.contains("session is stale"), "{stale_text}");
    assert!(stale_text.contains("gate not run"));

    let busy = repo(&[]);
    start_client(busy.path(), "claude-code");
    let id = fs::read_to_string(busy.path().join(".test-session-id")).unwrap();
    let hash = Sha256::digest(id.trim().as_bytes());
    let suffix: String = hash.iter().map(|byte| format!("{byte:02x}")).collect();
    fs::write(
        busy.path()
            .join(".repopilot/sessions")
            .join(format!("{suffix}.hook.lock")),
        format!("{}\n", std::process::id()),
    )
    .unwrap();
    let busy_result = native_stop(busy.path(), "claude-code", true);
    let busy_text = hook_context(&busy_result.stdout);
    assert!(
        busy_text.contains("another review is running"),
        "{busy_text}"
    );
    assert!(busy_text.contains("review not run"));
    assert!(busy_text.contains("gate not run"));
}

fn native_stop(root: &Path, client: &str, active: bool) -> std::process::Output {
    let input = stop_input(root, active);
    let mut command = std::process::Command::new("sh");
    command
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join(CLAUDE_GUARD))
        .arg(client)
        .current_dir(root)
        .env(
            "PATH",
            format!(
                "{}:{}",
                Path::new(env!("CARGO_BIN_EXE_repopilot"))
                    .parent()
                    .unwrap()
                    .display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        )
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = command.spawn().expect("native hook starts");
    use std::io::Write;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn session_record(root: &Path) -> Value {
    let path = session_record_path(root);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn session_record_path(root: &Path) -> std::path::PathBuf {
    let id = fs::read_to_string(root.join(".test-session-id")).unwrap();
    for entry in fs::read_dir(root.join(".repopilot/sessions")).unwrap() {
        let path = entry.unwrap().path();
        let value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        if value["session"]["session_id"] == id.trim() {
            return path;
        }
    }
    panic!("session record is missing");
}

fn hook_context(output: &[u8]) -> String {
    let payload: Value = serde_json::from_slice(output).expect("Claude hook JSON");
    payload["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .to_string()
}
