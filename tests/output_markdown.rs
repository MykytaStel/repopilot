use repopilot::baseline::diff::{BaselineScanReport, BaselineStatus, FindingBaselineStatus};
use repopilot::findings::types::{Evidence, Finding, FindingCategory, Severity};
use repopilot::frameworks::ReactNativeArchitectureProfile;
use repopilot::output::{OutputFormat, render_baseline_scan_report, render_scan_summary};
use repopilot::scan::types::{
    ChangedFileCacheTelemetry, ChangedFileReasonSummary, HiddenSuggestionSummary, LanguageSummary,
    ScanArtifacts, ScanCacheTelemetry, ScanCacheTimings, ScanMetadata, ScanMetrics, ScanSummary,
};
use std::path::PathBuf;

#[test]
fn markdown_does_not_render_health_scores_without_an_assessment() {
    let summary = ScanSummary {
        metadata: ScanMetadata {
            root_path: PathBuf::from("empty"),
            ..Default::default()
        },
        ..Default::default()
    };

    let output = render_scan_summary(&summary, OutputFormat::Markdown)
        .expect("failed to render markdown report");

    assert!(output.contains("- **Assessment:** not assessed"));
    assert!(output.contains("## Decision"));
    assert!(output.contains("- **Decision:** `NOT ASSESSED`"));
    assert!(output.contains("- **Next action:** Expand the analyzable scope"));
    assert!(output.contains("- **Visible health:** not assessed"));
    assert!(output.contains("- **Maintainability:** not assessed"));
    assert!(!output.contains("- **Visible health:** 0/100"));
    assert!(!output.contains("- **Maintainability:** 100/100"));
}

#[test]
fn renders_markdown_scan_summary() {
    let summary = ScanSummary {
        metadata: ScanMetadata {
            root_path: PathBuf::from("demo-project"),
            ..Default::default()
        },
        metrics: ScanMetrics {
            files_analyzed: 2,
            directories_count: 1,
            non_empty_lines: 10,
            health_score: 95,
            maintainability_score: 77,
            languages: vec![
                LanguageSummary {
                    name: "Rust".to_string(),
                    files_analyzed: 1,
                    ..Default::default()
                },
                LanguageSummary {
                    name: "TypeScript".to_string(),
                    files_analyzed: 1,
                    ..Default::default()
                },
            ],
            raw_findings_count: 1,
            visible_findings_count: 1,
            ..Default::default()
        },
        artifacts: ScanArtifacts {
            findings: vec![Finding {
                id: "code-marker.todo.src/main.rs:7".to_string(),
                rule_id: "code-marker.todo".to_string(),
                recommendation: Finding::recommendation_for_rule_id("code-marker.todo"),
                title: "TODO marker found".to_string(),
                description: "A TODO marker was found in the codebase and should be reviewed."
                    .to_string(),
                category: FindingCategory::CodeQuality,
                severity: Severity::Low,
                confidence: Default::default(),
                evidence: vec![Evidence {
                    path: PathBuf::from("src/main.rs"),
                    line_start: 7,
                    line_end: None,
                    snippet: "// TODO: improve architecture".to_string(),
                }],
                workspace_package: None,
                docs_url: None,
                provenance: Default::default(),
                risk: Default::default(),
            }],
            ..Default::default()
        },
    };

    let output = render_scan_summary(&summary, OutputFormat::Markdown)
        .expect("failed to render markdown summary");

    assert!(output.contains("# RepoPilot Scan Report"));
    assert!(output.contains("## Decision"));
    assert!(output.contains("- **Decision:** `REVIEW`"));
    assert!(output.contains("- **Why:** Review the prioritized findings"));
    assert!(output.contains("- **Limits:** Static evidence covers only analyzed files"));
    assert!(output.contains("- **Next action:** Review the visible findings"));
    assert!(output.contains(&format!(
        "- **RepoPilot version:** {}",
        env!("CARGO_PKG_VERSION")
    )));
    assert!(output.contains("## Overview"));
    assert!(output.contains("- **Visible health:** 95/100"));
    assert!(output.contains("- **Maintainability:** 77/100"));
    assert!(output.contains("## Risk Summary"));
    assert!(output.contains("## Top Risk Clusters"));
    assert!(output.contains("## Top Rules"));
    assert!(output.contains("## Languages"));
    assert!(output.contains("## Findings Index"));
    assert!(output.contains("## Findings"));
    assert!(output.contains("### Code Quality"));
    assert!(output.contains("#### `code-marker.todo` (1)"));
    assert!(output.contains("| `code-marker.todo` | 1 | LOW |"));
    assert!(output.contains("| P3 | `src` | `code-marker.todo` | 1 | LOW | 0 |"));
    assert!(output.contains("`src/main.rs:7`"));
    assert!(output.contains("- **Path:** `demo-project`"));
    assert!(output.contains("- **Files analyzed:** 2"));
    assert!(output.contains("| Rust | 1 |"));
    assert!(output.contains("| TypeScript | 1 |"));
    assert!(output.contains("Evidence: `src/main.rs:7` - // TODO: improve architecture"));
    assert!(output.contains("Recommendation:"));
    assert!(output.contains("Convert the TODO into a tracked issue"));
    assert!(output.contains("Evidence basis: mixed source; file scope; preview rule; 1 location"));
    assert!(output.contains("Limits:"));
    assert!(output.contains("runtime behavior or user impact"));
    assert!(output.contains("Next action:"));
}

