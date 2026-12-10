use super::*;
use crate::review::ImpactPaths;
use crate::review::MergeReadinessRecord;
use crate::review::ReviewSignalGateResult;
use crate::review::decision::{ReviewDecision, derive_review_decision};
use crate::review::derive_readiness;
use crate::review::proof::{
    ChangeProof, EvidenceSummary, ProofReceipt, build_proof_receipt,
    derive_change_proof_from_review,
};
use crate::review::signals::BoundarySignal;
use crate::review::signals::tiered::TieredSignals;
use crate::review::symbol_impact::SymbolImpactMap;

#[derive(Debug, Serialize)]
pub struct ReviewJsonReport<'a> {
    pub schema_version: &'static str,
    pub repopilot_version: &'static str,
    pub report: ReportEnvelope,
    pub root_path: String,
    pub git_root: String,
    pub files_analyzed: usize,
    pub directories_count: usize,
    pub non_empty_lines: usize,
    pub changed_files: &'a [ChangedFile],
    pub blast_radius: Vec<String>,
    pub impact_paths: &'a ImpactPaths,
    pub merge_readiness: MergeReadinessRecord,
    pub change_proof: ChangeProof,
    /// Additive primary assessment shared by human and machine projections.
    pub decision: ReviewDecision,
    /// Additive evidence contract shared by machine and human projections.
    pub evidence: EvidenceSummary,
    /// Replayable proof receipt built from the same canonical ChangeProof.
    pub proof_receipt: ProofReceipt,
    pub boundary_signals: &'a [BoundarySignal],
    /// Boundary, behavioral, algorithmic, and taint signals grouped by tier.
    /// `boundary_signals` remains as a compatibility view and feeds the
    /// `definitely` tier.
    pub tiered_signals: &'a TieredSignals,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol_impact: Option<&'a SymbolImpactMap>,
    pub review_timings: crate::review::model::ReviewTimings,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scan_timings: Option<&'a ScanTimings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_graph_summary: Option<&'a ContextGraphSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_graph_cache: Option<&'a ContextGraphCacheInfo>,
    pub review: ReviewJsonMetadata,
    pub risk_summary: RiskSummary,
    pub raw_signal_quality: crate::findings::quality::SignalQualitySummary,
    pub visible_signal_quality: crate::findings::quality::SignalQualitySummary,
    pub signal_quality: crate::findings::quality::SignalQualitySummary,
    pub baseline: ReviewBaselineJsonMetadata,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ci_gate: Option<CiGateJsonMetadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_gate: Option<&'a ReviewSignalGateResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_feedback: Option<&'a LocalFeedbackReport>,
    #[serde(skip_serializing_if = "diagnostics_empty")]
    pub diagnostics: &'a [ScanDiagnostic],
    pub findings: Vec<ReviewJsonFinding<'a>>,
}

