use repopilot::findings::quality::summarize_signal_quality;
use repopilot::findings::types::{Confidence, Evidence, Finding, FindingCategory, Severity};
use repopilot::frameworks::ReactNativeArchitectureProfile;
use repopilot::output::{OutputFormat, render_scan_summary};
use repopilot::risk::{RiskInputs, RiskSummary, assess_finding};
use repopilot::scan::types::{
    DiagnosticSeverity, HiddenSuggestionSummary, LanguageSummary, ScanArtifacts, ScanDiagnostic,
    ScanMetadata, ScanMetrics, ScanSummary,
};
use std::path::PathBuf;

#[test]
fn renders_valid_json_scan_summary() {
    let summary = ScanSummary {
        metadata: ScanMetadata {
            root_path: PathBuf::from("demo"),
            ..Default::default()
        },
        metrics: ScanMetrics {
            files_analyzed: 1,
            non_empty_lines: 3,
            health_score: 91,
            maintainability_score: 73,
            languages: vec![LanguageSummary {
                name: "Rust".to_string(),
                files_analyzed: 1,
                ..Default::default()
            }],
            ..Default::default()
        },
        artifacts: ScanArtifacts::default(),
    };

    let output =
        render_scan_summary(&summary, OutputFormat::Json).expect("failed to render json summary");

    let parsed: serde_json::Value =
        serde_json::from_str(&output).expect("output should be valid json");

    assert_eq!(parsed["root_path"], "demo");
    assert_eq!(parsed["files_analyzed"], 1);
    assert_eq!(parsed["assessment_status"], "assessed");
    assert_eq!(parsed["directories_count"], 0);
    assert_eq!(parsed["non_empty_lines"], 3);
    assert_eq!(parsed["health_score"], 91);
    assert_eq!(parsed["maintainability_score"], 73);
    assert_eq!(parsed["languages"][0]["name"], "Rust");
    assert_eq!(parsed["risk_summary"]["total"], 0);
    assert_eq!(parsed["risk_summary"]["average_score"], 0);
    // react_native must be absent when None
    assert!(parsed.get("react_native").is_none());
}

#[test]
fn json_findings_include_confidence() {
    let mut finding = Finding {
        id: "code-quality.long-function:src/lib.rs:1".to_string(),
        rule_id: "code-quality.long-function".to_string(),
        recommendation: Finding::recommendation_for_rule_id("code-quality.long-function"),
        title: "Large Rust production function".to_string(),
        description: "Function spans more lines than the configured threshold.".to_string(),
        category: FindingCategory::CodeQuality,
        severity: Severity::Medium,
        confidence: Confidence::High,
        evidence: vec![Evidence {
            path: PathBuf::from("src/lib.rs"),
            line_start: 1,
            line_end: Some(80),
            snippet: "function spans lines 1-80".to_string(),
        }],
        workspace_package: None,
        docs_url: None,
        provenance: Default::default(),
        risk: Default::default(),
    };
    finding.risk = assess_finding(&finding, None, RiskInputs::default());

    let findings = vec![finding];
    let signal_quality = summarize_signal_quality(&findings);
    let summary = ScanSummary {
        metadata: ScanMetadata {
            root_path: PathBuf::from("demo"),
            ..Default::default()
        },
        metrics: ScanMetrics {
            raw_findings_count: findings.len(),
            ..Default::default()
        },
        artifacts: ScanArtifacts {
            findings,
            raw_signal_quality: signal_quality.clone(),
            visible_signal_quality: signal_quality.clone(),
            signal_quality,
            ..Default::default()
        },
    };
    let risk_summary = RiskSummary::from_findings(&summary.artifacts.findings);
    assert_eq!(risk_summary.total, 1);
    assert_eq!(risk_summary.counts.p3, 1);

    let output =
        render_scan_summary(&summary, OutputFormat::Json).expect("failed to render json summary");
    let parsed: serde_json::Value =
        serde_json::from_str(&output).expect("output should be valid json");

    assert_eq!(parsed["findings"][0]["confidence"], "HIGH");
    assert_eq!(parsed["risk_summary"]["total"], 1);
    assert_eq!(parsed["risk_summary"]["counts"]["p3"], 1);
    assert_eq!(parsed["risk_summary"]["highest_priority"], "P3");
    assert_eq!(parsed["risk_summary"]["average_score"], 38);
    assert_eq!(parsed["findings"][0]["risk"]["priority"], "P3");
    assert_eq!(parsed["findings"][0]["risk"]["score"], 38);
    assert_eq!(
        parsed["findings"][0]["risk"]["signals"][0]["id"],
        "severity.medium"
    );
    assert_eq!(
        parsed["findings"][0]["risk"]["signals"][0]["source"],
        "severity"
    );
    assert_eq!(parsed["signal_quality"]["findings_total"], 1);
    assert_eq!(parsed["raw_findings_count"], 1);
    assert_eq!(parsed["raw_signal_quality"]["findings_total"], 1);
    assert_eq!(parsed["visible_signal_quality"]["findings_total"], 1);
    assert_eq!(parsed["signal_quality"]["by_confidence"]["high"], 1);
    assert_eq!(
        parsed["findings"][0]["provenance"]["rule_lifecycle"],
        "preview"
    );
    assert_eq!(
        parsed["findings"][0]["recommendation"],
        Finding::recommendation_for_rule_id("code-quality.long-function")
    );
    assert_eq!(
        parsed["findings"][0]["decision"]["explanation"]["claim"],
        "Function spans more lines than the configured threshold."
    );
    assert_eq!(
        parsed["findings"][0]["decision"]["explanation"]["evidence_basis"]["location_count"],
        1
    );
}