#[test]
fn renders_empty_markdown_sections() {
    let summary = ScanSummary {
        metadata: ScanMetadata {
            root_path: PathBuf::from("empty-project"),
            ..Default::default()
        },
        ..Default::default()
    };

    let output = render_scan_summary(&summary, OutputFormat::Markdown)
        .expect("failed to render markdown summary");

    assert!(output.contains("No languages detected."));
    assert!(output.contains("No findings found."));
    assert!(output.contains("No rules triggered."));
    // Non-RN project must not render the React Native architecture section
    assert!(!output.contains("### React Native"));
}

#[test]
fn markdown_clean_decision_is_pass_with_a_direct_next_action() {
    let summary = ScanSummary {
        metadata: ScanMetadata {
            root_path: PathBuf::from("clean-project"),
            ..Default::default()
        },
        metrics: ScanMetrics {
            files_analyzed: 1,
            ..Default::default()
        },
        ..Default::default()
    };

    let output = render_scan_summary(&summary, OutputFormat::Markdown)
        .expect("failed to render clean markdown summary");

    assert!(output.contains("- **Decision:** `PASS`"));
    assert!(output.contains("- **Why:** No visible findings require action"));
    assert!(output.contains("- **Next action:** Proceed with the normal review"));
}

#[test]
fn renders_react_native_architecture_section_when_profile_present() {
    let summary = ScanSummary {
        metadata: ScanMetadata {
            root_path: PathBuf::from("rn-project"),
            ..Default::default()
        },
        metrics: ScanMetrics {
            files_analyzed: 5,
            directories_count: 2,
            non_empty_lines: 100,
            ..Default::default()
        },
        artifacts: ScanArtifacts {
            react_native: Some(ReactNativeArchitectureProfile {
                detected: true,
                react_native_version: Some("0.73.0".to_string()),
                has_ios: true,
                has_android: true,
                has_metro_config: false,
                has_react_native_config: false,
                has_codegen_config: false,
                android_new_arch_enabled: Some(false),
                ios_new_arch_enabled: None,
                hermes_enabled: Some(true),
                android_gradle_properties_found: true,
                ios_podfile_found: false,
                ..ReactNativeArchitectureProfile::default()
            }),
            ..Default::default()
        },
    };

    let output = render_scan_summary(&summary, OutputFormat::Markdown)
        .expect("failed to render markdown summary");

    assert!(output.contains("### React Native"));
    assert!(output.contains("0.73.0"));
    assert!(output.contains("**iOS:** detected"));
    assert!(output.contains("**Android:** detected"));
    assert!(output.contains("**Android New Architecture:** disabled"));
    assert!(output.contains("**iOS New Architecture:** unknown"));
    assert!(output.contains("**Hermes:** enabled"));
    assert!(output.contains("**Codegen config:** missing"));
}

#[test]
fn react_native_section_absent_when_profile_is_none() {
    let summary = ScanSummary {
        metadata: ScanMetadata {
            root_path: PathBuf::from("web-project"),
            ..Default::default()
        },
        ..Default::default()
    };

    let output = render_scan_summary(&summary, OutputFormat::Markdown)
        .expect("failed to render markdown summary");

    assert!(!output.contains("### React Native"));
}

#[test]
fn markdown_output_includes_hidden_suggestion_breakdown() {
    let summary = ScanSummary {
        metadata: ScanMetadata {
            root_path: PathBuf::from("demo"),
            ..Default::default()
        },
        metrics: ScanMetrics {
            files_analyzed: 1,
            hidden_suggestions_count: 2,
            ..Default::default()
        },
        artifacts: ScanArtifacts {
            hidden_suggestions: vec![HiddenSuggestionSummary {
                intent: "testing-gap".to_string(),
                rule_id: "testing.source-without-test".to_string(),
                category: "testing".to_string(),
                reason: "testing gaps are hidden in the default profile".to_string(),
                count: 2,
            }],
            ..Default::default()
        },
    };

    let output = render_scan_summary(&summary, OutputFormat::Markdown)
        .expect("failed to render markdown summary");

    assert!(output.contains("- **Top hidden suggestions:**"));
    assert!(output.contains("- **Decision:** `PASS`"));
    assert!(output.contains("- **Limits:** Static evidence covers only analyzed files"));
    assert!(output.contains("- **Next action:** Run with `--profile strict`"));
    assert!(output.contains("`testing` / `testing-gap` / `testing.source-without-test`: 2"));
}

