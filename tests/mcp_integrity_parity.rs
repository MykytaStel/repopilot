//! MCP and CLI projections of the same review agree on integrity signals:
//! `repopilot_review_change` returns the same verdict, reasons, and
//! integrity signals (id, kind, tier, path, line, detail) as
//! `review --format json`, so an agent sees exactly what CI sees.

use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const BEFORE: &str = r#"describe("cart", () => {
  it("sums line items", () => {
    expect(total([2, 3])).toBe(5);
    expect(total([])).toBe(0);
  });
  it("applies the discount", () => {
    expect(total([10], 0.1)).toBe(9);
  });
  it("rejects negative quantities", () => {
    expect(() => total([-1])).toThrow();
  });
  it("returns a summary", () => {
    expect(summary()).toEqual({ total: 5, count: 2 });
  });
});
"#;

#[test]
fn mcp_review_returns_the_integrity_signals_the_cli_reports() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    fs::create_dir_all(root.join("src")).expect("src dir");
    let path = "src/cart totals.test.ts";
    fs::write(root.join(path), BEFORE).expect("seed test");
    for args in [
        &["init", "-q"][..],
        &["config", "user.email", "test@example.com"],
        &["config", "user.name", "Test"],
        &["add", "."],
        &["commit", "-qm", "initial"],
    ] {
        assert!(
            Command::new("git")
                .args(args)
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
    }
    let weakened = BEFORE
        .replace("it(\"applies", "it.only(\"applies")
        .replace("it(\"rejects", "it.skip(\"rejects")
        .replace("    expect(total([])).toBe(0);\n", "")
        .replace(
            "toEqual({ total: 5, count: 2 })",
            "toEqual(expect.objectContaining({ total: 5 }))",
        );
    fs::write(root.join(path), weakened).expect("weaken");

    let cli = Command::new(env!("CARGO_BIN_EXE_repopilot"))
        .args(["review", ".", "--format", "json"])
        .current_dir(root)
        .output()
        .expect("run review");
    let cli: Value = serde_json::from_slice(&cli.stdout).expect("cli json");
    let mcp = mcp_review(root);
    assert_eq!(mcp["changed_files"], cli["changed_files"]);
    assert_eq!(mcp["changed_files"][0]["path"], path);

    let cli_signals = integrity_signals(&cli);
    assert_eq!(
        cli_signals
            .iter()
            .map(|signal| signal["kind"].as_str().unwrap_or_default())
            .collect::<Vec<_>>(),
        vec![
            "integrity.test-focused",
            "integrity.assertions-removed",
            "integrity.test-skipped",
            "integrity.assertions-weakened"
        ]
    );
    assert_eq!(integrity_signals(&mcp), cli_signals);
    assert_eq!(
        mcp["change_proof"]["verdict"],
        cli["change_proof"]["verdict"]
    );
    assert_eq!(cli["change_proof"]["verdict"], "REVIEW");
    assert_eq!(reason_codes(&mcp), reason_codes(&cli));
    assert_eq!(
        mcp["workflow_summary"]["decision"]["verdict"],
        cli["decision"]["verdict"]
    );
    assert_eq!(
        mcp["workflow_summary"]["next_action"],
        cli["decision"]["next_action"]
    );
    assert_eq!(
        mcp["workflow_summary"]["coverage"]["scope"],
        mcp["evidence"]["scope"]
    );
    assert_eq!(
        mcp["workflow_summary"]["coverage"]["status"],
        mcp["evidence"]["coverage_status"]
    );
    assert_eq!(
        mcp["workflow_summary"]["provenance"]["canonical_projection_hash"],
        mcp["evidence"]["provenance"]["canonical_projection_hash"]
    );
    let full = mcp_review_with_detail(root, "full");
    assert_eq!(
        full["workflow_summary"]["decision"]["verdict"],
        full["decision"]["verdict"]
    );
    for field in [
        "decision",
        "coverage",
        "provenance",
        "sources",
        "next_action",
    ] {
        assert_eq!(
            full["workflow_summary"][field], mcp["workflow_summary"][field],
            "compact and full summaries disagree on {field}"
        );
    }
}

