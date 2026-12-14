use super::analysis_store::{AnalysisKind, AnalysisRecord};
use super::publication::{ToolResultMetadata, prepare_tool_result, tool_result};
use super::tool_paths::resolve_tool_paths;
use super::{
    ServerState, context, explain_file, explain_finding, explain_review_signal, review_change, scan,
};
use crate::commands::mcp::jsonrpc::Response;
use crate::commands::review_verification::{ReviewVerificationEvent, VerificationApproval};
use repopilot::scan::session::WorkspaceRevision;
use repopilot::verification::{CancellationToken, ValidatedCheck};
use serde_json::{Value, json};

pub(super) fn handle_tools_call(id: Value, params: &Value, state: &mut ServerState) -> Response {
    handle_tools_call_with_context(id, params, state, &CancellationToken::new(), &mut |_| {})
}

pub(super) fn handle_tools_call_with_context(
    id: Value,
    params: &Value,
    state: &mut ServerState,
    cancellation: &CancellationToken,
    observer: &mut dyn FnMut(ReviewVerificationEvent),
) -> Response {
    let mut approve = |_check: &ValidatedCheck| VerificationApproval::Skip {
        limitation: "client does not support approval".to_string(),
        stop_following: false,
    };
    handle_tools_call_with_approval(id, params, state, cancellation, observer, &mut approve)
}

pub(super) fn handle_tools_call_with_approval(
    id: Value,
    params: &Value,
    state: &mut ServerState,
    cancellation: &CancellationToken,
    observer: &mut dyn FnMut(ReviewVerificationEvent),
    approve: &mut dyn FnMut(&ValidatedCheck) -> VerificationApproval,
) -> Response {
    let call = match resolve_call(id.clone(), params, state) {
        Ok(call) => call,
        Err(response) => return response,
    };
    let outcome = match dispatch_call(&call, state, cancellation, observer, approve, &id) {
        Ok(outcome) => outcome,
        Err(response) => return response,
    };
    let workspace_revision = match current_revision(&call, state, &id) {
        Ok(revision) => revision,
        Err(response) => return response,
    };
    publish_call(id, call, outcome, workspace_revision, state, cancellation)
}

struct ResolvedToolCall {
    name: String,
    arguments: Value,
    referenced: Option<AnalysisRecord>,
    starting_revision: String,
}

fn resolve_call(
    id: Value,
    params: &Value,
    state: &mut ServerState,
) -> Result<ResolvedToolCall, Response> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let mut arguments = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let current_revision = WorkspaceRevision::capture(&state.root).id().to_string();
    if !arguments.is_object() {
        return Err(tool_response(
            id,
            &name,
            Err("`arguments` must be an object".to_string()),
            &current_revision,
            state,
        ));
    }
    resolve_tool_paths(&mut arguments, &state.root).map_err(|message| {
        tool_response(id.clone(), &name, Err(message), &current_revision, state)
    })?;
    let referenced = referenced_analysis(&name, &arguments, state, &current_revision)
        .map_err(|message| tool_response(id, &name, Err(message), &current_revision, state))?;
    Ok(ResolvedToolCall {
        name,
        arguments,
        referenced,
        starting_revision: current_revision,
    })
}

fn dispatch_call(
    call: &ResolvedToolCall,
    state: &mut ServerState,
    cancellation: &CancellationToken,
    observer: &mut dyn FnMut(ReviewVerificationEvent),
    approve: &mut dyn FnMut(&ValidatedCheck) -> VerificationApproval,
    id: &Value,
) -> Result<Result<ToolExecution, String>, Response> {
    let outcome = match dispatch_tool(
        &call.name,
        &call.arguments,
        state,
        call.referenced.as_ref(),
        cancellation,
        observer,
        approve,
    ) {
        Ok(outcome) => Ok(outcome),
        Err(DispatchError::Message(message)) => Err(message),
        Err(DispatchError::Cancelled) => {
            return Err(Response::error(id.clone(), -32800, "request cancelled"));
        }
    };
    if cancellation.is_cancelled() {
        return Err(Response::error(id.clone(), -32800, "request cancelled"));
    }
    Ok(outcome)
}

