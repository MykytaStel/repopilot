use serde_json::{Value, json};

const MAX_SUMMARY_LIMITS: usize = 4;

pub(super) fn from_review(
    report: &Value,
    analysis_handle: Option<&str>,
    workspace_revision: &str,
) -> Value {
    let empty = Value::Null;
    let evidence = report.get("evidence").unwrap_or(&empty);
    let proof = report.get("change_proof").unwrap_or(&empty);
    let scope = evidence_scope(evidence, proof);
    let provenance = evidence.get("provenance").unwrap_or(&empty);
    let decision = report.get("decision").unwrap_or(&empty);
    let sources = primary_source(report).into_iter().collect::<Vec<_>>();
    let omitted_sources = source_count(report).saturating_sub(sources.len());

    json!({
        "scope": scope_summary(scope, provenance),
        "decision": decision_summary(decision),
        "coverage": coverage_summary(evidence, scope, provenance, proof),
        "provenance": provenance_summary(provenance),
        "sources": sources,
        "omitted_sources": omitted_sources,
        "next_action": value(decision, "next_action"),
        "analysis_handle": analysis_handle,
        "workspace_revision": workspace_revision
    })
}

fn provenance_summary(provenance: &Value) -> Value {
    json!({
        "analyzer_version": value(provenance, "analyzer_version"),
        "report_schema": value(provenance, "report_schema"),
        "base_ref": value(provenance, "base_ref"),
        "base_commit": value(provenance, "base_commit"),
        "head_commit": value(provenance, "head_commit"),
        "profile": value(provenance, "profile"),
        "selected_checks": value(provenance, "selected_checks"),
        "canonical_projection_hash": value(provenance, "canonical_projection_hash"),
        "unavailable_inputs": value(provenance, "unavailable_inputs")
    })
}

fn evidence_scope<'a>(evidence: &'a Value, proof: &'a Value) -> &'a Value {
    let empty = &Value::Null;
    evidence
        .get("scope")
        .filter(|scope| scope.is_object())
        .or_else(|| proof.get("coverage").filter(|scope| scope.is_object()))
        .unwrap_or(empty)
}

fn scope_summary(scope: &Value, provenance: &Value) -> Value {
    json!({
        "mode": value(scope, "scope"),
        "requested_files": value(scope, "requested_files"),
        "analyzed_files": value(scope, "analyzed_files"),
        "excluded_files": value(scope, "excluded_files"),
        "unsupported_files": value(scope, "unsupported_files"),
        "policy_skipped_files": value(scope, "policy_skipped_files"),
        "base_ref": value(provenance, "base_ref"),
        "base_commit": value(provenance, "base_commit"),
        "head_commit": value(provenance, "head_commit")
    })
}

fn decision_summary(decision: &Value) -> Value {
    json!({
        "verdict": value(decision, "verdict"),
        "meaning": value(decision, "meaning"),
        "why": value(decision, "why"),
        "limitations": value(decision, "limitations"),
        "gates": value(decision, "gates")
    })
}

fn coverage_summary(evidence: &Value, scope: &Value, provenance: &Value, proof: &Value) -> Value {
    let limits = bounded_items(evidence.get("coverage_limits"), MAX_SUMMARY_LIMITS);
    let total_limits = evidence
        .get("coverage_limits")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let (capability_gaps, total_capability_gaps) = capability_gaps(proof);
    json!({
        "status": value(evidence, "coverage_status"),
        "scope": scope.clone(),
        "limits": limits,
        "omitted_limits": total_limits.saturating_sub(MAX_SUMMARY_LIMITS),
        "capability_gaps": capability_gaps,
        "omitted_capability_gaps": total_capability_gaps.saturating_sub(MAX_SUMMARY_LIMITS),
        "selected_checks": value(provenance, "selected_checks"),
        "verification_obligations": value(proof, "obligations")
    })
}

fn capability_gaps(proof: &Value) -> (Vec<Value>, usize) {
    let mut gaps = Vec::with_capacity(MAX_SUMMARY_LIMITS);
    let mut total = 0;
    if let Some(items) = proof.get("capability_coverage").and_then(Value::as_array) {
        for item in items {
            if item.get("status").and_then(Value::as_str) != Some("assessed") {
                total += 1;
                if gaps.len() < MAX_SUMMARY_LIMITS {
                    gaps.push(item.clone());
                }
            }
        }
    }
    (gaps, total)
}

