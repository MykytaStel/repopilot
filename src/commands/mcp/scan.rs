//! The `repopilot_scan` MCP tool: a full repository audit, wrapping the same
//! scan pipeline the `scan` command uses and returning the JSON report.

use crate::commands::product_scan::{ProductScanMode, ProductScanRequest, run_product_scan};
use crate::commands::scan_config::ScanConfigOverrides;
use repopilot::config::loader::discover_config_path;
use repopilot::findings::filter::FindingFilter;
use repopilot::findings::types::{Confidence, Severity};
use repopilot::findings::visibility::FindingVisibilityProfile;
use repopilot::output::{OutputFormat, render_scan_summary};
use repopilot::risk::RiskPriority;
use serde_json::{Value, json};
use std::path::PathBuf;

pub const TOOL_NAME: &str = "repopilot_scan";

pub fn definition() -> Value {
    json!({
        "name": TOOL_NAME,
        "description": "Audit a repository, folder, or file for findings across architecture, coupling, code quality, security, and testing. The text block is a concise Markdown summary; structuredContent contains the paginated JSON report with findings, metrics, and risk summary. Use it for a health check that is not about one change. To review what a change touched or which checks it weakened, use repopilot_review_change; for a short Markdown brief to read before editing, use repopilot_context. Explain a returned finding with repopilot_explain_finding. Runs entirely on disk; nothing is uploaded.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Path to scan. Defaults to the current working directory."
                },
                "config": { "type": "string", "description": "Optional repopilot.toml path. Defaults to the one discovered in the repository." },
                "profile": {
                    "type": "string",
                    "enum": ["default", "strict"],
                    "default": "default",
                    "description": "\"default\" hides low-signal suggestions; \"strict\" shows all findings."
                },
                "scope": {
                    "type": "string",
                    "enum": ["full", "changed"],
                    "default": "full",
                    "description": "\"full\" scans every file under `path`; \"changed\" scans only changed files (against HEAD, or against `base` when given) and skips repository-level rules."
                },
                "base": { "type": "string", "description": "Base Git ref for \"changed\" scope, e.g. \"origin/main\": scans files changed between base and HEAD. Without it, \"changed\" means changed against HEAD, including untracked files." },
                "analysis_handle": { "type": "string", "description": "Optional handle from a prior scan in this session. Use only with offset and limit to read another page without rescanning." },
                "offset": { "type": "integer", "minimum": 0, "description": "Zero-based finding offset." },
                "limit": { "type": "integer", "minimum": 1, "maximum": 1000, "description": "Maximum findings to return." },
                "filters": {
                    "type": "object",
                    "description": "Optional thresholds and rule IDs that narrow the returned findings.",
                    "properties": {
                        "min_severity": { "type": "string", "enum": ["info", "low", "medium", "high", "critical"] },
                        "min_confidence": { "type": "string", "enum": ["low", "medium", "high"] },
                        "min_priority": { "type": "string", "enum": ["p0", "p1", "p2", "p3"] },
                        "rules": { "type": "array", "items": { "type": "string" } }
                    },
                    "additionalProperties": false
                }
            },
            "additionalProperties": false
        },
        "outputSchema": { "type": "object", "additionalProperties": true },
        "annotations": {
            "readOnlyHint": true,
            "destructiveHint": false,
            "idempotentHint": true,
            "openWorldHint": false
        }
    })
}

pub fn call(arguments: &Value) -> Result<String, String> {
    let object = arguments
        .as_object()
        .ok_or_else(|| "scan arguments must be an object".to_string())?;
    for name in ["path", "config", "profile", "scope", "base"] {
        if object.get(name).is_some_and(|value| !value.is_string()) {
            return Err(format!("`{name}` must be a string"));
        }
    }
    let path = PathBuf::from(arguments.get("path").and_then(Value::as_str).unwrap_or("."));

    let config_path = arguments
        .get("config")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .or_else(|| discover_config_path(super::scan_cache::config_search_start(&path)));
    let visibility_profile = match arguments.get("profile").and_then(Value::as_str) {
        Some("strict") => FindingVisibilityProfile::Strict,
        Some("default") | None => FindingVisibilityProfile::Default,
        Some(other) => return Err(format!("invalid profile: {other}")),
    };
    let mode = match arguments.get("scope").and_then(Value::as_str) {
        Some("changed") => ProductScanMode::Changed {
            since: arguments
                .get("base")
                .and_then(Value::as_str)
                .map(str::to_string),
        },
        Some("full") | None => ProductScanMode::Full,
        Some(other) => return Err(format!("invalid scope: {other}")),
    };

    let filter = parse_filters(arguments)?;
    // Cross-session disk cache: a repeated scan of an unchanged tree is a hit.
    // The key folds in the working-tree state, so any edit invalidates it.
    let cache_key = super::scan_cache::cache_key(&path, arguments);
    if let Some(key) = &cache_key
        && let Some(cached) = super::scan_cache::load(&path, key)
        && super::scan_cache::cache_key(&path, arguments).as_ref() == Some(key)
    {
        return Ok(cached);
    }

    let mut scan_result = run_product_scan(ProductScanRequest {
        path: path.clone(),
        config_path,
        overrides: ScanConfigOverrides::default(),
        preset: None,
        mode,
        // The stdio transport owns stdout; progress would corrupt the JSON-RPC
        // stream, so it is always disabled here.
        no_progress: true,
        ignore_feedback: false,
        visibility_profile,
        pre_visibility_filter: FindingFilter {
            min_priority: None,
            ..filter.clone()
        },
    })
    .map_err(|error| format!("scan failed: {error}"))?;
    if filter.min_priority.is_some() {
        filter.apply_to_summary(&mut scan_result.summary);
    }

    let output = render_scan_summary(&scan_result.summary, OutputFormat::Json)
        .map_err(|error| format!("render failed: {error}"))?;

    // Never persist a result under the identity observed before an edit,
    // config change, or moving base ref. The caller also checks the revision.
    if let Some(key) = &cache_key {
        if super::scan_cache::cache_key(&path, arguments).as_ref() != Some(key) {
            return Err("scan inputs changed during analysis; rerun the scan".to_string());
        }
        super::scan_cache::store(&path, key, &output);
    }
    Ok(output)
}

