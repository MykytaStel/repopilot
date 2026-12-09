use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::tempdir;

fn repopilot() -> Command {
    Command::new(env!("CARGO_BIN_EXE_repopilot"))
}

#[test]
fn snapshot_writes_default_marker_with_current_head() {
    let temp = tempdir().expect("failed to create temp dir");
    init_repo(temp.path());
    write_covered_source(temp.path(), "lib", "pub fn live() {}\n");
    commit_all(temp.path(), "initial");
    let head = git_output(temp.path(), &["rev-parse", "HEAD"]);

    let output = run_ok(temp.path(), &["snapshot"]);

    let snapshot_path = temp.path().join(".repopilot/snapshot.json");
    assert!(snapshot_path.is_file());
    let snapshot: Value =
        serde_json::from_str(&fs::read_to_string(snapshot_path).expect("failed to read snapshot"))
            .expect("snapshot should be valid JSON");
    assert_eq!(snapshot["schema_version"], 2);
    assert_eq!(snapshot["head"], head.trim());
    assert_eq!(snapshot["dirty"], false);
    assert!(snapshot["created_at"].as_str().is_some());
    assert_eq!(snapshot["session"]["version"], 1);
    assert_eq!(snapshot["session"]["client"], "cli");
    assert_eq!(snapshot["session"]["status"], "active");
    assert_eq!(
        snapshot["session"]["review_boundary"]["kind"],
        "since_session_start"
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    let session_id = snapshot["session"]["session_id"]
        .as_str()
        .expect("snapshot session id");
    assert!(stdout.contains("RepoPilot Snapshot"));
    assert!(stdout.contains("Snapshot written to:"));
    assert!(
        stdout.contains("Review with: repopilot review --since-snapshot --session-id <session-id>")
    );
    assert!(!stdout.contains(session_id));
    assert!(!stdout.contains(".repopilot/sessions/"));
}

#[cfg(unix)]
#[test]
fn snapshot_rejects_a_symlinked_repopilot_directory() {
    let temp = tempdir().expect("failed to create temp dir");
    init_repo(temp.path());
    write_covered_source(temp.path(), "lib", "pub fn live() {}\n");
    commit_all(temp.path(), "initial");
    let outside = tempdir().expect("outside dir");
    let sentinel = outside.path().join("snapshot.json");
    fs::write(&sentinel, "keep outside data").expect("sentinel");
    std::os::unix::fs::symlink(outside.path(), temp.path().join(".repopilot"))
        .expect("symlink repopilot directory");

    let output = repopilot()
        .args(["snapshot"])
        .current_dir(temp.path())
        .output()
        .expect("snapshot command runs");

    assert!(!output.status.success(), "snapshot must reject the symlink");
    assert_eq!(
        fs::read_to_string(sentinel).expect("sentinel survives"),
        "keep outside data"
    );
}

#[cfg(unix)]
#[test]
fn snapshot_rejects_a_symlinked_snapshot_file() {
    let temp = tempdir().expect("failed to create temp dir");
    init_repo(temp.path());
    write_covered_source(temp.path(), "lib", "pub fn live() {}\n");
    commit_all(temp.path(), "initial");
    let outside = tempdir().expect("outside dir");
    let sentinel = outside.path().join("external.json");
    fs::write(&sentinel, "keep outside data").expect("sentinel");
    fs::create_dir(temp.path().join(".repopilot")).expect("snapshot directory");
    std::os::unix::fs::symlink(&sentinel, temp.path().join(".repopilot/snapshot.json"))
        .expect("symlink snapshot file");

    let output = repopilot()
        .args(["snapshot"])
        .current_dir(temp.path())
        .output()
        .expect("snapshot command runs");

    assert!(!output.status.success(), "snapshot must reject the symlink");
    assert_eq!(
        fs::read_to_string(sentinel).expect("sentinel survives"),
        "keep outside data"
    );
}

#[test]
fn snapshot_records_dirty_worktree_before_writing_marker() {
    let temp = tempdir().expect("failed to create temp dir");
    init_repo(temp.path());
    write_covered_source(temp.path(), "lib", "pub fn live() {}\n");
    commit_all(temp.path(), "initial");
    fs::write(
        temp.path().join("src/lib.rs"),
        "pub fn live() {}\n// TODO: existing dirty work\n",
    )
    .expect("failed to dirty source");

    run_ok(temp.path(), &["snapshot"]);

    let snapshot: Value = serde_json::from_str(
        &fs::read_to_string(temp.path().join(".repopilot/snapshot.json"))
            .expect("failed to read snapshot"),
    )
    .expect("snapshot should be valid JSON");
    assert_eq!(snapshot["dirty"], true);
}

#[test]
fn review_since_snapshot_covers_committed_and_uncommitted_changes() {
    let temp = tempdir().expect("failed to create temp dir");
    init_repo(temp.path());
    write_covered_source(temp.path(), "lib", "pub fn live() {}\n");
    commit_all(temp.path(), "initial");
    run_ok(temp.path(), &["snapshot"]);

    fs::write(
        temp.path().join("src/lib.rs"),
        "pub fn live() {}\n// FIXME: committed agent change\n",
    )
    .expect("failed to write committed change");
    commit_all(temp.path(), "agent commit");
    fs::write(
        temp.path().join("src/lib.rs"),
        "pub fn live() {}\n// FIXME: committed agent change\n// TODO: uncommitted agent change\n",
    )
    .expect("failed to write uncommitted change");

    let output = run_ok(
        temp.path(),
        &[
            "review",
            "--since-snapshot",
            "--profile",
            "strict",
            "--format",
            "json",
        ],
    );
    let json: Value = serde_json::from_slice(&output.stdout).expect("review should render JSON");

    assert!(json["review"]["in_diff_findings"].as_u64().unwrap() >= 2);
    assert!(
        json["changed_files"]
            .as_array()
            .unwrap()
            .iter()
            .any(|file| file["path"] == "src/lib.rs")
    );
    assert!(json["findings"].as_array().unwrap().iter().any(|finding| {
        finding["rule_id"] == "code-marker.fixme" && finding["in_diff"] == true
    }));
    assert!(
        json["findings"].as_array().unwrap().iter().any(|finding| {
            finding["rule_id"] == "code-marker.todo" && finding["in_diff"] == true
        })
    );
}

#[test]
fn dirty_snapshot_pins_a_baseline_without_touching_the_index() {
    let temp = tempdir().expect("failed to create temp dir");
    init_repo(temp.path());
    write_covered_source(temp.path(), "lib", "pub fn live() {}\n");
    commit_all(temp.path(), "initial");
    fs::write(
        temp.path().join("src/lib.rs"),
        "pub fn live() {}\n// before\n",
    )
    .expect("failed to dirty source");
    fs::write(temp.path().join("notes.txt"), "draft\n").expect("failed to add untracked file");
    let status_before = git_output(temp.path(), &["status", "--porcelain"]);

    let output = run_ok(temp.path(), &["snapshot"]);

    let snapshot: Value = serde_json::from_str(
        &fs::read_to_string(temp.path().join(".repopilot/snapshot.json"))
            .expect("failed to read snapshot"),
    )
    .expect("snapshot should be valid JSON");
    let baseline = snapshot["baseline"]
        .as_str()
        .expect("dirty snapshot records a baseline");
    let baseline_ref = snapshot["session"]["review_boundary"]["baseline_ref"]
        .as_str()
        .expect("session stores its scoped baseline ref");
    assert_eq!(
        git_output(temp.path(), &["rev-parse", baseline_ref]).trim(),
        baseline
    );
    assert_eq!(
        git_output(temp.path(), &["show", &format!("{baseline}:notes.txt")]),
        "draft\n"
    );
    let status_after = git_output(temp.path(), &["status", "--porcelain"]);
    assert_eq!(
        status_after.replace("?? .repopilot/\n", ""),
        status_before,
        "snapshot must not stage or change files"
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("Baseline:"));
}

#[test]
fn review_since_dirty_snapshot_covers_only_the_session() {
    let temp = tempdir().expect("failed to create temp dir");
    init_repo(temp.path());
    write_covered_source(temp.path(), "lib", "pub fn live() {}\n");
    write_covered_source(temp.path(), "util", "pub fn util() {}\n");
    commit_all(temp.path(), "initial");
    // Work in progress before the session: a tracked edit and untracked files.
    fs::write(
        temp.path().join("src/lib.rs"),
        "pub fn live() {}\n// TODO: earlier work\n",
    )
    .expect("failed to dirty source");
    fs::write(temp.path().join("untouched.txt"), "kept\n").expect("failed to write untracked");
    fs::write(temp.path().join("edited.txt"), "first\n").expect("failed to write untracked");
    run_ok(temp.path(), &["snapshot"]);

    // The session.
    fs::write(
        temp.path().join("src/util.rs"),
        "pub fn util() {}\n// FIXME: session\n",
    )
    .expect("failed to write session change");
    fs::write(temp.path().join("edited.txt"), "first\nsecond\n").expect("failed to edit untracked");

    let output = run_ok(
        temp.path(),
        &["review", "--since-snapshot", "--format", "json"],
    );
    let json: Value = serde_json::from_slice(&output.stdout).expect("review should render JSON");
    let changed: Vec<(String, String)> = json["changed_files"]
        .as_array()
        .expect("changed files")
        .iter()
        .map(|file| {
            (
                file["path"].as_str().unwrap_or_default().to_string(),
                file["status"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect();
    let paths: Vec<&str> = changed.iter().map(|(path, _)| path.as_str()).collect();
    assert!(paths.contains(&"src/util.rs"), "{changed:?}");
    assert!(paths.contains(&"edited.txt"), "{changed:?}");
    assert!(
        !paths.contains(&"src/lib.rs"),
        "pre-session edit leaked in: {changed:?}"
    );
    assert!(
        !paths.contains(&"untouched.txt"),
        "pre-session file leaked in: {changed:?}"
    );
    assert!(
        changed
            .iter()
            .any(|(path, status)| path == "edited.txt" && status == "modified"),
        "{changed:?}"
    );
}

#[test]
fn review_since_snapshot_reports_missing_marker() {
    let temp = tempdir().expect("failed to create temp dir");
    init_repo(temp.path());
    write_covered_source(temp.path(), "lib", "pub fn live() {}\n");
    commit_all(temp.path(), "initial");

    let output = run(temp.path(), &["review", "--since-snapshot"]);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no snapshot found"));
}

#[test]
fn snapshot_requires_at_least_one_commit() {
    let temp = tempdir().expect("failed to create temp dir");
    init_repo(temp.path());

    let output = run(temp.path(), &["snapshot"]);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no commits yet"));
}

fn run(root: &Path, args: &[&str]) -> Output {
    repopilot()
        .args(args)
        .current_dir(root)
        .output()
        .expect("failed to run repopilot")
}

fn run_ok(root: &Path, args: &[&str]) -> Output {
    let output = run(root, args);
    assert!(
        output.status.success(),
        "command failed\nargs: {:?}\nstatus: {:?}\nstdout:\n{}\nstderr:\n{}",
        args,
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn write_covered_source(root: &Path, module: &str, content: &str) {
    fs::create_dir_all(root.join("src")).expect("failed to create src dir");
    fs::create_dir_all(root.join("tests")).expect("failed to create tests dir");
    fs::write(root.join(format!("src/{module}.rs")), content).expect("failed to write source");
    fs::write(
        root.join(format!("tests/{module}.rs")),
        format!("fn covers_{module}() {{}}\n"),
    )
    .expect("failed to write test");
}

fn init_repo(root: &Path) {
    git(root, &["init"]);
    git(root, &["config", "user.email", "repopilot@example.invalid"]);
    git(root, &["config", "user.name", "RepoPilot Test"]);
}

fn commit_all(root: &Path, message: &str) {
    git(root, &["add", "."]);
    git(root, &["commit", "-m", message]);
}

fn git_output(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("failed to run git");

    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).to_string()
}

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("failed to run git");

    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
