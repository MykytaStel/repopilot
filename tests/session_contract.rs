use serde_json::Value;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::tempdir;

#[test]
fn repeated_start_resume_and_finish_preserve_the_session_boundary() {
    let repo = tempdir().expect("repo");
    init_repo(repo.path());
    write_source(repo.path(), "lib", "pub fn live() {}\n");
    commit_all(repo.path(), "initial");
    fs::write(
        repo.path().join("src/lib.rs"),
        "pub fn live() {}\n// TODO: pre-session\n",
    )
    .expect("pre-session edit");
    let start_args = ["snapshot", "--client", "cli", "--session-id", "s-123"];
    run_ok(repo.path(), &start_args);
    let first = session_json(repo.path(), "s-123");
    let base = first["session"]["review_boundary"]["baseline_revision"]
        .as_str()
        .unwrap()
        .to_string();

    fs::write(
        repo.path().join("src/new.rs"),
        "// TODO: session edit\npub fn added() {}\n",
    )
    .expect("session edit");
    run_ok(repo.path(), &start_args);
    run_ok(
        repo.path(),
        &[
            "snapshot",
            "--transition",
            "resume",
            "--client",
            "cli",
            "--session-id",
            "s-123",
        ],
    );
    let resumed = session_json(repo.path(), "s-123");
    assert_eq!(
        resumed["session"]["review_boundary"]["baseline_revision"],
        base
    );
    assert_eq!(resumed["session"]["status"], "active");

    let review = run_ok(
        repo.path(),
        &[
            "review",
            "--since-snapshot",
            "--session-id",
            "s-123",
            "--format",
            "json",
        ],
    );
    let report: Value = serde_json::from_slice(&review.stdout).expect("review JSON");
    let changed: Vec<&str> = report["changed_files"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|file| file["path"].as_str())
        .collect();
    assert!(changed.contains(&"src/new.rs"), "{changed:?}");
    assert!(
        !changed.contains(&"src/lib.rs"),
        "pre-session edit leaked: {changed:?}"
    );

    let finished = run_with_input(
        repo.path(),
        &[
            "snapshot",
            "--transition",
            "finish",
            "--client",
            "cli",
            "--session-id",
            "s-123",
            "--result-stdin",
        ],
        &review.stdout,
    );
    assert!(
        finished.status.success(),
        "{}",
        String::from_utf8_lossy(&finished.stderr)
    );
    let summary = String::from_utf8_lossy(&finished.stdout);
    assert!(summary.contains("Result: available"));
    assert!(!summary.contains("s-123"));
    assert!(!summary.contains(".repopilot/sessions/"));
    let state = session_json(repo.path(), "s-123");
    assert_eq!(state["session"]["status"], "completed");
    assert!(state["session"]["completed_at"].as_str().is_some());
    let result_ref = state["session"]["result_ref"].as_str().unwrap();
    let stored: Value =
        serde_json::from_slice(&fs::read(repo.path().join(result_ref)).expect("stored report"))
            .expect("result JSON");
    assert_eq!(stored, report);

    let repeated_finish = run_ok(
        repo.path(),
        &[
            "snapshot",
            "--transition",
            "finish",
            "--client",
            "cli",
            "--session-id",
            "s-123",
        ],
    );
    assert!(String::from_utf8_lossy(&repeated_finish.stdout).contains("already completed"));
    assert_eq!(
        session_json(repo.path(), "s-123")["session"]["result_ref"],
        result_ref
    );
}

#[test]
fn interrupted_temp_files_are_ignored_and_bad_records_return_recovery_action() {
    let repo = tempdir().expect("repo");
    init_repo(repo.path());
    write_source(repo.path(), "lib", "pub fn live() {}\n");
    commit_all(repo.path(), "initial");
    run_ok(
        repo.path(),
        &["snapshot", "--client", "cli", "--session-id", "s-123"],
    );
    let record = session_record_path(repo.path(), "s-123");
    fs::write(
        record.parent().unwrap().join(".snapshot-interrupted"),
        "{\"partial\"",
    )
    .expect("orphaned temp record");

    run_ok(
        repo.path(),
        &[
            "snapshot",
            "--transition",
            "resume",
            "--client",
            "cli",
            "--session-id",
            "s-123",
        ],
    );
    fs::write(&record, "{").expect("corrupt the record");
    let corrupt = run(
        repo.path(),
        &[
            "snapshot",
            "--transition",
            "resume",
            "--client",
            "cli",
            "--session-id",
            "s-123",
        ],
    );
    assert!(String::from_utf8_lossy(&corrupt.stderr).contains("repair_session_record"));
    let missing = run(
        repo.path(),
        &[
            "snapshot",
            "--transition",
            "resume",
            "--client",
            "cli",
            "--session-id",
            "missing",
        ],
    );
    assert!(String::from_utf8_lossy(&missing.stderr).contains("start_new_session"));
}

#[test]
fn schema_one_snapshot_remains_readable() {
    let repo = tempdir().expect("repo");
    init_repo(repo.path());
    write_source(repo.path(), "lib", "pub fn live() {}\n");
    commit_all(repo.path(), "initial");
    let head = git_output(repo.path(), &["rev-parse", "HEAD"]);
    fs::create_dir_all(repo.path().join(".repopilot")).expect("state directory");
    fs::write(
        repo.path().join(".repopilot/snapshot.json"),
        format!(
            r#"{{"schema_version":1,"head":"{}","dirty":false,"created_at":"2026-01-01T00:00:00Z"}}"#,
            head.trim()
        ),
    )
    .expect("legacy snapshot");

    let review = run_ok(
        repo.path(),
        &["review", "--since-snapshot", "--format", "json"],
    );
    let report: Value = serde_json::from_slice(&review.stdout).expect("legacy review");
    assert!(report["changed_files"].as_array().unwrap().is_empty());
}

fn session_json(root: &Path, session_id: &str) -> Value {
    serde_json::from_slice(&fs::read(session_record_path(root, session_id)).unwrap()).unwrap()
}

fn session_record_path(root: &Path, session_id: &str) -> PathBuf {
    for entry in fs::read_dir(root.join(".repopilot/sessions")).expect("session directory") {
        let path = entry.unwrap().path();
        let value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        if value["session"]["session_id"] == session_id {
            return path;
        }
    }
    panic!("session record not found");
}

fn run_with_input(root: &Path, args: &[&str], input: &[u8]) -> Output {
    let mut child = repopilot()
        .args(args)
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("repopilot starts");
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().expect("repopilot finishes")
}

fn run(root: &Path, args: &[&str]) -> Output {
    repopilot().args(args).current_dir(root).output().unwrap()
}

fn run_ok(root: &Path, args: &[&str]) -> Output {
    let output = run(root, args);
    assert!(
        output.status.success(),
        "args={args:?}\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn repopilot() -> Command {
    Command::new(env!("CARGO_BIN_EXE_repopilot"))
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

fn commit_all(root: &Path, message: &str) {
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", message]);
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
