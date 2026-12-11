use serde_json::Value;
use std::fmt::Write as FmtWrite;

pub(super) fn render(output: &mut String, summary: &Value) {
    output.push_str("## Workflow summary\n");
    render_scope(output, summary.get("scope"));
    render_decision(output, summary.get("decision"));
    render_coverage(output, summary.get("coverage"));
    render_provenance(output, summary.get("provenance"));
    render_sources(output, summary);
    if let Some(action) = text(summary.get("next_action")) {
        let _ = writeln!(output, "**Next action:** {}", one_line(action));
    }
    render_revision(output, summary);
}

fn render_provenance(output: &mut String, provenance: Option<&Value>) {
    let Some(provenance) = provenance else { return };
    let analyzer = text(provenance.get("analyzer_version"));
    let schema = text(provenance.get("report_schema"));
    if analyzer.is_none() && schema.is_none() {
        return;
    }
    let mut parts = [
        analyzer.map(|value| format!("RepoPilot {value}")),
        schema.map(|value| format!("schema {value}")),
        text(provenance.get("base_commit"))
            .map(|value| format!("base {}", super::markdown_code(value))),
        text(provenance.get("head_commit"))
            .map(|value| format!("head {}", super::markdown_code(value))),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    if let Some(checks) = provenance.get("selected_checks").and_then(Value::as_array)
        && !checks.is_empty()
    {
        let labels = checks
            .iter()
            .filter_map(Value::as_str)
            .map(super::markdown_code)
            .collect::<Vec<_>>();
        if !labels.is_empty() {
            parts.push(format!("checks {}", labels.join(", ")));
        }
    }
    let _ = writeln!(output, "**Provenance:** {}", parts.join(" · "));
}

fn render_scope(output: &mut String, scope: Option<&Value>) {
    let Some(scope) = scope else { return };
    let mode = text(scope.get("mode")).unwrap_or("unknown scope");
    let requested = number(scope, "requested_files");
    let mut detail = format!("{mode} · {requested} requested file(s)");
    if let Some(base) = text(scope.get("base_ref")) {
        detail.push_str(&format!(" · base {}", super::markdown_code(base)));
    }
    let _ = writeln!(output, "**Scope:** {detail}");
}

fn render_decision(output: &mut String, decision: Option<&Value>) {
    let Some(decision) = decision else { return };
    let verdict = text(decision.get("verdict")).unwrap_or("unknown");
    if let Some(why) = text(decision.get("why")) {
        let _ = writeln!(output, "**Decision:** {verdict} · {}", one_line(why));
    } else {
        let _ = writeln!(output, "**Decision:** {verdict}");
    }
}

fn render_coverage(output: &mut String, coverage: Option<&Value>) {
    let Some(coverage) = coverage else { return };
    let status = text(coverage.get("status")).unwrap_or("unknown");
    let empty = Value::Null;
    let scope = coverage.get("scope").unwrap_or(&empty);
    let analyzed = number(scope, "analyzed_files");
    let requested = number(scope, "requested_files");
    let limits = coverage
        .get("limits")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let omitted = number(coverage, "omitted_limits");
    let total_limits = limits.saturating_add(usize::try_from(omitted).unwrap_or(usize::MAX));
    let gaps = coverage
        .get("capability_gaps")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let omitted_gaps = number(coverage, "omitted_capability_gaps");
    let total_gaps = gaps.saturating_add(usize::try_from(omitted_gaps).unwrap_or(usize::MAX));
    let check_ids = coverage
        .get("selected_checks")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let _ = writeln!(
        output,
        "**Coverage:** {status} · {analyzed}/{requested} files · {} limit(s), {} capability gap(s), {check_ids} selected check(s)",
        total_limits, total_gaps
    );
}

fn render_sources(output: &mut String, summary: &Value) {
    let Some(sources) = summary.get("sources").and_then(Value::as_array) else {
        return;
    };
    let labels = sources.iter().filter_map(source_label).collect::<Vec<_>>();
    let omitted = number(summary, "omitted_sources");
    let suffix = (omitted > 0).then(|| format!(" · +{omitted} more"));
    let _ = writeln!(
        output,
        "**Sources:** {}{}",
        if labels.is_empty() {
            "none recorded".to_string()
        } else {
            labels.join(", ")
        },
        suffix.unwrap_or_default()
    );
}

fn render_revision(output: &mut String, summary: &Value) {
    let handle = text(summary.get("analysis_handle"));
    let revision = text(summary.get("workspace_revision"));
    if handle.is_none() && revision.is_none() {
        return;
    }
    let details = [
        handle.map(|value| format!("handle {}", super::markdown_code(value))),
        revision.map(|value| format!("revision {}", super::markdown_code(value))),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ");
    let _ = writeln!(output, "**Analysis:** {details}");
}

fn source_label(source: &Value) -> Option<String> {
    let kind = text(source.get("kind"))?;
    let id = text(source.get("id"))?;
    let location = match (
        text(source.get("path")),
        source
            .get("line_start")
            .or_else(|| source.get("line"))
            .and_then(Value::as_u64),
    ) {
        (Some(path), Some(line)) => super::markdown_code(&format!("{path}:{line}")),
        (Some(path), None) => super::markdown_code(path),
        _ => "location unavailable".to_string(),
    };
    Some(format!("{kind} {} at {location}", super::markdown_code(id)))
}

fn number(value: &Value, key: &str) -> u64 {
    value.get(key).and_then(Value::as_u64).unwrap_or_default()
}

fn text(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
}

fn one_line(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}