fn current_revision(
    call: &ResolvedToolCall,
    state: &ServerState,
    id: &Value,
) -> Result<String, Response> {
    // Analysis may update RepoPilot-owned cache files. Capture the revision at
    // response time so a handle never becomes stale because of its own call.
    let workspace_revision = WorkspaceRevision::capture(&state.root).id().to_string();
    if let Some(record) = call.referenced.as_ref()
        && record.workspace_revision != workspace_revision
    {
        return Err(tool_response(
            id.clone(),
            &call.name,
            Err(format!(
                "analysis handle became stale while preparing the response: its revision is {}, current revision is {workspace_revision}",
                record.workspace_revision
            )),
            &workspace_revision,
            state,
        ));
    }
    Ok(workspace_revision)
}

fn publish_call(
    id: Value,
    call: ResolvedToolCall,
    outcome: Result<ToolExecution, String>,
    workspace_revision: String,
    state: &mut ServerState,
    cancellation: &CancellationToken,
) -> Response {
    let unchanged = call.starting_revision == workspace_revision;
    let (outcome, structured_content, publishable) = match outcome {
        Ok(mut execution) => {
            if !unchanged && execution.review_revision.is_none() {
                return tool_response(
                    id,
                    &call.name,
                    Err("workspace changed during analysis; rerun the tool".to_string()),
                    &workspace_revision,
                    state,
                );
            }
            annotate_historical_source(&call, state, &workspace_revision, &mut execution);
            let publishable = unchanged
                && execution.review_revision.as_ref().is_none_or(|revision| {
                    revision.revision_compatible && revision.analysis_revision == workspace_revision
                });
            (
                Ok(execution.rendered),
                execution.structured_content,
                publishable,
            )
        }
        Err(message) => (Err(message), None, false),
    };
    let prepared = prepare_tool_result(
        &call.name,
        outcome,
        &call.arguments,
        state,
        &workspace_revision,
        publishable,
        structured_content,
    );
    if cancellation.is_cancelled() {
        return Response::error(id, -32800, "request cancelled");
    }
    // Reading another page of a stored report is not a new analysis and must
    // not replace the latest scan/review or change its publication order.
    let result = if call.referenced.is_some() {
        prepared.result
    } else {
        prepared.publish(state)
    };
    Response::success(id, result)
}

fn annotate_historical_source(
    call: &ResolvedToolCall,
    state: &ServerState,
    current_revision: &str,
    execution: &mut ToolExecution,
) {
    // Implicit last-report explanations deliberately support historical replay.
    // Unlike an explicit handle, they can describe evidence from an old revision.
    let source = match call.name.as_str() {
        explain_review_signal::TOOL_NAME => state.last_review_revision.as_deref(),
        explain_finding::TOOL_NAME => match call.arguments.get("source").and_then(Value::as_str) {
            Some("last-review") => state.last_review_revision.as_deref(),
            _ => state.last_scan_revision.as_deref(),
        },
        _ => return,
    };
    let source = call
        .referenced
        .as_ref()
        .map(|record| record.workspace_revision.as_str())
        .or(source);
    let Some(source) = source else {
        return;
    };
    let Ok(mut report) = serde_json::from_str::<Value>(&execution.rendered) else {
        return;
    };
    let Some(object) = report.as_object_mut() else {
        return;
    };
    object.insert("source_workspace_revision".to_string(), json!(source));
    object.insert(
        "source_stale".to_string(),
        json!(source != current_revision),
    );
    if let Ok(rendered) = serde_json::to_string_pretty(&report) {
        execution.rendered = rendered;
        execution.structured_content = Some(report);
    }
}

fn tool_response(
    id: Value,
    name: &str,
    outcome: Result<String, String>,
    workspace_revision: &str,
    state: &ServerState,
) -> Response {
    Response::success(
        id,
        tool_result(
            name,
            outcome,
            ToolResultMetadata {
                workspace_revision,
                analysis_handle: None,
                pagination: None,
                max_response_bytes: state.max_response_bytes,
                structured_content: None,
                display_text: None,
            },
        ),
    )
}

