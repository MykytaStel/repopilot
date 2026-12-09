use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn overlapping_sessions_mark_each_active_record_as_shared() {
    let repo = tempdir().expect("repo");
    git(repo.path(), &["init", "-q"]);
    git(
        repo.path(),
        &["config", "user.email", "repopilot@example.invalid"],
    );
    git(repo.path(), &["config", "user.name", "RepoPilot Test"]);
    fs::write(repo.path().join("README.md"), "initial\n").unwrap();
    git(repo.path(), &["add", "."]);
    git(repo.path(), &["commit", "-qm", "initial"]);

    snapshot(repo.path(), "first");
    fs::write(
        repo.path().join("README.md"),
        "edited by an unknown session\n",
    )
    .unwrap();
    snapshot(repo.path(), "second");

    for id in ["first", "second"] {
        let state = session_state(repo.path(), id);
        assert_eq!(state["session"]["review_boundary"]["shared_scope"], true);
        assert!(
            state["session"]["review_boundary"]["attribution_limit"]
                .as_str()
                .unwrap()
                .contains("cannot attribute each edit to one session")
        );
    }
}

fn snapshot(root: &Path, id: &str) {
    let output = Command::new(env!("CARGO_BIN_EXE_repopilot"))
        .args(["snapshot", "--client", "test", "--session-id", id])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn session_state(root: &Path, id: &str) -> Value {
    for entry in fs::read_dir(root.join(".repopilot/sessions")).unwrap() {
        let path = entry.unwrap().path();
        let state: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        if state["session"]["session_id"] == id {
            return state;
        }
    }
    panic!("session {id} missing");
}

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
