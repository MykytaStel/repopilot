use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::tempdir;

#[test]
fn review_returns_recovery_actions_for_missing_and_corrupt_records() {
    let repo = tempdir().expect("repo");
    init_repo(repo.path());
    commit(repo.path(), "initial");
    run_ok(
        repo.path(),
        &["snapshot", "--client", "cli", "--session-id", "known"],
    );
    fs::write(session_path(repo.path(), "known"), "{").expect("corrupt record");

    let corrupt = run(
        repo.path(),
        &["review", "--since-snapshot", "--session-id", "known"],
    );
    assert!(String::from_utf8_lossy(&corrupt.stderr).contains("repair_session_record"));
    let missing = run(
        repo.path(),
        &["review", "--since-snapshot", "--session-id", "missing"],
    );
    assert!(String::from_utf8_lossy(&missing.stderr).contains("start_new_session"));
}

#[test]
fn revision_change_returns_recovery_action_for_resume_and_review() {
    let repo = tempdir().expect("repo");
    init_repo(repo.path());
    commit(repo.path(), "initial");
    fs::write(repo.path().join("next.txt"), "second revision\n").unwrap();
    git(repo.path(), &["add", "."]);
    git(repo.path(), &["commit", "-qm", "second"]);
    run_ok(
        repo.path(),
        &["snapshot", "--client", "cli", "--session-id", "revision"],
    );
    git(repo.path(), &["reset", "--hard", "HEAD~1"]);

    for output in [
        run(
            repo.path(),
            &[
                "snapshot",
                "--transition",
                "resume",
                "--client",
                "cli",
                "--session-id",
                "revision",
            ],
        ),
        run(
            repo.path(),
            &["review", "--since-snapshot", "--session-id", "revision"],
        ),
    ] {
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("start_new_session"),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn session_path(root: &Path, session_id: &str) -> std::path::PathBuf {
    for entry in fs::read_dir(root.join(".repopilot/sessions")).unwrap() {
        let path = entry.unwrap().path();
        let record: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        if record["session"]["session_id"] == session_id {
            return path;
        }
    }
    panic!("session {session_id} missing");
}

fn run(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_repopilot"))
        .args(args)
        .current_dir(root)
        .output()
        .unwrap()
}

fn run_ok(root: &Path, args: &[&str]) -> Output {
    let output = run(root, args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn init_repo(root: &Path) {
    git(root, &["init", "-q"]);
    git(root, &["config", "user.email", "repopilot@example.invalid"]);
    git(root, &["config", "user.name", "RepoPilot Test"]);
}

fn commit(root: &Path, message: &str) {
    fs::write(root.join("README.md"), format!("{message}\n")).unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", message]);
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