fn dispatch_tool(
    name: &str,
    arguments: &Value,
    state: &ServerState,
    referenced: Option<&AnalysisRecord>,
    cancellation: &CancellationToken,
    observer: &mut dyn FnMut(ReviewVerificationEvent),
    approve: &mut dyn FnMut(&ValidatedCheck) -> VerificationApproval,
) -> Result<ToolExecution, DispatchError> {
    match name {
        review_change::TOOL_NAME => {
            dispatch_review(arguments, referenced, cancellation, observer, approve)
        }
        scan::TOOL_NAME => match referenced {
            Some(record) => Ok(ToolExecution::plain(record.report.as_ref().clone())),
            None => scan::call(arguments)
                .map(ToolExecution::plain)
                .map_err(DispatchError::Message),
        },
        context::TOOL_NAME => dispatch_context(arguments, referenced),
        explain_file::TOOL_NAME => explain_file::call(arguments, &state.root)
            .map(ToolExecution::plain)
            .map_err(DispatchError::Message),
        explain_finding::TOOL_NAME => call_explain_finding(arguments, state, referenced)
            .map(ToolExecution::plain)
            .map_err(DispatchError::Message),
        explain_review_signal::TOOL_NAME => {
            dispatch_explain_review_signal(arguments, state, referenced)
        }
        other => Err(DispatchError::Message(format!("unknown tool: {other}"))),
    }
}

fn dispatch_review(
    arguments: &Value,
    referenced: Option<&AnalysisRecord>,
    cancellation: &CancellationToken,
    observer: &mut dyn FnMut(ReviewVerificationEvent),
    approve: &mut dyn FnMut(&ValidatedCheck) -> VerificationApproval,
) -> Result<ToolExecution, DispatchError> {
    if let Some(record) = referenced.filter(|record| record.kind == AnalysisKind::Review) {
        return Ok(ToolExecution {
            rendered: record.report.as_ref().clone(),
            structured_content: None,
            review_revision: Some(ReviewRevision {
                analysis_revision: record.workspace_revision.clone(),
                revision_compatible: true,
            }),
        });
    }
    let mut full_arguments = arguments.clone();
    full_arguments["detail"] = json!("full");
    review_change::call_with_context(
        &full_arguments,
        review_change::ReviewCallContext {
            cancellation,
            observer,
            approve,
        },
    )
    .map(|result| ToolExecution {
        rendered: result.rendered,
        structured_content: None,
        review_revision: Some(ReviewRevision {
            analysis_revision: result.analysis_revision,
            revision_compatible: result.revision_compatible,
        }),
    })
    .map_err(|error| match error {
        review_change::ReviewCallError::Cancelled => DispatchError::Cancelled,
        review_change::ReviewCallError::Message(message) => DispatchError::Message(message),
    })
}

fn dispatch_context(
    arguments: &Value,
    referenced: Option<&AnalysisRecord>,
) -> Result<ToolExecution, DispatchError> {
    let stored_review = referenced
        .filter(|record| record.kind == AnalysisKind::Review)
        .map(|record| record.report.as_str());
    context::call(arguments, stored_review)
        .map(|result| {
            let context::ContextCallResult {
                markdown,
                change_proof,
                evidence,
                decision,
            } = result;
            let structured_content = change_proof.map(|change_proof| {
                json!({
                    "markdown": markdown.clone(),
                    "change_proof": change_proof,
                    "evidence": evidence,
                    "decision": decision
                })
            });
            ToolExecution::with_structured(markdown, structured_content)
        })
        .map_err(DispatchError::Message)
}

fn dispatch_explain_review_signal(
    arguments: &Value,
    state: &ServerState,
    referenced: Option<&AnalysisRecord>,
) -> Result<ToolExecution, DispatchError> {
    let report = referenced
        .filter(|record| record.kind == AnalysisKind::Review)
        .map(|record| record.report.as_str())
        .or(state.last_review.as_deref());
    explain_review_signal::call(arguments, report)
        .map(ToolExecution::plain)
        .map_err(DispatchError::Message)
}

enum DispatchError {
    Cancelled,
    Message(String),
}

struct ToolExecution {
    rendered: String,
    structured_content: Option<Value>,
    review_revision: Option<ReviewRevision>,
}

impl ToolExecution {
    fn plain(rendered: String) -> Self {
        Self {
            rendered,
            structured_content: None,
            review_revision: None,
        }
    }

    fn with_structured(rendered: String, structured_content: Option<Value>) -> Self {
        Self {
            rendered,
            structured_content,
            review_revision: None,
        }
    }
}

struct ReviewRevision {
    analysis_revision: String,
    revision_compatible: bool,
}

