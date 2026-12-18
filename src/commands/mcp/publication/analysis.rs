use super::super::analysis_store::{self, AnalysisKind, AnalysisStore};
use super::super::human_output;
use super::super::review_projection;
use super::super::workflow_summary;
use super::{
    AnalysisPublication, AnalysisRequest, PreparedToolResult, ToolResultMetadata, error_result,
    tool_result,
};
use serde_json::Value;

struct AnalysisPage {
    text: String,
    report: Value,
    pagination: Option<Value>,
    display: String,
}

pub(super) fn prepare_analysis_result(request: AnalysisRequest<'_>) -> PreparedToolResult {
    let AnalysisRequest {
        name,
        kind,
        outcome,
        arguments,
        state,
        workspace_revision,
        publishable,
        structured_content,
    } = request;
    let full_report = match validate_full_report(
        name,
        outcome,
        publishable,
        workspace_revision,
        state.max_response_bytes,
    ) {
        Ok(report) => report,
        Err(result) => return result,
    };
    let canonical_review = if kind == AnalysisKind::Review {
        match serde_json::from_str::<Value>(&full_report) {
            Ok(report) => Some(report),
            Err(error) => {
                return error_result(
                    name,
                    format!("invalid review report: {error}"),
                    workspace_revision,
                    state.max_response_bytes,
                );
            }
        }
    } else {
        None
    };
    let page = match prepare_page(kind, &full_report, arguments) {
        Ok(page) => page,
        Err(message) => {
            return error_result(name, message, workspace_revision, state.max_response_bytes);
        }
    };
    let handle = publishable.then(|| {
        state
            .analyses
            .prospective_handle(kind, &full_report, workspace_revision)
    });
    let (result, client_report) = build_response(
        kind,
        name,
        page,
        workspace_revision,
        handle.as_deref(),
        state.max_response_bytes,
        structured_content,
        canonical_review.as_ref(),
    );
    finalize_analysis_result(
        kind,
        full_report,
        workspace_revision,
        publishable,
        result,
        client_report,
    )
}

fn validate_full_report(
    name: &str,
    outcome: Result<String, String>,
    publishable: bool,
    workspace_revision: &str,
    max_response_bytes: usize,
) -> Result<String, PreparedToolResult> {
    let report = outcome
        .map_err(|message| error_result(name, message, workspace_revision, max_response_bytes))?;
    if publishable && !AnalysisStore::can_store(&report) {
        return Err(error_result(
            name,
            "full analysis exceeds the session retention budget; narrow the scan scope or filters"
                .to_string(),
            workspace_revision,
            max_response_bytes,
        ));
    }
    Ok(report)
}

fn finalize_analysis_result(
    kind: AnalysisKind,
    full_report: String,
    workspace_revision: &str,
    publishable: bool,
    result: Value,
    client_report: String,
) -> PreparedToolResult {
    if result["isError"] == true {
        return PreparedToolResult {
            result,
            publication: None,
        };
    }
    PreparedToolResult {
        result,
        publication: publishable.then_some(AnalysisPublication {
            kind,
            full_report,
            client_report,
            workspace_revision: workspace_revision.to_string(),
        }),
    }
}

fn prepare_page(
    kind: AnalysisKind,
    full_report: &str,
    arguments: &Value,
) -> Result<AnalysisPage, String> {
    let page = match kind {
        AnalysisKind::Review => review_projection::paginate_review_json(full_report, arguments)?,
        AnalysisKind::Scan => analysis_store::paginate_findings(full_report, arguments)?,
    };
    let report = serde_json::from_str::<Value>(&page.text)
        .map_err(|error| format!("MCP report could not be prepared: {error}"))?;
    let display = human_output::render(kind, &report, page.metadata.as_ref());
    Ok(AnalysisPage {
        text: page.text,
        report,
        pagination: page.metadata,
        display,
    })
}

fn build_response(
    kind: AnalysisKind,
    name: &str,
    page: AnalysisPage,
    workspace_revision: &str,
    handle: Option<&str>,
    max_response_bytes: usize,
    structured_content: Option<Value>,
    canonical_review: Option<&Value>,
) -> (Value, String) {
    let mut report = page.report;
    let mut client_report = page.text;
    let mut display = page.display;
    let mut structured = structured_content.unwrap_or_else(|| report.clone());
    if kind == AnalysisKind::Review {
        let summary = workflow_summary::from_review(
            canonical_review.unwrap_or(&report),
            handle,
            workspace_revision,
        );
        if let Some(object) = report.as_object_mut() {
            object.insert("workflow_summary".to_string(), summary.clone());
        }
        if let Some(object) = structured.as_object_mut() {
            object.insert("workflow_summary".to_string(), summary);
        }
        client_report = serde_json::to_string_pretty(&report).unwrap_or(client_report);
        display = human_output::render(kind, &report, page.pagination.as_ref());
    }
    let result = tool_result(
        name,
        Ok(client_report.clone()),
        ToolResultMetadata {
            workspace_revision,
            analysis_handle: handle,
            pagination: page.pagination,
            max_response_bytes,
            structured_content: Some(structured),
            display_text: Some(display),
        },
    );
    (result, client_report)
}