impl<'a> ReviewJsonReport<'a> {
    pub fn from_report(
        report: &'a ReviewReport,
        ci_gate: Option<&CiGateResult>,
        review_gate: Option<&'a ReviewSignalGateResult>,
    ) -> Self {
        let readiness = derive_readiness(
            report,
            ci_gate,
            review_gate,
            report.summary.artifacts.risk_delta.as_ref(),
        );
        let derived_proof = derive_change_proof_from_review(report, &readiness);
        let proof_receipt = build_proof_receipt(report, &derived_proof);
        let change_proof = proof_receipt.proof.clone();
        let evidence = proof_receipt.evidence.clone();
        let decision =
            derive_review_decision(report, &change_proof, &readiness, ci_gate, review_gate);
        Self {
            schema_version: SCAN_REPORT_SCHEMA_VERSION,
            repopilot_version: REPOPILOT_VERSION,
            report: ReportEnvelope::review(),
            root_path: report.summary.root_path.to_string_lossy().to_string(),
            git_root: report.repo_root.to_string_lossy().to_string(),
            files_analyzed: report.summary.metrics.files_analyzed,
            directories_count: report.summary.metrics.directories_count,
            non_empty_lines: report.summary.metrics.non_empty_lines,
            changed_files: &report.changed_files,
            blast_radius: report
                .blast_radius
                .iter()
                .map(|path| path.to_string_lossy().to_string())
                .collect(),
            impact_paths: &report.impact_paths,
            merge_readiness: readiness,
            change_proof,
            decision,
            evidence,
            proof_receipt,
            boundary_signals: &report.boundary_signals,
            tiered_signals: &report.tiered_signals,
            symbol_impact: report.symbol_impact.as_ref(),
            review_timings: report.timings,
            scan_timings: report.summary.scan_timings.as_ref(),
            context_graph_summary: report.summary.artifacts.context_graph_summary.as_ref(),
            context_graph_cache: report.summary.artifacts.context_graph_cache.as_ref(),
            review: ReviewJsonMetadata {
                in_diff_findings: report.in_diff_count(),
                out_of_diff_findings: report.out_of_diff_count(),
                new_in_diff_findings: report.new_in_diff_count(),
                existing_in_diff_findings: report.existing_in_diff_count(),
                boundary_signals: report.boundary_signals.len(),
                boundary_missing_test: report.boundary_missing_test,
                impact_path_depth: report.impact_paths.depth,
                affected_files: report.impact_paths.affected_surface.impacted_files,
                affected_directories: report
                    .impact_paths
                    .affected_surface
                    .affected_directories
                    .len(),
                tiered_signals: TierCounts {
                    definitely: report.tiered_signals.definitely.len(),
                    maybe: report.tiered_signals.maybe.len(),
                    noise: report.tiered_signals.noise.len(),
                    total: report.tiered_signals.total(),
                },
                severity_counts: report.severity_counts(),
            },
            risk_summary: RiskSummary::from_findings(&report.summary.artifacts.findings),
            raw_signal_quality: report.summary.artifacts.raw_signal_quality.clone(),
            visible_signal_quality: report.summary.artifacts.visible_signal_quality.clone(),
            signal_quality: report.summary.artifacts.signal_quality.clone(),
            baseline: ReviewBaselineJsonMetadata {
                path: report
                    .baseline_path
                    .as_ref()
                    .map(|path| path.to_string_lossy().to_string()),
            },
            ci_gate: ci_gate.map(CiGateJsonMetadata::from),
            review_gate,
            local_feedback: report.summary.local_feedback.as_ref(),
            diagnostics: &report.summary.artifacts.diagnostics,
            findings: report
                .summary
                .artifacts
                .findings
                .iter()
                .enumerate()
                .map(|(index, finding)| ReviewJsonFinding {
                    record: FindingRecord::new(finding),
                    in_diff: report
                        .finding_status(index)
                        .map(|status| status.in_diff)
                        .unwrap_or(false),
                    baseline_status: report
                        .finding_status(index)
                        .and_then(|status| status.baseline_status),
                })
                .collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ReviewJsonMetadata {
    pub in_diff_findings: usize,
    pub out_of_diff_findings: usize,
    pub new_in_diff_findings: usize,
    pub existing_in_diff_findings: usize,
    pub boundary_signals: usize,
    pub boundary_missing_test: bool,
    pub impact_path_depth: usize,
    pub affected_files: usize,
    pub affected_directories: usize,
    pub tiered_signals: TierCounts,
    pub severity_counts: SeverityCounts,
}

/// Per-tier signal counts, mirroring `TieredSignals`, for a quick summary
/// without walking the full `tiered_signals` arrays.
#[derive(Debug, Serialize)]
pub struct TierCounts {
    pub definitely: usize,
    pub maybe: usize,
    pub noise: usize,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct ReviewBaselineJsonMetadata {
    pub path: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ReviewJsonFinding<'a> {
    #[serde(flatten)]
    pub record: FindingRecord<'a>,
    pub in_diff: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline_status: Option<BaselineStatus>,
}
