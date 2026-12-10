use super::blast_radius::compute_blast_radius_with_importers;
use super::content_signals::ContentToggles;
use super::impact::compute_impact_paths_with_importers;
use super::signal_pass::detect_review_signals;
use crate::baseline::Baseline;
use crate::baseline::{
    BaselineScanReport, BaselineStatus, all_findings_new, diff_summary_against_baseline,
    normalized_relative_path, stable_finding_key,
};
use crate::config::model::RepoPilotConfig;
use crate::findings::types::{Evidence, Finding, FindingCategory};
use crate::review::diff::review_target::pin_review_target;
use crate::review::diff::{ChangedFile, OwnedDiffTarget, load_changed_files, resolve_git_root};
use crate::review::feedback::apply_review_feedback;
use crate::review::model::{ReviewFindingStatus, ReviewReport, ReviewTimings};
use crate::review::ownership::{OwnershipIndex, OwnershipSummary};
use crate::review::paths::normalized_review_path;
use crate::review::signals::{BoundarySignal, composites, tiered};
use crate::review::symbol_impact::for_review;
use crate::review::verification::VerificationPolicy;
use crate::risk::{apply_blast_radius_overlay, apply_review_overlay};
use crate::scan::session::AnalysisSession;
use crate::scan::types::ScanSummary;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ReviewInput {
    pub repo_root: PathBuf,
    pub target: OwnedDiffTarget,
    pub changed_files: Vec<ChangedFile>,
}

pub fn load_review_input(
    scan_path: &Path,
    base: Option<&str>,
    head: Option<&str>,
) -> Result<ReviewInput, crate::review::diff::GitDiffError> {
    load_review_input_with_target(scan_path, OwnedDiffTarget::from_refs(base, head))
}

pub fn load_review_input_since(
    scan_path: &Path,
    base: &str,
) -> Result<ReviewInput, crate::review::diff::GitDiffError> {
    load_review_input_with_target(
        scan_path,
        OwnedDiffTarget::SinceRef {
            base: base.to_string(),
        },
    )
}

fn load_review_input_with_target(
    scan_path: &Path,
    target: OwnedDiffTarget,
) -> Result<ReviewInput, crate::review::diff::GitDiffError> {
    let repo_root = resolve_git_root(scan_path)?;
    let target = pin_review_target(&repo_root, target)?;
    let pathspec = pathspec_for_scan_path(scan_path, &repo_root);
    let changed_files = load_changed_files(&repo_root, target.as_borrowed(), pathspec.as_deref())?;
    Ok(ReviewInput {
        repo_root,
        target,
        changed_files,
    })
}

pub fn build_review_report(
    summary: ScanSummary,
    scan_path: &Path,
    base: Option<&str>,
    head: Option<&str>,
    baseline: Option<(&Baseline, PathBuf)>,
    config: &RepoPilotConfig,
) -> Result<ReviewReport, crate::review::diff::GitDiffError> {
    let input = load_review_input(scan_path, base, head)?;
    build_review_report_from_input(summary, input, baseline, config)
}

/// Build a review report for everything changed since `base` — commits on top of
/// it *and* uncommitted working-tree edits (`git diff <base>`). This is the
/// `review --since-snapshot` path: `base` is the `HEAD` sha recorded by
/// `repopilot snapshot` before an agent run.
pub fn build_review_report_since(
    summary: ScanSummary,
    scan_path: &Path,
    base: &str,
    baseline: Option<(&Baseline, PathBuf)>,
    config: &RepoPilotConfig,
) -> Result<ReviewReport, crate::review::diff::GitDiffError> {
    let input = load_review_input_since(scan_path, base)?;
    build_review_report_from_input(summary, input, baseline, config)
}

pub fn build_review_report_from_session(
    summary: ScanSummary,
    input: ReviewInput,
    baseline: Option<(&Baseline, PathBuf)>,
    session: &AnalysisSession,
) -> Result<ReviewReport, crate::review::diff::GitDiffError> {
    let revisions = crate::review::revisions::resolve_revisions(&input.repo_root, &input.target);
    let mut report =
        build_review_report_from_input(summary, input, baseline, session.repo_config())?;
    report.analysis_revision = Some(session.revision().id().to_string());
    report.revisions = revisions;
    Ok(report)
}

pub fn build_review_report_from_input(
    summary: ScanSummary,
    input: ReviewInput,
    baseline: Option<(&Baseline, PathBuf)>,
    config: &RepoPilotConfig,
) -> Result<ReviewReport, crate::review::diff::GitDiffError> {
    let ReviewInput {
        repo_root,
        target,
        changed_files,
    } = input;
    let symbol_impact = for_review(&repo_root, target.as_borrowed(), &changed_files, &summary);
    let (boundary_signals, content_signals) = detect_review_signals(
        &repo_root,
        target.as_borrowed(),
        &changed_files,
        &config.security_boundary,
        ContentToggles {
            behavioral: config.behavioral.enabled,
            algorithmic: config.algorithmic.enabled,
            taint: config.taint.enabled,
        },
        summary.artifacts.coupling_graph.as_ref(),
    );

    let baseline_report = match baseline {
        Some((baseline, baseline_path)) => {
            diff_summary_against_baseline(summary, baseline, baseline_path)
        }
        None => all_findings_new(summary),
    };

    let mut report = classify_findings(
        baseline_report,
        repo_root,
        changed_files,
        boundary_signals,
        content_signals,
        symbol_impact,
        config.review.impact_path_depth,
    );
    report.intent.critical_paths = config.review.critical_paths.clone();
    report.verification_policy = VerificationPolicy::from_configs(&config.verification.checks);
    Ok(report)
}

