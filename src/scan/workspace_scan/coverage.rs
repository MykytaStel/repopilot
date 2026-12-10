use crate::review::paths::normalized_review_path;
use crate::scan::types::{
    ScanMetrics, ScanSummary, WorkspaceCoverageReason, WorkspacePackageCoverage,
};
use std::path::{Path, PathBuf};

pub(super) fn package_coverage(
    name: &str,
    path: &Path,
    summary: &ScanSummary,
    workspace_root: &Path,
) -> WorkspacePackageCoverage {
    let metrics = &summary.metrics;
    let files_skipped = metrics
        .large_files_skipped
        .saturating_add(metrics.files_skipped_low_signal)
        .saturating_add(metrics.binary_files_skipped)
        .saturating_add(metrics.files_skipped_by_limit);
    let files_unsupported = metrics
        .languages
        .iter()
        .map(|language| language.files_unsupported)
        .sum();
    WorkspacePackageCoverage {
        name: name.to_string(),
        path: path.to_path_buf(),
        files_discovered: metrics.files_discovered,
        files_analyzed: metrics.files_analyzed,
        files_skipped,
        files_unsupported,
        low_signal_skipped: metrics.files_skipped_low_signal,
        large_files_skipped: metrics.large_files_skipped,
        binary_files_skipped: metrics.binary_files_skipped,
        max_files_skipped: metrics.files_skipped_by_limit,
        repopilotignore_skipped: metrics.files_skipped_repopilotignore,
        languages: metrics.languages.clone(),
        reasons: coverage_reasons(summary, workspace_root),
    }
}

fn coverage_reasons(summary: &ScanSummary, workspace_root: &Path) -> Vec<WorkspaceCoverageReason> {
    let mut reasons = Vec::new();
    if let Some(reason) = low_signal_reason(&summary.metrics) {
        reasons.push(reason);
    }
    if let Some(reason) = parse_failure_reason(summary, workspace_root) {
        reasons.push(reason);
    }
    if let Some(reason) = unresolved_import_reason(summary, workspace_root) {
        reasons.push(reason);
    }
    reasons
}

fn low_signal_reason(metrics: &ScanMetrics) -> Option<WorkspaceCoverageReason> {
    (metrics.files_skipped_low_signal > 0).then(|| WorkspaceCoverageReason {
            code: "scan.low-signal-policy".to_string(),
            count: metrics.files_skipped_low_signal,
            explanation: "Tests, fixtures, examples, and generated files are skipped by default for per-file audits; use --include-low-signal to include them.".to_string(),
            examples: Vec::new(),
        })
}

fn parse_failure_reason(
    summary: &ScanSummary,
    workspace_root: &Path,
) -> Option<WorkspaceCoverageReason> {
    let parse_diagnostics = summary
        .artifacts
        .diagnostics
        .iter()
        .filter(|diagnostic| {
            diagnostic.code.contains("syntax") || diagnostic.code.contains("parse")
        })
        .collect::<Vec<_>>();
    (!parse_diagnostics.is_empty()).then(|| WorkspaceCoverageReason {
        code: "scan.parse-failure".to_string(),
        count: parse_diagnostics.len(),
        explanation: "A parser reported syntax errors, so language-aware checks may have incomplete evidence for these files.".to_string(),
        examples: diagnostic_examples(
            parse_diagnostics
                .into_iter()
                .filter_map(|item| item.path.as_deref())
                .map(|item| normalized_review_path(item, workspace_root)),
        ),
    })
}

fn unresolved_import_reason(
    summary: &ScanSummary,
    workspace_root: &Path,
) -> Option<WorkspaceCoverageReason> {
    let unresolved_findings = summary
        .artifacts
        .findings
        .iter()
        .filter(|finding| finding.rule_id == "architecture.unresolved-local-import")
        .collect::<Vec<_>>();
    (!unresolved_findings.is_empty()).then(|| WorkspaceCoverageReason {
        code: "scan.unresolved-local-import".to_string(),
        count: unresolved_findings.len(),
        explanation: "A relative import did not resolve to a scanned file; check the path, extension/index rules, and workspace boundary.".to_string(),
        examples: diagnostic_examples(unresolved_findings.into_iter().filter_map(|finding| {
            finding
                .evidence
                .first()
                .map(|evidence| normalized_review_path(&evidence.path, workspace_root))
        })),
    })
}

fn diagnostic_examples(paths: impl Iterator<Item = PathBuf>) -> Vec<PathBuf> {
    let mut paths = paths.collect::<Vec<_>>();
    paths.sort();
    paths.dedup();
    paths.truncate(3);
    paths
}