#[test]
fn mcp_review_attributes_a_changed_imported_matcher_to_an_unchanged_test() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    fs::create_dir_all(root.join("src")).expect("src dir");
    fs::create_dir_all(root.join("tests")).expect("tests dir");
    fs::write(
        root.join("src/test-helpers.ts"),
        "export function expectInvoice(invoice: unknown) {\n  expect(invoice).toEqual({ id: 1, total: 20 });\n}\n",
    )
    .expect("seed helper");
    fs::write(
        root.join("tests/cart.test.ts"),
        "import { expectInvoice as checkInvoice } from \"../src/test-helpers\";\nit(\"returns an invoice\", () => {\n  checkInvoice(invoice());\n});\n",
    )
    .expect("seed test");
    for args in [
        &["init", "-q"][..],
        &["config", "user.email", "test@example.com"],
        &["config", "user.name", "Test"],
        &["add", "."],
        &["commit", "-qm", "initial"],
    ] {
        assert!(
            Command::new("git")
                .args(args)
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
    }
    fs::write(
        root.join("src/test-helpers.ts"),
        "export function expectInvoice(invoice: unknown) {\n  expect(invoice).toMatchObject({ id: 1 });\n}\n",
    )
    .expect("weaken helper matcher");

    let cli = Command::new(env!("CARGO_BIN_EXE_repopilot"))
        .args(["review", ".", "--format", "json"])
        .current_dir(root)
        .output()
        .expect("run review");
    assert!(
        cli.status.success(),
        "{}",
        String::from_utf8_lossy(&cli.stderr)
    );
    let cli: Value = serde_json::from_slice(&cli.stdout).expect("cli json");
    let mcp = mcp_review(root);
    let cli_signals = integrity_signals(&cli);

    assert_eq!(
        cli_signals.len(),
        1,
        "signals: {cli_signals:?}; graph: {}; changed files: {}",
        cli["context_graph_summary"],
        cli["changed_files"]
    );
    assert_eq!(cli_signals[0]["kind"], "integrity.assertions-weakened");
    assert_eq!(cli_signals[0]["path"], "tests/cart.test.ts");
    assert_eq!(integrity_signals(&mcp), cli_signals);
    assert_eq!(
        mcp["change_proof"]["verdict"],
        cli["change_proof"]["verdict"]
    );
}

/// Integrity signals across tiers, reduced to the fields both projections share.
fn integrity_signals(report: &Value) -> Vec<Value> {
    ["definitely", "maybe", "noise"]
        .iter()
        .flat_map(|tier| {
            report["tiered_signals"][tier]
                .as_array()
                .cloned()
                .unwrap_or_default()
        })
        .filter(|signal| signal["family"] == "integrity")
        .map(|signal| {
            let mut kept = serde_json::Map::new();
            for field in [
                "signal_id",
                "kind",
                "tier",
                "path",
                "line",
                "detail",
                "headline",
            ] {
                kept.insert(field.to_string(), signal[field].clone());
            }
            Value::Object(kept)
        })
        .collect()
}

fn reason_codes(report: &Value) -> Vec<Value> {
    report["change_proof"]["reasons"]
        .as_array()
        .map(|reasons| {
            reasons
                .iter()
                .map(|reason| reason["code"].clone())
                .collect()
        })
        .unwrap_or_default()
}

fn mcp_review(root: &Path) -> Value {
    mcp_review_with_detail(root, "compact")
}

fn mcp_review_with_detail(root: &Path, detail: &str) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_repopilot"))
        .arg("mcp")
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn mcp");
    {
        let mut stdin = child.stdin.take().expect("stdin");
        for request in [
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#,
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        ] {
            writeln!(stdin, "{request}").expect("write request");
        }
        let request = json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": "repopilot_review_change",
                "arguments": {"path": ".", "detail": detail}
            }
        });
        writeln!(stdin, "{request}").expect("write review request");
    }
    let output = child.wait_with_output().expect("wait for mcp");
    let response = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|message| message["id"] == 2)
        .expect("tool response");
    assert!(
        response["result"]["content"][0]["text"]
            .as_str()
            .expect("text content")
            .starts_with("# RepoPilot change review")
    );
    let display = response["result"]["content"][0]["text"]
        .as_str()
        .expect("text content");
    assert!(display.contains("**Provenance:** RepoPilot "), "{display}");
    response["result"]["structuredContent"].clone()
}
