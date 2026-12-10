use serde_json::Value;
use std::fs;
use std::process::Command;
use tempfile::tempdir;

fn repopilot() -> Command {
    Command::new(env!("CARGO_BIN_EXE_repopilot"))
}

#[test]
fn workspace_scan_does_not_duplicate_package_file_findings() {
    let temp = tempdir().expect("failed to create temp dir");
    let root = temp.path();
    let package_root = root.join("packages/app");
    fs::create_dir_all(package_root.join("src")).expect("failed to create package src");
    fs::write(
        root.join("package.json"),
        r#"{"workspaces":["packages/*"]}"#,
    )
    .expect("failed to write root package.json");
    fs::write(package_root.join("package.json"), r#"{"name":"app"}"#)
        .expect("failed to write package.json");
    fs::write(
        package_root.join("src/user.js"),
        "export const value = 1;\n",
    )
    .expect("failed to write source file");

    let output = repopilot()
        .args([
            "scan",
            ".",
            "--workspace",
            "--format",
            "json",
            "--profile",
            "strict",
        ])
        .current_dir(root)
        .output()
        .expect("failed to run repopilot scan");

    assert!(output.status.success());
    let summary: Value = serde_json::from_slice(&output.stdout).expect("expected JSON output");
    assert_eq!(
        summary["files_analyzed"].as_u64(),
        Some(3),
        "root scan must not count package files a second time"
    );

    let findings = summary["findings"]
        .as_array()
        .expect("findings must be an array");
    let source_findings: Vec<_> = findings
        .iter()
        .filter(|finding| {
            finding["rule_id"] == "testing.source-without-test"
                && finding["evidence"][0]["path"]
                    .as_str()
                    .is_some_and(|path| path.ends_with("packages/app/src/user.js"))
        })
        .collect();

    assert_eq!(
        source_findings.len(),
        1,
        "workspace package source finding must only be emitted once"
    );
    assert_eq!(
        source_findings[0]["workspace_package"].as_str(),
        Some("app")
    );
}

#[test]
fn workspace_report_breaks_down_file_coverage_and_explains_gaps() {
    let temp = tempdir().expect("tempdir");
    let root = temp.path();
    fs::write(
        root.join("package.json"),
        r#"{"workspaces":["packages/*"]}"#,
    )
    .expect("workspace manifest");
    let app = root.join("packages/app");
    fs::create_dir_all(app.join("src")).expect("app source dir");
    fs::create_dir_all(app.join("tests")).expect("app tests dir");
    fs::write(app.join("package.json"), r#"{"name":"app"}"#).expect("app manifest");
    fs::write(app.join("src/user.js"), "export const user = 1;\n").expect("app source");
    fs::write(app.join("tests/user.test.js"), "test('user', () => {});\n")
        .expect("low-signal test");
    fs::write(app.join(".repopilotignore"), "ignored.js\n").expect("ignore rules");
    fs::write(app.join("ignored.js"), "export const ignored = true;\n").expect("ignored source");

    let worker = root.join("packages/worker");
    fs::create_dir_all(worker.join("src")).expect("worker source dir");
    fs::write(worker.join("package.json"), r#"{"name":"worker"}"#).expect("worker manifest");
    fs::write(worker.join("src/broken.py"), "def run(:\n    return 1\n")
        .expect("invalid Python source");
    fs::write(
        worker.join("src/main.ts"),
        "import { missing } from './missing.ts';\nexport const value = missing;\n",
    )
    .expect("unresolved import source");
    fs::write(worker.join("src/notes.data"), "local data\n").expect("unmapped language file");

    let output = repopilot()
        .args([
            "scan",
            ".",
            "--workspace",
            "--format",
            "json",
            "--profile",
            "strict",
        ])
        .current_dir(root)
        .output()
        .expect("workspace scan");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let summary: Value = serde_json::from_slice(&output.stdout).expect("scan JSON");
    let packages = summary["workspace_coverage"]
        .as_array()
        .expect("package coverage");
    let app = packages
        .iter()
        .find(|package| package["name"] == "app")
        .expect("app coverage");
    let worker = packages
        .iter()
        .find(|package| package["name"] == "worker")
        .expect("worker coverage");

    assert_eq!(app["path"], "packages/app");
    assert_eq!(app["files_analyzed"], 2);
    assert_eq!(app["files_skipped"], 1);
    assert_eq!(app["low_signal_skipped"], 1);
    assert_eq!(app["repopilotignore_skipped"], 1);
    let app_javascript = app["languages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|language| language["name"] == "JavaScript")
        .expect("JavaScript coverage");
    assert_eq!(app_javascript["files_analyzed"], 1);
    assert_eq!(app_javascript["files_skipped"], 1);

    assert_eq!(worker["path"], "packages/worker");
    assert_eq!(worker["files_unsupported"], 1);
    let unknown = worker["languages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|language| language["name"] == "Unknown")
        .expect("unsupported language coverage");
    assert_eq!(unknown["files_unsupported"], 1);
    assert!(
        worker["reasons"]
            .as_array()
            .unwrap()
            .iter()
            .any(|reason| { reason["code"] == "scan.parse-failure" && reason["count"] == 1 })
    );
    assert!(worker["reasons"].as_array().unwrap().iter().any(|reason| {
        reason["code"] == "scan.unresolved-local-import"
            && reason["count"].as_u64().is_some_and(|count| count > 0)
    }));
}
