use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn concurrent_worktrees_keep_separate_session_records_and_baselines() {
    let main = tempdir().expect("main worktree");
    let linked_parent = tempdir().expect("linked parent");
    let linked_path = linked_parent.path().join("linked");
    init_repo(main.path());
    write_source(main.path(), "lib", "pub fn live() {}\n");
    commit_all(main.path());
    git(
        main.path(),
        &[
            "worktree",
            "add",
            "-b",
            "session-linked",
            linked_path.to_str().unwrap(),
            "HEAD",
        ],
    );
    fs::write(main.path().join("main-only.txt"), "main state\n").unwrap();
    fs::write(linked_path.join("linked-only.txt"), "linked state\n").unwrap();

    snapshot(main.path());
    snapshot(&linked_path);
    let main_state = session_json(main.path(), "same-session-id");
    let linked_state = session_json(&linked_path, "same-session-id");
    assert_ne!(
        main_state["session"]["worktree"]["id"],
        linked_state["session"]["worktree"]["id"]
    );
    let main_ref = main_state["session"]["review_boundary"]["baseline_ref"]
        .as_str()
        .unwrap();
    let linked_ref = linked_state["session"]["review_boundary"]["baseline_ref"]
        .as_str()
        .unwrap();
    assert_ne!(main_ref, linked_ref);

    let main_base = main_state["baseline"].as_str().unwrap();
    let linked_base = linked_state["baseline"].as_str().unwrap();
    assert_eq!(
        git_output(
            main.path(),
            &["show", &format!("{main_base}:main-only.txt")]
        ),
        "main state\n"
    );
    assert_eq!(
        git_output(
            &linked_path,
            &["show", &format!("{linked_base}:linked-only.txt")]
        ),
        "linked state\n"
    );
    assert!(!git_succeeds(
        main.path(),
        &["cat-file", "-e", &format!("{main_base}:linked-only.txt")]
    ));
    assert!(!git_succeeds(
        &linked_path,
        &["cat-file", "-e", &format!("{linked_base}:main-only.txt")]
    ));
}

fn snapshot(root: &Path) {
    let output = Command::new(env!("CARGO_BIN_EXE_repopilot"))
        .args([
            "snapshot",
            "--client",
            "test",
            "--session-id",
            "same-session-id",
        ])
        .current_dir(root)
        .output()
        .expect("snapshot runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn session_json(root: &Path, id: &str) -> Value {
    let directory = root.join(".repopilot/sessions");
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        let state: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        if state["session"]["session_id"] == id {
            return state;
        }
    }
    panic!("session {id} missing");
}

fn write_source(root: &Path, module: &str, source: &str) {
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("tests")).unwrap();
    fs::write(root.join(format!("src/{module}.rs")), source).unwrap();
    fs::write(
        root.join(format!("tests/{module}.rs")),
        "fn covers_module() {}\n",
    )
    .unwrap();
}

fn init_repo(root: &Path) {
    git(root, &["init", "-q"]);
    git(root, &["config", "user.email", "repopilot@example.invalid"]);
    git(root, &["config", "user.name", "RepoPilot Test"]);
}

fn commit_all(root: &Path) {
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "initial"]);
}

fn git_output(root: &Path, args: &[&str]) -> String {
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
    String::from_utf8_lossy(&output.stdout).to_string()
}

fn git_succeeds(root: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap()
        .status
        .success()
}

fn git(root: &Path, args: &[&str]) {
    assert!(git_succeeds(root, args), "git {args:?}");
}