#[test]
fn scan_json_uses_repo_relative_paths_in_both_evidence_projections() {
    let temp = tempfile::tempdir().expect("tempdir");
    let evidence_path = temp.path().join("packages/api/src/lib.rs");
    let finding = Finding {
        id: "code-quality.long-function:src/lib.rs:1".to_string(),
        rule_id: "code-quality.long-function".to_string(),
        recommendation: Finding::recommendation_for_rule_id("code-quality.long-function"),
        title: "Large Rust production function".to_string(),
        description: "Function exceeds the configured threshold.".to_string(),
        category: FindingCategory::CodeQuality,
        severity: Severity::Medium,
        confidence: Confidence::High,
        evidence: vec![Evidence {
            path: evidence_path,
            line_start: 1,
            line_end: Some(80),
            snippet: "function spans lines 1-80".to_string(),
        }],
        workspace_package: None,
        docs_url: None,
        provenance: Default::default(),
        risk: Default::default(),
    };
    let summary = ScanSummary {
        metadata: ScanMetadata {
            root_path: temp.path().to_path_buf(),
            ..Default::default()
        },
        metrics: ScanMetrics::default(),
        artifacts: ScanArtifacts {
            findings: vec![finding],
            ..Default::default()
        },
    };

    let output = render_scan_summary(&summary, OutputFormat::Json).expect("JSON output");
    let parsed: serde_json::Value = serde_json::from_str(&output).expect("JSON report");

    assert_eq!(
        parsed["findings"][0]["evidence"][0]["path"],
        "packages/api/src/lib.rs"
    );
    assert_eq!(
        parsed["findings"][0]["decision"]["evidence"][0]["path"],
        "packages/api/src/lib.rs"
    );
}

#[test]
fn react_native_profile_appears_in_json_when_present() {
    let summary = ScanSummary {
        metadata: ScanMetadata {
            root_path: PathBuf::from("rn-app"),
            ..Default::default()
        },
        metrics: ScanMetrics::default(),
        artifacts: ScanArtifacts {
            react_native: Some(ReactNativeArchitectureProfile {
                detected: true,
                react_native_version: Some("0.73.0".to_string()),
                has_ios: true,
                has_android: true,
                has_metro_config: true,
                has_react_native_config: false,
                has_expo_config: true,
                has_codegen_config: true,
                expo_new_arch_enabled: Some(true),
                android_new_arch_enabled: Some(true),
                ios_new_arch_enabled: None,
                android_hermes_enabled: Some(true),
                hermes_enabled: Some(true),
                package_manager: Some("npm".to_string()),
                android_gradle_properties_found: true,
                ios_podfile_found: false,
                ..ReactNativeArchitectureProfile::default()
            }),
            ..Default::default()
        },
    };

    let output =
        render_scan_summary(&summary, OutputFormat::Json).expect("failed to render json summary");

    let parsed: serde_json::Value =
        serde_json::from_str(&output).expect("output should be valid json");

    let rn = &parsed["react_native"];
    assert_eq!(rn["detected"], true);
    assert_eq!(rn["react_native_version"], "0.73.0");
    assert_eq!(rn["has_ios"], true);
    assert_eq!(rn["has_android"], true);
    assert_eq!(rn["android_new_arch_enabled"], true);
    assert_eq!(rn["expo_new_arch_enabled"], true);
    assert!(rn["ios_new_arch_enabled"].is_null());
    assert_eq!(rn["hermes_enabled"], true);
    assert_eq!(rn["package_manager"], "npm");
    assert_eq!(rn["has_codegen_config"], true);
}

#[test]
fn json_scan_report_includes_hidden_suggestion_breakdown() {
    let summary = ScanSummary {
        metadata: ScanMetadata {
            root_path: PathBuf::from("demo"),
            ..Default::default()
        },
        metrics: ScanMetrics {
            hidden_suggestions_count: 4,
            ..Default::default()
        },
        artifacts: ScanArtifacts {
            hidden_suggestions: vec![HiddenSuggestionSummary {
                intent: "maintainability".to_string(),
                rule_id: "code-quality.long-function".to_string(),
                category: "code-quality".to_string(),
                reason: "maintainability signals are hidden in the default profile".to_string(),
                count: 4,
            }],
            ..Default::default()
        },
    };

    let output =
        render_scan_summary(&summary, OutputFormat::Json).expect("failed to render json summary");
    let parsed: serde_json::Value =
        serde_json::from_str(&output).expect("output should be valid json");

    assert_eq!(parsed["hidden_suggestions_count"], 4);
    assert_eq!(
        parsed["hidden_suggestions"][0]["rule_id"],
        "code-quality.long-function"
    );
    assert_eq!(parsed["mode"], "full");
    assert_eq!(parsed["repo_level_rules_included"], true);
}

#[test]
fn json_scan_report_includes_structured_diagnostics() {
    let summary = ScanSummary {
        metadata: ScanMetadata {
            root_path: PathBuf::from("demo"),
            ..Default::default()
        },
        metrics: ScanMetrics::default(),
        artifacts: ScanArtifacts {
            diagnostics: vec![ScanDiagnostic {
                code: "workspace.package-scan-failed".to_string(),
                severity: DiagnosticSeverity::Warning,
                message: "Package scan failed; results are partial.".to_string(),
                path: Some(PathBuf::from("packages/api")),
                line: None,
            }],
            ..Default::default()
        },
    };

    let output =
        render_scan_summary(&summary, OutputFormat::Json).expect("failed to render json summary");
    let parsed: serde_json::Value =
        serde_json::from_str(&output).expect("output should be valid json");

    assert_eq!(
        parsed["diagnostics"][0]["code"],
        "workspace.package-scan-failed"
    );
    assert_eq!(parsed["diagnostics"][0]["severity"], "warning");
    assert_eq!(parsed["diagnostics"][0]["path"], "packages/api");
}