pub(super) fn parse_filters(arguments: &Value) -> Result<FindingFilter, String> {
    let Some(filters) = arguments.get("filters") else {
        return Ok(FindingFilter::default());
    };
    let object = filters
        .as_object()
        .ok_or_else(|| "filters must be an object".to_string())?;
    for (name, value) in object {
        match name.as_str() {
            "min_severity" | "min_confidence" | "min_priority" => {
                if !value.is_string() {
                    return Err(format!("filters.{name} must be a string"));
                }
            }
            "rules" => {
                if !value
                    .as_array()
                    .is_some_and(|rules| rules.iter().all(Value::is_string))
                {
                    return Err("filters.rules must be an array of strings".to_string());
                }
            }
            _ => return Err(format!("unknown filter: {name}")),
        }
    }
    let min_severity = match filters.get("min_severity").and_then(Value::as_str) {
        None => None,
        Some("info") => Some(Severity::Info),
        Some("low") => Some(Severity::Low),
        Some("medium") => Some(Severity::Medium),
        Some("high") => Some(Severity::High),
        Some("critical") => Some(Severity::Critical),
        Some(value) => return Err(format!("invalid min_severity: {value}")),
    };
    let min_confidence = match filters.get("min_confidence").and_then(Value::as_str) {
        None => None,
        Some("low") => Some(Confidence::Low),
        Some("medium") => Some(Confidence::Medium),
        Some("high") => Some(Confidence::High),
        Some(value) => return Err(format!("invalid min_confidence: {value}")),
    };
    let min_priority = match filters.get("min_priority").and_then(Value::as_str) {
        None => None,
        Some("p0") => Some(RiskPriority::P0),
        Some("p1") => Some(RiskPriority::P1),
        Some("p2") => Some(RiskPriority::P2),
        Some("p3") => Some(RiskPriority::P3),
        Some(value) => return Err(format!("invalid min_priority: {value}")),
    };
    let rule_ids = filters
        .get("rules")
        .and_then(Value::as_array)
        .map(|rules| {
            rules
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    Ok(FindingFilter {
        min_severity,
        min_confidence,
        min_priority,
        rule_ids,
    })
}

#[cfg(test)]
mod filter_validation_tests {
    use super::*;

    #[test]
    fn malformed_filters_are_rejected() {
        for filters in [
            json!(null),
            json!([]),
            json!({"min_severity": 1}),
            json!({"min_confidence": false}),
            json!({"min_priority": null}),
            json!({"rules": ["valid", 7]}),
            json!({"unknown": "value"}),
        ] {
            assert!(parse_filters(&json!({"filters": filters})).is_err());
        }
    }

    #[test]
    fn malformed_scan_arguments_fail_before_analysis() {
        for arguments in [
            json!([]),
            json!({"path": null}),
            json!({"config": 7}),
            json!({"scope": false}),
            json!({"profile": []}),
            json!({"base": {}}),
        ] {
            assert!(call(&arguments).is_err());
        }
    }

    #[test]
    fn valid_filters_are_accepted() {
        assert!(parse_filters(&json!({})).is_ok());
        assert!(parse_filters(&json!({"filters": {}})).is_ok());
        let filter = parse_filters(&json!({"filters": {
            "min_severity": "high",
            "min_confidence": "medium",
            "min_priority": "p1",
            "rules": ["test.rule"]
        }}))
        .unwrap();
        assert_eq!(filter.rule_ids, vec!["test.rule".to_string()]);
    }
}