fn referenced_analysis(
    name: &str,
    arguments: &Value,
    state: &ServerState,
    workspace_revision: &str,
) -> Result<Option<AnalysisRecord>, String> {
    let Some(handle) = arguments.get("analysis_handle") else {
        return Ok(None);
    };
    let handle = handle
        .as_str()
        .ok_or_else(|| "`analysis_handle` must be a string".to_string())?;
    if !matches!(
        name,
        context::TOOL_NAME
            | explain_finding::TOOL_NAME
            | explain_review_signal::TOOL_NAME
            | review_change::TOOL_NAME
            | scan::TOOL_NAME
    ) {
        return Err("`analysis_handle` is not accepted by this tool".into());
    }
    let record = state
        .analyses
        .get(handle)
        .cloned()
        .ok_or_else(|| format!("unknown or expired analysis handle: {handle}"))?;
    if record.workspace_revision != workspace_revision {
        return Err(format!(
            "analysis handle {handle} belongs to workspace revision {}; current revision is {workspace_revision}",
            record.workspace_revision
        ));
    }
    if name == explain_review_signal::TOOL_NAME && record.kind != AnalysisKind::Review {
        return Err("`analysis_handle` must refer to a prior review".into());
    }
    if name == scan::TOOL_NAME {
        if record.kind != AnalysisKind::Scan {
            return Err("`analysis_handle` must refer to a prior scan".into());
        }
        if let Some(key) = arguments
            .as_object()
            .into_iter()
            .flat_map(|values| values.keys())
            .find(|key| !["analysis_handle", "offset", "limit"].contains(&key.as_str()))
        {
            return Err(format!(
                "`{key}` cannot be combined with a stored scan handle; request only another page"
            ));
        }
    }
    if name == review_change::TOOL_NAME {
        if record.kind != AnalysisKind::Review {
            return Err("`analysis_handle` must refer to a prior review".into());
        }
        let allowed = [
            "analysis_handle",
            "offset",
            "limit",
            "signal_offset",
            "signal_limit",
            "detail",
        ];
        if let Some(key) = arguments
            .as_object()
            .into_iter()
            .flat_map(|values| values.keys())
            .find(|key| !allowed.contains(&key.as_str()))
        {
            return Err(format!(
                "`{key}` cannot be combined with a stored review handle; request only another page or detail projection"
            ));
        }
    }
    Ok(Some(record))
}

fn call_explain_finding(
    arguments: &Value,
    state: &ServerState,
    referenced: Option<&AnalysisRecord>,
) -> Result<String, String> {
    let mut arguments = arguments.clone();
    if let Some(record) = referenced {
        let source = match record.kind {
            AnalysisKind::Scan => "last-scan",
            AnalysisKind::Review => "last-review",
        };
        arguments["source"] = json!(source);
        return explain_finding::call(
            &arguments,
            &state.root,
            (record.kind == AnalysisKind::Scan).then_some(record.report.as_str()),
            (record.kind == AnalysisKind::Review).then_some(record.report.as_str()),
        );
    }
    explain_finding::call(
        &arguments,
        &state.root,
        state.last_scan.as_deref(),
        state.last_review.as_deref(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn implicit_explanation_identifies_stale_source_revision() {
        let state = ServerState {
            last_review_revision: Some("old".to_string()),
            ..ServerState::default()
        };
        let call = ResolvedToolCall {
            name: explain_review_signal::TOOL_NAME.to_string(),
            arguments: json!({}),
            referenced: None,
            starting_revision: "new".to_string(),
        };
        let mut execution = ToolExecution::plain(json!({"signal_id": "example"}).to_string());
        annotate_historical_source(&call, &state, "new", &mut execution);
        let report = execution.structured_content.unwrap();
        assert_eq!(report["source_workspace_revision"], "old");
        assert_eq!(report["source_stale"], true);
    }

    #[test]
    fn drifted_scan_cannot_publish_a_new_revision_handle() {
        let mut state = ServerState {
            last_scan: Some("previous scan".to_string()),
            ..ServerState::default()
        };
        let call = ResolvedToolCall {
            name: scan::TOOL_NAME.to_string(),
            arguments: json!({}),
            referenced: None,
            starting_revision: "before".to_string(),
        };
        let response = publish_call(
            json!(1),
            call,
            Ok(ToolExecution::plain(json!({"findings": []}).to_string())),
            "after".to_string(),
            &mut state,
            &CancellationToken::new(),
        );
        let result = response.result.unwrap();
        assert_eq!(result["isError"], true);
        assert!(result.get("analysisHandle").is_none());
        assert!(state.analyses.summaries().is_empty());
        assert_eq!(state.last_scan.as_deref(), Some("previous scan"));
    }
}
