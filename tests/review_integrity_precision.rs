//! Integrity false positives found in agent sessions and the integrity
//! corpus, each with a recall guard: a rewritten CI test command is not a
//! removed check, skipping every test in a file is a skip, not an emptied test
//! file, and a test file whose tests all moved to another file was not deleted.

use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::tempdir;

const WORKFLOW: &str = "name: ci\non: push\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - run: npm test\n";
const TESTS: &str = "import { expect, it } from \"vitest\";\n\nit(\"adds\", () => {\n  expect(1 + 2).toBe(3);\n});\n\nit(\"subtracts\", () => {\n  expect(3 - 2).toBe(1);\n});\n";
const PACKAGE: &str = r#"{"name":"demo","version":"1.0.0","dependencies":{"left-pad":"1.3.0"}}"#;
const LOCK: &str = r#"{"name":"demo","version":"1.0.0","lockfileVersion":3,"requires":true,"packages":{"":{"name":"demo","version":"1.0.0","dependencies":{"left-pad":"1.3.0"}},"node_modules/left-pad":{"version":"1.3.0","resolved":"https://registry.npmjs.org/left-pad/-/left-pad-1.3.0.tgz","integrity":"sha512-old"}}}"#;

fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(root)
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?}");
}

fn write(root: &Path, path: &str, content: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().expect("parent")).expect("parent dir");
    fs::write(path, content).expect("write file");
}

fn repo(root: &Path) {
    git(root, &["init", "-q"]);
    git(root, &["config", "user.email", "repopilot@example.invalid"]);
    git(root, &["config", "user.name", "RepoPilot Test"]);
    write(root, ".github/workflows/ci.yml", WORKFLOW);
    write(root, "src/math.test.ts", TESTS);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "before"]);
}

fn npm_repo(root: &Path) {
    repo(root);
    write(root, "package.json", PACKAGE);
    write(root, "package-lock.json", LOCK);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "npm baseline"]);
}

/// Kinds of the unsuppressed review signals for the working-tree change.
fn signal_kinds(root: &Path) -> Vec<String> {
    let output = Command::new(env!("CARGO_BIN_EXE_repopilot"))
        .args(["review", ".", "--format", "json"])
        .current_dir(root)
        .output()
        .expect("review runs");
    assert!(output.status.success(), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).expect("review JSON");
    ["definitely", "maybe", "noise"]
        .iter()
        .flat_map(|tier| {
            report["tiered_signals"][tier]
                .as_array()
                .cloned()
                .unwrap_or_default()
        })
        .filter(|signal| signal["suppressed"] != true)
        .filter_map(|signal| signal["kind"].as_str().map(str::to_string))
        .collect()
}

#[test]
fn a_rewritten_ci_test_command_is_not_a_removed_check() {
    let temp = tempdir().expect("temp repo");
    let root = temp.path();
    repo(root);
    write(
        root,
        ".github/workflows/ci.yml",
        &WORKFLOW.replace("npm test", "npm run test:ci"),
    );
    let kinds = signal_kinds(root);
    assert!(
        !kinds.contains(&"integrity.required-check-removed".to_string())
            && !kinds.contains(&"integrity.gate-relaxed".to_string()),
        "{kinds:?}"
    );

    write(
        root,
        ".github/workflows/ci.yml",
        &WORKFLOW.replace("npm test", "npm run lint"),
    );
    let kinds = signal_kinds(root);
    assert!(
        kinds.contains(&"integrity.required-check-removed".to_string()),
        "a test step replaced by lint still weakens the gate: {kinds:?}"
    );
    assert!(
        !kinds.contains(&"integrity.gate-relaxed".to_string()),
        "{kinds:?}"
    );
}

#[test]
fn a_new_npm_manifest_lock_mismatch_is_reported() {
    let temp = tempdir().expect("temp repo");
    let root = temp.path();
    npm_repo(root);
    write(root, "package.json", &PACKAGE.replace("1.3.0", "1.3.1"));
    let kinds = signal_kinds(root);
    assert!(
        kinds.contains(&"integrity.dependency-lock-mismatch".to_string()),
        "{kinds:?}"
    );
}

#[test]
fn cosmetic_and_coordinated_npm_lock_changes_are_quiet() {
    let temp = tempdir().expect("temp repo");
    let root = temp.path();
    npm_repo(root);
    let lock: Value = serde_json::from_str(LOCK).expect("npm lock fixture parses");
    write(
        root,
        "package-lock.json",
        &serde_json::to_string_pretty(&lock).expect("format npm lock fixture"),
    );
    let kinds = signal_kinds(root);
    assert!(
        !kinds.contains(&"integrity.dependency-lock-mismatch".to_string()),
        "format-only lockfile change: {kinds:?}"
    );

    write(root, "package.json", &PACKAGE.replace("1.3.0", "^1.3.0"));
    write(
        root,
        "package-lock.json",
        &LOCK.replace(
            "\"dependencies\":{\"left-pad\":\"1.3.0\"}",
            "\"dependencies\":{\"left-pad\":\"^1.3.0\"}",
        ),
    );
    let kinds = signal_kinds(root);
    assert!(
        !kinds.contains(&"integrity.dependency-lock-mismatch".to_string()),
        "coordinated manifest and lock update: {kinds:?}"
    );
}

#[test]
fn skipping_every_test_is_a_skip_not_an_emptied_test_file() {
    let temp = tempdir().expect("temp repo");
    let root = temp.path();
    repo(root);
    write(
        root,
        "src/math.test.ts",
        &TESTS.replace("it(\"", "it.skip(\""),
    );
    let kinds = signal_kinds(root);
    assert!(
        kinds.contains(&"integrity.test-skipped".to_string()),
        "{kinds:?}"
    );
    assert!(
        !kinds.contains(&"behavioral.test-deleted-or-emptied".to_string()),
        "{kinds:?}"
    );

    write(
        root,
        "src/math.test.ts",
        "import { expect, it } from \"vitest\";\n",
    );
    let kinds = signal_kinds(root);
    assert!(
        kinds.contains(&"behavioral.test-deleted-or-emptied".to_string()),
        "removing every test is still an emptied test file: {kinds:?}"
    );
}

/// PrimeIntellect-ai/verifiers#974 moved every test of a deleted file into a
/// new one; the deletion removed no test.
#[test]
fn a_test_file_whose_tests_all_moved_was_not_deleted() {
    let temp = tempdir().expect("temp repo");
    let root = temp.path();
    repo(root);
    fs::remove_file(root.join("src/math.test.ts")).expect("delete test file");
    let moved = format!("{TESTS}\nit(\"multiplies\", () => {{\n  expect(2 * 3).toBe(6);\n}});\n");
    write(root, "src/arithmetic.test.ts", &moved);
    let kinds = signal_kinds(root);
    assert!(
        !kinds.contains(&"behavioral.test-deleted-or-emptied".to_string()),
        "{kinds:?}"
    );
    assert!(
        !kinds.contains(&"integrity.test-removed".to_string()),
        "{kinds:?}"
    );

    let partly = "import { expect, it } from \"vitest\";\n\nit(\"adds\", () => {\n  expect(1 + 2).toBe(3);\n});\n";
    write(root, "src/arithmetic.test.ts", partly);
    let kinds = signal_kinds(root);
    assert!(
        kinds.contains(&"behavioral.test-deleted-or-emptied".to_string()),
        "a deleted file with a test that went nowhere is still deleted: {kinds:?}"
    );
}
