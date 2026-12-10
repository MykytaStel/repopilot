//! Session state, the Cursor follow-up, and the blocks both agents share.

use crate::support::*;
use serde_json::Value;
use std::fs;
use std::path::Path;

#[test]
fn session_state_stays_out_of_git_status() {
    let temp = repo(&[]);
    let root = temp.path();
    start(root);
    start(root);
    write(
        root,
        "src/cart.test.ts",
        &tests_with_skips(&["applies the discount"]),
    );
    assert_eq!(stop(root).0, Some(2));

    let status = git(root, &["status", "--porcelain"]);
    assert!(!status.contains(".repopilot"), "{status}");
    let exclude = fs::read_to_string(root.join(".git/info/exclude")).expect("exclude");
    assert_eq!(exclude.matches("/.repopilot/\n").count(), 1, "{exclude}");
    let ignored = git(
        root,
        &[
            "check-ignore",
            ".repopilot/snapshot.json",
            ".repopilot/cache/marker",
            ".repopilot/sessions/session.json",
            ".repopilot/results/review.json",
        ],
    );
    assert_eq!(ignored.lines().count(), 4, "{ignored}");
}

#[test]
fn cursor_follows_up_once_per_session_and_not_on_review_context() {
    let temp = repo(&[]);
    let root = temp.path();
    assert!(run(root, CURSOR_SNAPSHOT, CURSOR_START).status.success());
    let follow_up = |root: &Path| -> Value {
        let output = run(root, CURSOR_GUARD, CURSOR_STOP);
        assert!(output.status.success(), "{output:?}");
        serde_json::from_slice(&output.stdout).expect("cursor hook prints JSON")
    };

    write(
        root,
        "package.json",
        r#"{"dependencies":{"left-pad":"1.3.0"}}"#,
    );
    assert_eq!(follow_up(root), serde_json::json!({}));

    write(
        root,
        "src/cart.test.ts",
        &tests_with_skips(&["applies the discount"]),
    );
    let message = follow_up(root)["followup_message"]
        .as_str()
        .expect("follow-up")
        .to_string();
    assert!(
        message.contains("test skipped — src/cart.test.ts"),
        "{message}"
    );
    assert_eq!(
        follow_up(root),
        serde_json::json!({}),
        "raised once per session"
    );
}

#[test]
fn claude_and_codex_hooks_delegate_to_the_shared_review_decision() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let guard = fs::read_to_string(root.join(CLAUDE_GUARD)).expect("guard script");
    assert!(guard.contains("--hook-client \"$client\""));
    assert!(!guard.contains("awk '"), "signal policy belongs to the CLI");
    let claude: Value = serde_json::from_slice(
        &fs::read(root.join("integrations/claude-code/repopilot/hooks/hooks.json")).unwrap(),
    )
    .unwrap();
    let codex: Value = serde_json::from_slice(
        &fs::read(root.join("integrations/claude-code/repopilot/hooks/codex-hooks.json")).unwrap(),
    )
    .unwrap();
    assert!(
        claude["hooks"]["Stop"][0]["hooks"][0]["command"]
            .as_str()
            .unwrap()
            .ends_with("/scripts/guard.sh")
    );
    assert!(
        codex["hooks"]["Stop"][0]["hooks"][0]["command"]
            .as_str()
            .unwrap()
            .ends_with("/scripts/guard.sh codex")
    );
}
