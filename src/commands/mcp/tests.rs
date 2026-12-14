use super::{ServerState, ToolJob, enqueue_tool_job, handle_tools_call, scan, serve};
use repopilot::verification::CancellationToken;
use serde_json::{Value, json};
use std::io::Cursor;
use std::sync::{Arc, Mutex, mpsc};

mod rust_arity;

/// Runs the server over newline-delimited request lines and returns the decoded
/// JSON responses in order.
fn exchange(requests: &[Value]) -> Vec<Value> {
    let input = requests
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n");

    let mut output = Vec::new();
    serve(Cursor::new(input), &mut output).expect("serve over in-memory buffers");

    decode(output)
}

fn initialized_exchange(requests: &[Value]) -> Vec<Value> {
    let mut all = vec![
        json!({
            "jsonrpc": "2.0",
            "id": "initialize",
            "method": "initialize",
            "params": { "protocolVersion": "2025-11-25" }
        }),
        json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        }),
    ];
    all.extend_from_slice(requests);
    let mut responses = exchange(&all);
    responses.remove(0);
    responses
}

fn decode(output: Vec<u8>) -> Vec<Value> {
    String::from_utf8(output)
        .expect("responses are utf-8")
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("each response line is valid json"))
        .collect()
}

#[test]
fn initialize_reports_server_info_and_tools_capability() {
    let responses = exchange(&[
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "protocolVersion": "2025-06-18" }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "initialize",
            "params": { "protocolVersion": "2024-11-05" }
        }),
    ]);

    assert_eq!(responses.len(), 2);
    let result = &responses[0]["result"];
    assert_eq!(result["serverInfo"]["name"], "repopilot");
    assert!(result["capabilities"]["tools"].is_object());
    assert!(result["instructions"].as_str().is_some_and(|text| {
        text.contains("repopilot_review_change")
            && text.contains("behavioral.quiet-fallback-introduced")
            && text.contains("not proof of harm")
    }));
    // Unsupported client versions negotiate to the latest server version.
    assert_eq!(result["protocolVersion"], "2025-11-25");
    assert_eq!(responses[1]["result"]["protocolVersion"], "2024-11-05");
}

#[test]
fn tools_list_advertises_all_tools_with_schemas() {
    let responses = initialized_exchange(&[json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/list"
    })]);

    let tools = responses[0]["result"]["tools"]
        .as_array()
        .expect("tools array");

    let names: Vec<&str> = tools
        .iter()
        .map(|tool| tool["name"].as_str().expect("tool name"))
        .collect();
    assert_eq!(
        names,
        [
            "repopilot_review_change",
            "repopilot_scan",
            "repopilot_context",
            "repopilot_explain_file",
            "repopilot_explain_finding",
            "repopilot_explain_review_signal",
        ]
    );

    // Every advertised tool exposes an object input schema. Static tools stay
    // read-only; review advertises the worst-case effects of explicit checks.
    for tool in tools {
        assert_eq!(
            tool["inputSchema"]["type"], "object",
            "tool {}",
            tool["name"]
        );
        assert!(tool["outputSchema"].is_object());
        if tool["name"] != "repopilot_review_change" {
            assert_eq!(tool["annotations"]["readOnlyHint"], true);
        }
    }

    let review = tools
        .iter()
        .find(|tool| tool["name"] == "repopilot_review_change")
        .expect("review tool");
    assert_eq!(
        review["inputSchema"]["properties"]["verify"]["type"],
        "array"
    );
    assert_eq!(
        review["inputSchema"]["properties"]["verify"]["uniqueItems"],
        true
    );
    assert_eq!(
        review["inputSchema"]["properties"]["intent_path"]["type"],
        "string"
    );
    assert_eq!(
        review["inputSchema"]["properties"]["intent"]["additionalProperties"],
        false
    );
    assert_eq!(review["annotations"]["readOnlyHint"], false);
    assert_eq!(review["annotations"]["destructiveHint"], true);
    assert_eq!(review["annotations"]["idempotentHint"], false);
    assert_eq!(review["annotations"]["openWorldHint"], true);
    let review_description = review["description"]
        .as_str()
        .expect("review tool description");
    assert!(review_description.contains("text block is concise Markdown"));
    assert!(
        review_description.contains("structuredContent contains the machine-readable JSON report")
    );
    assert!(
        review_description.contains(
            "removed named TypeScript/JavaScript export that a resolved local caller still imports"
        ),
        "{review_description}"
    );
    assert!(
        review_description.contains("changed quiet-fallback candidate in parsed JS/TS or Python"),
        "{review_description}"
    );
    assert!(review_description.contains("not proof of harmful behavior"));
    assert!(review_description.contains("configured local checks"));
    assert!(review_description.contains("bounded and redacted"));
    let scan = tools
        .iter()
        .find(|tool| tool["name"] == "repopilot_scan")
        .expect("scan tool");
    let scan_description = scan["description"].as_str().expect("scan description");
    assert!(scan_description.contains("text block is a concise Markdown summary"));
    assert!(scan_description.contains("structuredContent contains the paginated JSON report"));
}