#[test]
fn markdown_output_includes_cache_telemetry() {
    let summary = ScanSummary {
        metadata: ScanMetadata {
            root_path: PathBuf::from("demo"),
            cache_telemetry: Some(cache_telemetry()),
            ..Default::default()
        },
        ..Default::default()
    };

    let output = render_scan_summary(&summary, OutputFormat::Markdown)
        .expect("failed to render markdown summary");

    assert!(output.contains("- **Cache:** 1 hit(s), 1 miss(es), 0 skipped (50% hit rate)"));
    assert!(output.contains("- **Changed file reasons:** modified (2)"));
    assert!(output.contains("- **Cache timing:** load 1ms; hash 2ms; lookup 3ms; reuse 4ms; miss scan 5ms; write 6ms; est. saved 7ms"));
    assert!(output.contains("`src/lib.rs`: hit (modified, unchanged-content-and-config)"));
}

#[test]
fn markdown_baseline_status_stays_aligned_for_duplicate_findings() {
    let report = duplicate_status_report();

    let output = render_baseline_scan_report(&report, OutputFormat::Markdown, None)
        .expect("failed to render baseline markdown");

    assert!(output.contains("- **Visible health:** 92/100"));
    assert!(output.contains("- **Maintainability:** 81/100"));

    let existing = output
        .find("Baseline: existing")
        .expect("existing status should render");
    let new = output
        .find("Baseline: new")
        .expect("new status should render");
    assert!(existing < new);
}

fn cache_telemetry() -> ScanCacheTelemetry {
    ScanCacheTelemetry {
        hits: 1,
        misses: 1,
        skipped: 0,
        hit_rate_percent: 50,
        changed_file_reasons: vec![ChangedFileReasonSummary {
            reason: "modified".to_string(),
            count: 2,
        }],
        changed_files: vec![ChangedFileCacheTelemetry {
            path: PathBuf::from("src/lib.rs"),
            change_reason: "modified".to_string(),
            cache_status: "hit".to_string(),
            cache_reason: "unchanged-content-and-config".to_string(),
        }],
        timings: ScanCacheTimings {
            load_us: 1_000,
            file_hash_us: 2_000,
            lookup_us: 3_000,
            hit_reuse_us: 4_000,
            miss_scan_us: 5_000,
            write_us: 6_000,
            estimated_time_saved_us: Some(7_000),
        },
        ..Default::default()
    }
}

fn duplicate_status_report() -> BaselineScanReport {
    BaselineScanReport {
        summary: ScanSummary {
            metadata: ScanMetadata {
                root_path: PathBuf::from("demo"),
                ..Default::default()
            },
            metrics: ScanMetrics {
                files_analyzed: 1,
                health_score: 92,
                maintainability_score: 81,
                ..Default::default()
            },
            artifacts: ScanArtifacts {
                findings: vec![
                    duplicate_finding("existing", 7),
                    duplicate_finding("new", 8),
                ],
                ..Default::default()
            },
        },
        baseline_path: None,
        findings: vec![
            FindingBaselineStatus {
                key: "existing".to_string(),
                status: BaselineStatus::Existing,
            },
            FindingBaselineStatus {
                key: "new".to_string(),
                status: BaselineStatus::New,
            },
        ],
        resolved: Vec::new(),
    }
}

fn duplicate_finding(id: &str, line: usize) -> Finding {
    Finding {
        id: id.to_string(),
        rule_id: "code-quality.long-function".to_string(),
        recommendation: Finding::recommendation_for_rule_id("code-quality.long-function"),
        title: "Duplicate-looking finding".to_string(),
        description: "Duplicate-looking finding for renderer status alignment.".to_string(),
        category: FindingCategory::CodeQuality,
        severity: Severity::Medium,
        confidence: Default::default(),
        evidence: vec![Evidence {
            path: PathBuf::from("src/lib.rs"),
            line_start: line,
            line_end: None,
            snippet: "fn duplicate() {}".to_string(),
        }],
        workspace_package: None,
        docs_url: None,
        provenance: Default::default(),
        risk: Default::default(),
    }
}
