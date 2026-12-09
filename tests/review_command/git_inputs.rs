use super::{commit_all, git, git_output, init_repo, repopilot, run_review_json};
use serde_json::Value;
use std::fs;
use tempfile::tempdir;

const TEST_WITH_ASSERTIONS: &str = "import { expect, test } from 'vitest';

test('adds items to a cart', () => {
    const cart = [2, 3];
    const total = cart.reduce((x, y) => x + y, 0);
    expect(total).toBe(5);
    expect(cart).toHaveLength(2);
});
";
const REMOVE_ASSERTION: &str = "    expect(cart).toHaveLength(2);\n";

#[test]
fn spaced_paths_preserve_the_finding_gate_and_neighboring_files() {
    let repo = tempdir().unwrap();
    let root = repo.path();
    init_repo(root);
    let first = root.join("alpha.ts");
    let spaced = root.join("notes draft.ts");
    fs::write(&first, "export const a = 1;\n").unwrap();
    fs::write(&spaced, "export const b = 1;\n").unwrap();
    commit_all(root, "base");

    fs::write(&spaced, "export const b = 2; // FIXME temporary value\n").unwrap();
    let output = repopilot()
        .args([
            "review",
            ".",
            "--profile",
            "strict",
            "--fail-on",
            "low",
            "--format",
            "json",
        ])
        .current_dir(root)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["changed_files"][0]["path"], "notes draft.ts");
    assert_eq!(report["decision"]["gates"]["ci"], "failed");

    fs::write(&first, "export const a = 2;\n").unwrap();
    fs::remove_file(&spaced).unwrap();
    let report = run_review_json(root, &["review", ".", "--format", "json"]);
    assert_eq!(report["changed_files"].as_array().unwrap().len(), 2);
    assert_eq!(report["changed_files"][0]["path"], "alpha.ts");
    assert_eq!(report["changed_files"][0]["status"], "modified");
    assert_eq!(report["changed_files"][1]["path"], "notes draft.ts");
    assert_eq!(report["changed_files"][1]["status"], "deleted");
}

#[test]
fn review_paths_ignore_prefix_settings_and_keep_unquoted_unicode() {
    let repo = tempdir().unwrap();
    let root = repo.path();
    init_repo(root);
    git(root, &["config", "core.quotePath", "false"]);
    fs::create_dir(root.join("a")).unwrap();
    let source = root.join("a/звіт draft.ts");
    fs::write(&source, "export const b = 1;\n").unwrap();
    commit_all(root, "base");
    fs::write(&source, "export const b = 2;\n").unwrap();

    for setting in ["diff.noprefix", "diff.mnemonicPrefix"] {
        git(root, &["config", setting, "true"]);
        let report = run_review_json(root, &["review", ".", "--format", "json"]);
        assert_eq!(
            report["changed_files"][0]["path"], "a/звіт draft.ts",
            "{setting}"
        );
        git(root, &["config", "--unset", setting]);
    }
}

#[test]
fn rename_keeps_comparing_the_original_test() {
    let repo = tempdir().unwrap();
    let root = repo.path();
    init_repo(root);
    fs::write(root.join("cart test.test.ts"), TEST_WITH_ASSERTIONS).unwrap();
    commit_all(root, "base");
    git(
        root,
        &["mv", "--", "cart test.test.ts", "basket test.test.ts"],
    );
    let report = run_review_json(root, &["review", ".", "--format", "json"]);
    assert!(!has_removed_assertions(&report));

    fs::write(
        root.join("basket test.test.ts"),
        TEST_WITH_ASSERTIONS.replace(REMOVE_ASSERTION, ""),
    )
    .unwrap();
    let report = run_review_json(root, &["review", ".", "--format", "json"]);
    assert_eq!(report["changed_files"][0]["status"], "renamed");
    assert!(has_removed_assertions(&report), "{report}");
}

#[test]
fn ref_range_uses_merge_base_and_the_requested_head() {
    let repo = tempdir().unwrap();
    let root = repo.path();
    init_repo(root);
    let source = root.join("cart.test.ts");
    fs::write(&source, TEST_WITH_ASSERTIONS).unwrap();
    commit_all(root, "fork");
    let fork = git_output(root, &["rev-parse", "HEAD"]);
    git(root, &["branch", "upstream"]);
    fs::write(&source, TEST_WITH_ASSERTIONS.replace(REMOVE_ASSERTION, "")).unwrap();
    fs::write(
        root.join("feature.ts"),
        "export const a = 1; // FIXME temporary value\n",
    )
    .unwrap();
    commit_all(root, "feature");
    let head = git_output(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "upstream"]);
    fs::write(&source, TEST_WITH_ASSERTIONS.replace(REMOVE_ASSERTION, "")).unwrap();
    fs::write(root.join("notes.txt"), "upstream only").unwrap();
    commit_all(root, "upstream");

    for scope in ["changed", "full"] {
        let report = run_review_json(
            root,
            &[
                "review",
                ".",
                "--base",
                "upstream",
                "--head",
                head.trim(),
                "--format",
                "json",
                "--profile",
                "strict",
                "--scope",
                scope,
            ],
        );
        assert!(has_removed_assertions(&report), "{report}");
        assert_eq!(report["evidence"]["provenance"]["base_commit"], fork.trim());
        assert_eq!(report["evidence"]["provenance"]["head_commit"], head.trim());
        assert!(
            report["findings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|finding| {
                    finding["rule_id"] == "code-marker.fixme" && finding["in_diff"] == true
                }),
            "{report}"
        );
        assert!(
            !report.to_string().contains("repopilot-review-"),
            "temporary review checkout leaked into report: {report}"
        );
    }
    assert!(!root.join("feature.ts").exists());
    assert_eq!(
        git_output(root, &["branch", "--show-current"]).trim(),
        "upstream"
    );
}

fn has_removed_assertions(report: &Value) -> bool {
    report["tiered_signals"]["maybe"]
        .as_array()
        .unwrap()
        .iter()
        .any(|signal| signal["kind"] == "integrity.assertions-removed")
}