#[test]
fn notifications_receive_no_response() {
    // A notification carries no `id`; the server must stay silent.
    let responses = exchange(&[json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    })]);

    assert!(responses.is_empty());
}

#[test]
fn late_server_response_without_pending_request_is_ignored() {
    let responses = exchange(&[
        json!({
            "jsonrpc": "2.0",
            "id": "repopilot/elicitation/1",
            "result": { "action": "accept", "content": { "approve": true } }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": "repopilot/elicitation/2",
            "error": { "code": -32603, "message": "client failed" }
        }),
    ]);

    assert!(
        responses.is_empty(),
        "a response to an expired server request is not a new client request"
    );
}

#[test]
fn unknown_method_returns_method_not_found() {
    let responses = initialized_exchange(&[json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "does/not/exist"
    })]);

    assert_eq!(responses[0]["error"]["code"], -32601);
}

#[test]
fn unknown_tool_returns_in_band_error_result() {
    let responses = initialized_exchange(&[json!({
        "jsonrpc": "2.0",
        "id": 4,
        "method": "tools/call",
        "params": { "name": "repopilot_nope", "arguments": {} }
    })]);

    // Tool-level failures are reported as a successful response with isError.
    let result = &responses[0]["result"];
    assert_eq!(result["isError"], true);
    assert!(
        result["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("unknown tool")
    );
}

#[test]
fn invalid_tool_arguments_do_not_crash_the_worker() {
    let responses = initialized_exchange(&[
        json!({
            "jsonrpc": "2.0",
            "id": 11,
            "method": "tools/call",
            "params": { "name": "repopilot_review_change", "arguments": [] }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 12,
            "method": "tools/call",
            "params": { "name": "repopilot_review_change", "arguments": "invalid" }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 13,
            "method": "tools/call",
            "params": { "name": "repopilot_nope", "arguments": {} }
        }),
    ]);
    assert_eq!(responses.len(), 3);
    for id in [11, 12] {
        let response = responses
            .iter()
            .find(|response| response["id"] == id)
            .expect("tool response");
        assert_eq!(response["result"]["isError"], true);
        assert!(
            response["result"]["content"][0]["text"]
                .as_str()
                .expect("error text")
                .contains("arguments")
        );
    }
    let last = responses
        .iter()
        .find(|response| response["id"] == 13)
        .expect("worker still handles requests");
    assert!(
        last["result"]["content"][0]["text"]
            .as_str()
            .expect("error text")
            .contains("unknown tool")
    );
}

#[test]
fn malformed_line_returns_parse_error_and_server_continues() {
    let input = "this is not json\n{\"jsonrpc\":\"2.0\",\"id\":9,\"method\":\"ping\"}";
    let mut output = Vec::new();
    serve(Cursor::new(input), &mut output).expect("serve");

    let responses = decode(output);
    assert_eq!(responses.len(), 2);
    assert_eq!(responses[0]["error"]["code"], -32700);
    assert_eq!(responses[1]["id"], 9);
    assert!(responses[1]["result"].is_object());
}

#[test]
fn oversized_request_is_rejected_and_server_continues() {
    let padding = "x".repeat(1_048_577);
    let input = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":8,\"method\":\"ping\",\"params\":{{\"padding\":\"{padding}\"}}}}\n{{\"jsonrpc\":\"2.0\",\"id\":9,\"method\":\"ping\"}}"
    );
    let mut output = Vec::new();
    serve(Cursor::new(input), &mut output).expect("serve");

    let responses = decode(output);
    assert_eq!(responses.len(), 2);
    assert_eq!(responses[0]["error"]["code"], -32600);
    assert!(
        responses[0]["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("request too large"))
    );
    assert_eq!(responses[1]["id"], 9);
    assert!(responses[1]["result"].is_object());
}

#[test]
fn unsupported_jsonrpc_version_returns_invalid_request() {
    let responses = exchange(&[json!({
        "jsonrpc": "1.0",
        "id": 10,
        "method": "ping"
    })]);

    assert_eq!(responses.len(), 1);
    assert_eq!(responses[0]["id"], Value::Null);
    assert_eq!(responses[0]["error"]["code"], -32600);
}

#[test]
fn null_request_id_is_not_treated_as_a_notification() {
    let responses = exchange(&[json!({
        "jsonrpc": "2.0",
        "id": null,
        "method": "ping"
    })]);

    assert_eq!(responses.len(), 1);
    assert_eq!(responses[0]["id"], Value::Null);
    assert!(responses[0]["result"].is_object());
}

#[test]
fn structurally_invalid_request_returns_invalid_request_and_server_continues() {
    let input = concat!(
        "{\"id\":11,\"method\":\"ping\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":12,\"method\":7}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":{},\"method\":\"ping\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":13,\"method\":\"ping\",\"params\":\"bad\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":14,\"method\":\"ping\",\"params\":null}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":15,\"method\":\"ping\"}"
    );
    let mut output = Vec::new();
    serve(Cursor::new(input), &mut output).expect("serve");

    let responses = decode(output);
    assert_eq!(responses.len(), 6);
    assert_eq!(responses[0]["id"], Value::Null);
    assert_eq!(responses[0]["error"]["code"], -32600);
    assert_eq!(responses[1]["id"], Value::Null);
    assert_eq!(responses[1]["error"]["code"], -32600);
    assert_eq!(responses[2]["id"], Value::Null);
    assert_eq!(responses[2]["error"]["code"], -32600);
    assert_eq!(responses[3]["id"], Value::Null);
    assert_eq!(responses[3]["error"]["code"], -32600);
    assert_eq!(responses[4]["id"], Value::Null);
    assert_eq!(responses[4]["error"]["code"], -32600);
    assert_eq!(responses[5]["id"], 15);
    assert!(responses[5]["result"].is_object());
}

#[test]
fn full_tool_queue_returns_busy_without_retaining_the_request() {
    let (sender, _receiver) = mpsc::sync_channel(1);
    sender
        .try_send(tool_job(20))
        .expect("first job fills the queue");
    let registry = Arc::new(Mutex::new(super::RequestRegistry::default()));
    let mut output = Vec::new();
    {
        let writer = Arc::new(Mutex::new(&mut output));
        enqueue_tool_job(&sender, tool_job(21), &registry, &writer)
            .expect("overload is a protocol response");
    }

    let responses = decode(output);
    assert_eq!(responses.len(), 1);
    assert_eq!(responses[0]["id"], 21);
    assert_eq!(responses[0]["error"]["code"], -32000);
    assert_eq!(
        responses[0]["error"]["message"],
        "MCP tool queue is full; retry later"
    );

    let mut registry = registry.lock().expect("registry");
    assert!(
        !registry.cancel("21"),
        "overloaded request remained active in the registry"
    );
}

#[test]
fn duplicate_tool_id_is_rejected_without_replacing_the_active_request() {
    let (sender, receiver) = mpsc::sync_channel(2);
    let registry = Arc::new(Mutex::new(super::RequestRegistry::default()));
    let first = tool_job(30);
    let first_cancellation = first.cancellation.clone();
    let second = tool_job(30);
    let second_cancellation = second.cancellation.clone();
    let mut output = Vec::new();
    {
        let writer = Arc::new(Mutex::new(&mut output));
        enqueue_tool_job(&sender, first, &registry, &writer).expect("first job accepted");
        enqueue_tool_job(&sender, second, &registry, &writer)
            .expect("duplicate rejection is a protocol response");
    }

    let responses = decode(output);
    assert_eq!(responses.len(), 1);
    assert_eq!(responses[0]["id"], 30);
    assert_eq!(responses[0]["error"]["code"], -32600);
    assert_eq!(receiver.try_recv().expect("original job").id, json!(30));
    assert!(receiver.try_recv().is_err(), "duplicate job was queued");
    assert!(registry.lock().expect("registry").cancel("30"));
    assert!(first_cancellation.is_cancelled());
    assert!(!second_cancellation.is_cancelled());
}

fn tool_job(id: i64) -> ToolJob {
    ToolJob {
        id: json!(id),
        params: json!({}),
        progress_token: None,
        cancellation: CancellationToken::new(),
    }
}

#[test]
fn lists_resources_and_prompts() {
    let responses = initialized_exchange(&[
        json!({"jsonrpc":"2.0","id":1,"method":"resources/list"}),
        json!({"jsonrpc":"2.0","id":2,"method":"prompts/list"}),
        json!({
            "jsonrpc":"2.0",
            "id":4,
            "method":"resources/read",
            "params":{"uri":"repopilot://analyses"}
        }),
        json!({
            "jsonrpc":"2.0",
            "id":3,
            "method":"prompts/get",
            "params":{"name":"review-change"}
        }),
    ]);

    assert!(
        responses[0]["result"]["resources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|resource| resource["uri"] == "repopilot://rules")
    );
    assert!(
        responses[0]["result"]["resources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|resource| resource["uri"] == "repopilot://repository-summary")
    );
    assert!(
        responses[0]["result"]["resources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|resource| resource["uri"] == "repopilot://analyses")
    );
    assert_eq!(
        responses[1]["result"]["prompts"].as_array().unwrap().len(),
        2
    );
    assert_eq!(responses[2]["result"]["contents"][0]["text"], "[]");
    assert_eq!(
        responses[3]["result"]["messages"][0]["content"]["type"],
        "text"
    );
}

#[test]
fn context_tool_returns_markdown_brief_matching_its_output_schema() {
    // `serve` roots at the canonicalized CWD (the crate root under `cargo test`),
    // so the relative fixture path resolves and stays within the MCP root.
    let responses = initialized_exchange(&[json!({
        "jsonrpc": "2.0",
        "id": 7,
        "method": "tools/call",
        "params": {
            "name": "repopilot_context",
            "arguments": { "path": "tests/fixtures/projects/ai-context-sample" }
        }
    })]);

    let result = &responses[0]["result"];
    assert_eq!(
        result["isError"],
        json!(false),
        "context call should succeed: {result}"
    );

    // The tool declares `outputSchema: { markdown: string }`. The structured
    // result must match that shape exactly — a single `markdown` string field.
    let structured = result["structuredContent"]
        .as_object()
        .expect("structuredContent is an object");
    assert_eq!(
        structured.keys().collect::<Vec<_>>(),
        vec!["markdown"],
        "structuredContent must be exactly {{ markdown }}: {structured:?}"
    );
    let markdown = structured["markdown"]
        .as_str()
        .expect("markdown is a string");
    assert!(
        markdown.contains("RepoPilot AI Context"),
        "markdown should be the AI context brief: {markdown}"
    );
    assert!(
        markdown.contains("DEBUG = True in Django settings"),
        "brief should surface the sample project's security finding"
    );

    // The text content block mirrors the same brief.
    assert_eq!(result["content"][0]["type"], json!("text"));
    assert_eq!(
        result["content"][0]["text"].as_str(),
        Some(markdown),
        "content text should mirror the structured markdown"
    );
}

#[test]
fn explain_finding_requires_a_session_result() {
    let responses = initialized_exchange(&[json!({
        "jsonrpc": "2.0",
        "id": 8,
        "method": "tools/call",
        "params": {
            "name": "repopilot_explain_finding",
            "arguments": {
                "finding_id": "language.rust.panic-risk:src/lib.rs:1"
            }
        }
    })]);

    let result = &responses[0]["result"];
    assert_eq!(result["isError"], true);
    assert!(
        result["content"][0]["text"]
            .as_str()
            .is_some_and(|message| message.contains("run repopilot_scan first"))
    );
}

#[test]
fn explain_file_uses_readable_text_and_keeps_structured_report() {
    let temp = tempfile::tempdir().expect("tempdir");
    std::fs::create_dir_all(temp.path().join("src")).expect("src");
    std::fs::write(temp.path().join("src/lib.rs"), "pub fn live() {}\n").expect("source");
    let mut state = ServerState {
        root: temp.path().canonicalize().expect("canonical root"),
        initialized: true,
        ..ServerState::default()
    };

    let response = handle_tools_call(
        json!(81),
        &json!({
            "name": "repopilot_explain_file",
            "arguments": {"path": "src/lib.rs"}
        }),
        &mut state,
    );
    let result = response.result.expect("tool result");

    assert!(
        result["content"][0]["text"]
            .as_str()
            .unwrap()
            .starts_with("# RepoPilot file explanation")
    );
    assert_eq!(
        result["structuredContent"]["scope"]["analysis_scope"],
        "single-file"
    );
}

#[test]
fn scan_then_explain_finding_replays_session_finding() {
    let temp = tempfile::tempdir().expect("tempdir");
    let source_path = temp.path().join("src/lib.rs");
    std::fs::create_dir_all(source_path.parent().expect("parent"))
        .expect("create source directory");
    std::fs::write(&source_path, "pub fn dangerous() { panic!(\"boom\"); }\n")
        .expect("write Rust source");

    let scan_report = scan::call(&json!({
        "path": temp.path(),
        "profile": "strict"
    }))
    .expect("scan fixture repository");
    let scan_value: Value = serde_json::from_str(&scan_report).expect("scan report JSON");
    let finding_id = scan_value["findings"]
        .as_array()
        .expect("findings array")
        .iter()
        .find(|finding| {
            finding["rule_id"] == "language.rust.panic-risk"
                && finding["provenance"]["analysis_scope"] == "file"
                && finding["provenance"]["knowledge_decision"].is_object()
        })
        .and_then(|finding| finding["id"].as_str())
        .expect("knowledge-aware Rust panic finding")
        .to_string();

    let mut state = ServerState {
        root: temp.path().canonicalize().expect("canonical root"),
        initialized: true,
        last_scan: Some(scan_report),
        ..ServerState::default()
    };
    let response = handle_tools_call(
        json!(9),
        &json!({
            "name": "repopilot_explain_finding",
            "arguments": {
                "finding_id": finding_id,
                "source": "last-scan"
            }
        }),
        &mut state,
    );
    let result = response.result.expect("MCP result");

    assert_eq!(result["isError"], false, "tool call failed: {result}");
    assert!(
        result["content"][0]["text"]
            .as_str()
            .unwrap()
            .starts_with("# RepoPilot finding explanation")
    );
    assert!(
        result["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("## Rule decision")
    );
    assert!(
        result["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("**Why it was reported:**")
    );
    assert_eq!(result["structuredContent"]["source_report"], "last-scan");
    assert_eq!(result["structuredContent"]["replay"]["status"], "matched");
    assert!(
        result["structuredContent"]["explanation"]["decision"]["trace"]
            .as_array()
            .is_some_and(|trace| !trace.is_empty())
    );
}

#[test]
fn scan_paginates_and_handle_is_accepted_by_explain_and_context() {
    let temp = tempfile::tempdir().expect("tempdir");
    let source_path = temp.path().join("src/lib.rs");
    std::fs::create_dir_all(source_path.parent().expect("parent")).expect("create src");
    std::fs::write(&source_path, "pub fn dangerous() { panic!(\"boom\"); }\n")
        .expect("write source");
    let mut state = ServerState {
        root: temp.path().canonicalize().expect("canonical root"),
        initialized: true,
        ..ServerState::default()
    };

    let scan_response = handle_tools_call(
        json!(10),
        &json!({
            "name": "repopilot_scan",
            "arguments": { "path": ".", "profile": "strict", "offset": 0, "limit": 1 }
        }),
        &mut state,
    );
    let scan_result = scan_response.result.expect("scan result");
    assert_eq!(scan_result["isError"], false, "scan failed: {scan_result}");
    assert!(scan_result["workspaceRevision"].is_string());
    assert_eq!(scan_result["pagination"]["offset"], 0);
    assert_eq!(scan_result["pagination"]["limit"], 1);
    let display = scan_result["content"][0]["text"]
        .as_str()
        .expect("human-readable text");
    assert!(display.starts_with("# RepoPilot scan report"));
    assert!(display.contains("**Page:** findings 1–1 of"));
    let handle = scan_result["analysisHandle"]
        .as_str()
        .expect("analysis handle")
        .to_string();
    let finding_id = scan_result["structuredContent"]["findings"][0]["id"]
        .as_str()
        .expect("finding id")
        .to_string();

    let explain_response = handle_tools_call(
        json!(11),
        &json!({
            "name": "repopilot_explain_finding",
            "arguments": { "analysis_handle": handle, "finding_id": finding_id }
        }),
        &mut state,
    );
    let explain_result = explain_response.result.expect("explain result");
    assert_eq!(
        explain_result["isError"], false,
        "explain failed: {explain_result}"
    );
    assert_eq!(
        explain_result["structuredContent"]["replay"]["status"],
        "matched"
    );

    let context_response = handle_tools_call(
        json!(12),
        &json!({
            "name": "repopilot_context",
            "arguments": { "path": ".", "analysis_handle": handle, "budget": 256 }
        }),
        &mut state,
    );
    assert_eq!(
        context_response.result.expect("context result")["isError"],
        false
    );
}

#[test]
fn review_handle_returns_finding_and_signal_pages_from_stored_report() {
    let temp = tempfile::tempdir().expect("tempdir");
    let mut state = ServerState {
        root: temp.path().canonicalize().expect("canonical root"),
        initialized: true,
        ..ServerState::default()
    };
    let revision = repopilot::scan::session::WorkspaceRevision::capture(&state.root)
        .id()
        .to_string();
    let report = json!({
        "findings": [{"id": "finding-1"}, {"id": "finding-2"}],
        "tiered_signals": {
            "definitely": [{"signal_id": "signal-1"}, {"signal_id": "signal-2"}],
            "maybe": [{"signal_id": "signal-3"}],
            "noise": []
        }
    })
    .to_string();
    let handle = state.analyses.publish(
        super::analysis_store::AnalysisKind::Review,
        report,
        &revision,
    );

    let response = handle_tools_call(
        json!(30),
        &json!({
            "name": "repopilot_review_change",
            "arguments": {
                "analysis_handle": handle,
                "offset": 1,
                "limit": 1,
                "signal_offset": 1,
                "signal_limit": 1
            }
        }),
        &mut state,
    );
    let result = response.result.expect("review result");
    assert_eq!(result["isError"], false, "review failed: {result}");
    assert_eq!(result["analysisHandle"], handle);
    assert_eq!(
        result["structuredContent"]["findings"][0]["id"],
        "finding-2"
    );
    assert_eq!(
        result["structuredContent"]["tiered_signals"]["definitely"],
        json!([{"signal_id": "signal-2"}])
    );
    assert_eq!(
        result["structuredContent"]["tiered_signals"]["maybe"],
        json!([])
    );
    assert_eq!(result["pagination"]["total"], 2);
    assert_eq!(result["pagination"]["signals"]["total"], 3);
    assert_eq!(result["pagination"]["signals"]["next_offset"], 2);
}

fn removed_export_review_report() -> String {
    json!({
        "tiered_signals": {
            "definitely": [{
                "signal_id": "signal-1",
                "kind": "behavioral.removed-export-still-imported",
                "family": "behavioral",
                "path": "src/caller.ts",
                "target_path": "src/api.ts",
                "headline": "removed export is still imported",
                "detail": "Removed value export 'loadUser' from src/api.ts remains imported by src/caller.ts.",
                "gate_eligible": true,
                "suppressed": false,
                "provenance": {
                    "detector": "behavioral.removed-export-still-imported",
                    "signal_source": "ast",
                    "analysis_scope": "git-diff"
                },
                "verification_plan": { "steps": ["Restore the export or update the caller."] }
            }],
            "maybe": [],
            "noise": []
        },
        "impact_paths": {
            "files": [{ "path": "src/api.ts", "direct_dependents": ["src/caller.ts"] }]
        }
    })
    .to_string()
}

fn assert_removed_export_explanation(result: &Value) {
    assert_eq!(result["structuredContent"]["status"], "explained");
    assert_eq!(result["structuredContent"]["gate"]["eligible"], true);
    assert_eq!(result["structuredContent"]["impact"]["path"], "src/api.ts");
    assert_eq!(
        result["structuredContent"]["impact"]["direct_dependents"][0],
        "src/caller.ts"
    );
    assert_eq!(
        result["structuredContent"]["why_it_matters"],
        "removed export is still imported. The caller imports a named symbol that the changed module no longer exports, which can break that import contract. This is static Git-diff evidence; RepoPilot does not execute the compiler or claim full module-resolution parity."
    );
    assert_eq!(
        result["structuredContent"]["signal"]["provenance"]["detector"],
        "behavioral.removed-export-still-imported"
    );
    assert!(
        result["structuredContent"]["limitations"]
            .as_array()
            .is_some_and(|items| !items.is_empty())
    );
}

#[test]
fn review_signal_tool_explains_the_latest_stored_signal() {
    let temp = tempfile::tempdir().expect("tempdir");
    let mut state = ServerState {
        root: temp.path().canonicalize().expect("canonical root"),
        initialized: true,
        last_review: Some(removed_export_review_report()),
        ..ServerState::default()
    };

    let response = handle_tools_call(
        json!(20),
        &json!({
            "name": "repopilot_explain_review_signal",
            "arguments": { "signal_id": "signal-1" }
        }),
        &mut state,
    );
    let result = response.result.expect("tool result");
    assert_eq!(result["isError"], false, "tool call failed: {result}");
    assert!(
        result["content"][0]["text"]
            .as_str()
            .unwrap()
            .starts_with("# RepoPilot review signal")
    );
    assert!(
        result["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("**Direct dependents:** `src/caller.ts`")
    );
    assert!(
        result["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("## How to verify")
    );
    assert_removed_export_explanation(&result);
}

#[test]
fn stale_analysis_handle_is_rejected_with_both_revisions() {
    let temp = tempfile::tempdir().expect("tempdir");
    std::fs::write(temp.path().join("lib.rs"), "pub fn before() {}\n").expect("source");
    let mut state = ServerState {
        root: temp.path().canonicalize().expect("canonical root"),
        initialized: true,
        ..ServerState::default()
    };
    let scan = handle_tools_call(
        json!(13),
        &json!({ "name": "repopilot_scan", "arguments": { "path": "." } }),
        &mut state,
    )
    .result
    .expect("scan result");
    let handle = scan["analysisHandle"].as_str().expect("handle");

    std::fs::write(temp.path().join("lib.rs"), "pub fn after() {}\n").expect("edit");
    let response = handle_tools_call(
        json!(14),
        &json!({
            "name": "repopilot_context",
            "arguments": { "path": ".", "analysis_handle": handle }
        }),
        &mut state,
    );
    let result = response.result.expect("context result");
    assert_eq!(result["isError"], true);
    let message = result["content"][0]["text"].as_str().expect("message");
    assert!(message.contains("belongs to workspace revision"));
    assert!(message.contains("current revision is"));
    assert!(result["workspaceRevision"].is_string());
}

#[test]
fn oversized_tool_result_is_replaced_by_a_bounded_error() {
    let result = super::tool_result(
        scan::TOOL_NAME,
        Ok(json!({ "findings": [], "payload": "x".repeat(4096) }).to_string()),
        super::publication::ToolResultMetadata {
            workspace_revision: "revision-1",
            analysis_handle: Some("scan-handle"),
            pagination: None,
            max_response_bytes: 1024,
            structured_content: None,
            display_text: None,
        },
    );

    assert_eq!(result["isError"], true);
    assert_eq!(result["responseTruncated"], true);
    assert!(serde_json::to_vec(&result).expect("serialize").len() <= 1024);
}

#[test]
fn oversized_analysis_is_not_published() {
    let temp = tempfile::tempdir().expect("temp dir");
    std::fs::write(
        temp.path().join("lib.rs"),
        "pub fn value() -> usize { 1 }\n",
    )
    .expect("source");
    let mut state = ServerState {
        root: temp.path().canonicalize().expect("canonical root"),
        initialized: true,
        max_response_bytes: 1024,
        ..ServerState::default()
    };

    let response = handle_tools_call(
        json!(30),
        &json!({
            "name": scan::TOOL_NAME,
            "arguments": { "path": ".", "detail": "full" }
        }),
        &mut state,
    );
    let result = response.result.expect("tool result");

    assert_eq!(result["isError"], true);
    assert_eq!(result["responseTruncated"], true);
    assert!(result.get("analysisHandle").is_none());
    assert!(state.analyses.summaries().is_empty());
    assert!(state.last_scan.is_none());
}

#[test]
fn pagination_error_does_not_publish_analysis() {
    let temp = tempfile::tempdir().expect("temp dir");
    std::fs::write(
        temp.path().join("lib.rs"),
        "pub fn value() -> usize { 1 }\n",
    )
    .expect("source");
    let mut state = ServerState {
        root: temp.path().canonicalize().expect("canonical root"),
        initialized: true,
        ..ServerState::default()
    };

    let response = handle_tools_call(
        json!(31),
        &json!({
            "name": scan::TOOL_NAME,
            "arguments": { "path": ".", "limit": 0 }
        }),
        &mut state,
    );
    let result = response.result.expect("tool result");

    assert_eq!(result["isError"], true);
    assert!(result.get("analysisHandle").is_none());
    assert!(state.analyses.summaries().is_empty());
    assert!(state.last_scan.is_none());
}
