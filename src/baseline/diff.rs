use crate::baseline::key::{normalized_relative_path, stable_finding_key};
use crate::baseline::model::{Baseline, BaselineFinding};
use crate::findings::filter::{FindingFilter, recompute_summary_metrics};
use crate::findings::types::Finding;
use crate::risk::apply_baseline_overlay;
use crate::scan::types::{ScanMode, ScanSummary};
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BaselineStatus {
    New,
    Existing,
}

impl BaselineStatus {
    pub fn lowercase_label(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Existing => "existing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FindingBaselineStatus {
    pub key: String,
    pub status: BaselineStatus,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BaselineScanReport {
    pub summary: ScanSummary,
    pub baseline_path: Option<PathBuf>,
    pub findings: Vec<FindingBaselineStatus>,
    /// Baseline findings absent from this scan: present when the baseline was
    /// created, gone now. Empty when there is no baseline (`all_findings_new`).
    pub resolved: Vec<BaselineFinding>,
}

impl BaselineScanReport {
    pub fn new_count(&self) -> usize {
        self.findings
            .iter()
            .filter(|finding| finding.status == BaselineStatus::New)
            .count()
    }

    pub fn existing_count(&self) -> usize {
        self.findings
            .iter()
            .filter(|finding| finding.status == BaselineStatus::Existing)
            .count()
    }

    pub fn resolved_count(&self) -> usize {
        self.resolved.len()
    }

    pub fn finding_status(&self, index: usize) -> BaselineStatus {
        self.findings
            .get(index)
            .map(|finding| finding.status)
            .unwrap_or(BaselineStatus::New)
    }

    pub fn findings_with_status(&self, status: BaselineStatus) -> Vec<&Finding> {
        self.summary
            .artifacts
            .findings
            .iter()
            .enumerate()
            .filter_map(|(index, finding)| {
                (self.finding_status(index) == status).then_some(finding)
            })
            .collect()
    }

    pub fn apply_filter(&mut self, filter: &FindingFilter) {
        self.retain_findings(|finding| filter.matches(finding));
    }

    pub fn retain_findings<F>(&mut self, mut keep: F)
    where
        F: FnMut(&Finding) -> bool,
    {
        let mut paired = self
            .summary
            .artifacts
            .findings
            .drain(..)
            .zip(self.findings.drain(..))
            .collect::<Vec<_>>();

        paired.retain(|(finding, _)| keep(finding));

        for (finding, status) in paired {
            self.summary.artifacts.findings.push(finding);
            self.findings.push(status);
        }

        recompute_summary_metrics(&mut self.summary);
    }
}

pub fn diff_summary_against_baseline(
    mut summary: ScanSummary,
    baseline: &Baseline,
    baseline_path: PathBuf,
) -> BaselineScanReport {
    let (mut findings, mut resolved) = match_findings(&summary, baseline);
    // Absence from an incomplete scan is not evidence of resolution.
    // Until coverage is available per baseline occurrence, fail closed.
    if summary.mode != ScanMode::Full
        || summary.has_error_diagnostics()
        || summary.metrics.files_skipped_by_limit > 0
        || summary.metrics.large_files_skipped > 0
    {
        resolved.clear();
    }
    let root_path = summary.root_path.clone();
    apply_baseline_overlay(
        &mut summary.artifacts.findings,
        &findings,
        root_path.as_path(),
    );
    sort_findings_with_status(&mut summary.artifacts.findings, &mut findings);

    BaselineScanReport {
        summary,
        baseline_path: Some(baseline_path),
        findings,
        resolved,
    }
}

pub fn all_findings_new(mut summary: ScanSummary) -> BaselineScanReport {
    let root_path = summary.root_path.clone();
    let mut findings: Vec<FindingBaselineStatus> = summary
        .artifacts
        .findings
        .iter()
        .map(|finding| FindingBaselineStatus {
            key: stable_finding_key(finding, &root_path),
            status: BaselineStatus::New,
        })
        .collect();
    apply_baseline_overlay(
        &mut summary.artifacts.findings,
        &findings,
        root_path.as_path(),
    );
    sort_findings_with_status(&mut summary.artifacts.findings, &mut findings);

    BaselineScanReport {
        summary,
        baseline_path: None,
        findings,
        resolved: Vec::new(),
    }
}

/// Match each baseline occurrence at most once, preferring exact keys globally
/// before using the legacy descriptor fallback.
fn match_findings(
    summary: &ScanSummary,
    baseline: &Baseline,
) -> (Vec<FindingBaselineStatus>, Vec<BaselineFinding>) {
    let root = summary.root_path.as_path();
    let mut keys: HashMap<&str, VecDeque<usize>> = HashMap::new();
    for (index, finding) in baseline.findings.iter().enumerate() {
        keys.entry(finding.key.as_str()).or_default().push_back(index);
    }

    let mut consumed = vec![false; baseline.findings.len()];
    let mut statuses = Vec::with_capacity(summary.artifacts.findings.len());
    for finding in &summary.artifacts.findings {
        let key = stable_finding_key(finding, root);
        let status = if let Some(index) = keys
            .get_mut(key.as_str())
            .and_then(VecDeque::pop_front)
        {
            consumed[index] = true;
            BaselineStatus::Existing
        } else {
            BaselineStatus::New
        };
        statuses.push(FindingBaselineStatus { key, status });
    }

    let mut legacy: HashMap<BaselineDescriptor, VecDeque<usize>> = HashMap::new();
    for (index, finding) in baseline.findings.iter().enumerate() {
        if !consumed[index] && is_legacy_line_key(&finding.key) {
            legacy
                .entry(BaselineDescriptor::from_baseline_finding(finding))
                .or_default()
                .push_back(index);
        }
    }
    for (finding, status) in summary.artifacts.findings.iter().zip(&mut statuses) {
        if status.status == BaselineStatus::New {
            let descriptor = BaselineDescriptor::from_finding(finding, root);
            if let Some(index) = legacy.get_mut(&descriptor).and_then(VecDeque::pop_front) {
                consumed[index] = true;
                status.status = BaselineStatus::Existing;
            }
        }
    }

    let resolved = baseline
        .findings
        .iter()
        .zip(consumed)
        .filter(|(_, matched)| !matched)
        .map(|(finding, _)| finding.clone())
        .collect();
    (statuses, resolved)
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct BaselineDescriptor {
    rule_id: String,
    path: String,
    message: String,
}

impl BaselineDescriptor {
    fn from_baseline_finding(finding: &BaselineFinding) -> Self {
        Self {
            rule_id: finding.rule_id.clone(),
            path: clean_baseline_path(&finding.path),
            message: finding.message.clone(),
        }
    }

    fn from_finding(finding: &Finding, root: &Path) -> Self {
        let path = finding
            .evidence
            .first()
            .map(|evidence| normalized_relative_path(&evidence.path, root))
            .unwrap_or_else(|| ".".to_string());

        Self {
            rule_id: finding.rule_id.clone(),
            path: clean_baseline_path(&path),
            message: finding.title.clone(),
        }
    }
}

fn is_legacy_line_key(key: &str) -> bool {
    let Some((_, suffix)) = key.rsplit_once(':') else {
        return false;
    };

    if let Some((start, end)) = suffix.split_once('-') {
        return parse_positive_usize(start) && parse_positive_usize(end);
    }

    parse_positive_usize(suffix)
}

fn parse_positive_usize(value: &str) -> bool {
    value.parse::<usize>().is_ok_and(|parsed| parsed > 0)
}

fn clean_baseline_path(path: &str) -> String {
    let path = path.replace('\\', "/");
    let path = path.trim_start_matches("./");

    if path.is_empty() {
        ".".to_string()
    } else {
        path.to_string()
    }
}

fn sort_findings_with_status(
    findings: &mut Vec<Finding>,
    statuses: &mut Vec<FindingBaselineStatus>,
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

#[cfg(test)]
mod tests;