fn value(parent: &Value, key: &str) -> Value {
    parent.get(key).cloned().unwrap_or(Value::Null)
}

fn bounded_items(value: Option<&Value>, limit: usize) -> Vec<Value> {
    value
        .and_then(Value::as_array)
        .map(|items| items.iter().take(limit).cloned().collect())
        .unwrap_or_default()
}

fn primary_source(report: &Value) -> Option<Value> {
    primary_finding(report).or_else(|| primary_signal(report))
}

fn primary_finding(report: &Value) -> Option<Value> {
    report
        .get("findings")
        .and_then(Value::as_array)?
        .iter()
        .filter(|finding| finding.get("in_diff").and_then(Value::as_bool) != Some(false))
        .find_map(finding_source)
}

fn primary_signal(report: &Value) -> Option<Value> {
    ["definitely", "maybe"]
        .into_iter()
        .filter_map(|tier| report.pointer(&format!("/tiered_signals/{tier}")))
        .filter_map(Value::as_array)
        .flat_map(|signals| signals.iter())
        .find_map(signal_source)
}

fn source_count(report: &Value) -> usize {
    let findings = report
        .get("findings")
        .and_then(Value::as_array)
        .map_or(0, |findings| {
            findings
                .iter()
                .filter(|finding| finding.get("in_diff").and_then(Value::as_bool) != Some(false))
                .filter(|finding| finding_source(finding).is_some())
                .count()
        });
    findings
        + ["definitely", "maybe"]
            .into_iter()
            .filter_map(|tier| report.pointer(&format!("/tiered_signals/{tier}")))
            .filter_map(Value::as_array)
            .map(|signals| {
                signals
                    .iter()
                    .filter(|signal| signal_source(signal).is_some())
                    .count()
            })
            .sum::<usize>()
}

fn finding_source(finding: &Value) -> Option<Value> {
    let evidence = finding
        .get("evidence")
        .and_then(Value::as_array)
        .and_then(|items| items.first());
    let id = finding.get("id").and_then(Value::as_str)?;
    let path = evidence?.get("path")?.as_str()?;
    if id.is_empty() || path.is_empty() {
        return None;
    }
    Some(json!({
        "kind": "finding",
        "id": id,
        "path": path,
        "line_start": evidence.and_then(|item| item.get("line_start"))
    }))
}

fn signal_source(signal: &Value) -> Option<Value> {
    let path = signal.get("path").filter(|path| path.is_string())?;
    Some(json!({
        "kind": "review_signal",
        "id": signal.get("signal_id")?.as_str()?,
        "path": path,
        "line": signal.get("line").or_else(|| signal.get("line_start")).cloned().unwrap_or(Value::Null)
    }))
}

#[cfg(test)]
mod validation_tests {
    use super::*;

    #[test]
    fn null_evidence_scope_falls_back_to_proof_coverage() {
        let evidence = json!({"scope": null});
        let proof = json!({"coverage": {"scope": "changed"}});
        assert_eq!(evidence_scope(&evidence, &proof), &proof["coverage"]);
    }

    #[test]
    fn malformed_finding_source_is_not_published() {
        assert!(finding_source(&json!({"id": "a", "evidence": [{"path": 7}]})).is_none());
        assert!(finding_source(&json!({"id": "", "evidence": [{"path": "src/a.rs"}]})).is_none());
    }
}

#[cfg(test)]
mod bounded_gap_tests {
    use super::*;

    #[test]
    fn capability_gaps_preserve_total_and_bound_projection() {
        let proof = json!({"capability_coverage": [
            {"status": "assessed"}, {"status": "missing", "id": 1},
            {"status": "missing", "id": 2}, {"status": "missing", "id": 3},
            {"status": "missing", "id": 4}, {"status": "missing", "id": 5}
        ]});
        let (gaps, total) = capability_gaps(&proof);
        assert_eq!(total, 5);
        assert_eq!(gaps.len(), MAX_SUMMARY_LIMITS);
        assert_eq!(gaps[0]["id"], json!(1));
    }
}