fn classify_findings(
    baseline_report: BaselineScanReport,
    repo_root: PathBuf,
    changed_files: Vec<ChangedFile>,
    mut boundary_signals: Vec<BoundarySignal>,
    content_signals: super::content_signals::ContentSignals,
    symbol_impact: Option<crate::review::symbol_impact::SymbolImpactMap>,
    impact_path_depth: usize,
) -> ReviewReport {
    let mut summary = baseline_report.summary;
    let importers = summary
        .artifacts
        .coupling_graph
        .as_ref()
        .map(|graph| composites::build_importers_by_target(graph, &repo_root));
    let empty_importers = Default::default();
    let index = importers.as_ref().unwrap_or(&empty_importers);
    let blast_radius = compute_blast_radius_with_importers(&repo_root, &changed_files, index);
    let impact_paths =
        compute_impact_paths_with_importers(&repo_root, &changed_files, impact_path_depth, index);
    let ownership_discovery = OwnershipIndex::discover(&repo_root);
    let ownership =
        OwnershipSummary::for_impact(&changed_files, &impact_paths, &ownership_discovery.index);
    if let Some(index) = &importers {
        composites::enrich_blast_radius_with_importers(&mut boundary_signals, index, &repo_root);
    }
    let boundary_missing_test =
        composites::missing_test_for_code_boundary(&boundary_signals, &changed_files);

    let mut tiered_signals = tiered::build_tiered_with_api_contract(
        &boundary_signals,
        &content_signals.behavioral,
        &content_signals.algorithmic,
        &content_signals.taint,
        &content_signals.api_contract,
        &content_signals.integrity,
        &changed_files,
    );
    if let Some(importers) = &importers {
        tiered::enrich_blast_radius_with_importers(&mut tiered_signals, importers, &repo_root);
    }
    apply_review_feedback(&mut tiered_signals, &mut summary, &repo_root);

    let mut findings: Vec<ReviewFindingStatus> = summary
        .artifacts
        .findings
        .iter()
        .enumerate()
        .map(|(index, finding)| ReviewFindingStatus {
            key: stable_finding_key(finding, &summary.root_path),
            in_diff: finding_is_in_diff(finding, &repo_root, &changed_files),
            baseline_status: Some(
                baseline_report
                    .findings
                    .get(index)
                    .map(|finding| finding.status)
                    .unwrap_or(BaselineStatus::New),
            ),
        })
        .collect();
    let in_diff = findings
        .iter()
        .map(|status| status.in_diff)
        .collect::<Vec<_>>();
    apply_review_overlay(&mut summary.artifacts.findings, &in_diff);
    apply_blast_radius_overlay(&mut summary.artifacts.findings, &repo_root, &blast_radius);
    sort_findings_with_review_status(&mut summary.artifacts.findings, &mut findings);

    ReviewReport {
        analysis_revision: None,
        revisions: Default::default(),
        summary,
        repo_root,
        baseline_path: baseline_report.baseline_path,
        changed_files,
        blast_radius,
        impact_paths,
        symbol_impact,
        ownership,
        ownership_diagnostics: ownership_discovery.diagnostics,
        boundary_signals,
        boundary_missing_test,
        tiered_signals,
        timings: ReviewTimings {
            integrity_us: content_signals.integrity_us,
            ..Default::default()
        },
        verification_policy: Default::default(),
        verification: Vec::new(),
        intent: Default::default(),
        findings,
    }
}

fn sort_findings_with_review_status(
    findings: &mut Vec<Finding>,
    statuses: &mut Vec<ReviewFindingStatus>,
) {
    let mut paired = findings
        .drain(..)
        .zip(statuses.drain(..))
        .collect::<Vec<_>>();
    paired.sort_by(|(left, _), (right, _)| crate::risk::compare_findings(left, right));
    for (finding, status) in paired {
        findings.push(finding);
        statuses.push(status);
    }
}

fn finding_is_in_diff(finding: &Finding, repo_root: &Path, changed_files: &[ChangedFile]) -> bool {
    finding.evidence.iter().any(|evidence| {
        let evidence_path = normalized_relative_path(&evidence.path, repo_root);
        changed_files.iter().any(|changed_file| {
            if changed_file.path_string() != evidence_path {
                return false;
            }

            changed_file.contains_line(evidence.line_start)
                || is_file_level_architecture_evidence(finding, evidence)
        })
    })
}

fn is_file_level_architecture_evidence(finding: &Finding, evidence: &Evidence) -> bool {
    finding.category == FindingCategory::Architecture
        && evidence.line_start == 1
        && evidence.line_end.is_none()
}

fn pathspec_for_scan_path(scan_path: &Path, repo_root: &Path) -> Option<String> {
    // A relative scan path is relative to the working directory, not to the
    // repository root (e.g. `review checkout` run from the checkout's parent).
    let scan_path = scan_path
        .canonicalize()
        .unwrap_or_else(|_| scan_path.to_path_buf());
    let relative = normalized_review_path(&scan_path, repo_root)
        .to_string_lossy()
        .to_string();

    if relative == "." || relative.is_empty() {
        None
    } else {
        Some(relative)
    }
}
