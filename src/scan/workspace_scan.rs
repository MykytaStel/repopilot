use crate::findings::filter::recompute_summary_metrics;
use crate::findings::types::Finding;
use crate::findings::visibility::compute_maintainability_score;
use crate::risk::{apply_cluster_overlay, apply_workspace_hotspot_overlay, sort_findings};
use crate::scan::config::ScanConfig;
use crate::scan::scanner::scan_path_with_config;
use crate::scan::session::AnalysisSession;
use crate::scan::types::{
    LanguageSummary, ScanDiagnostic, ScanSummary, WorkspaceCoverageReason, WorkspacePackageCoverage,
};
use crate::scan::workspace::{WorkspacePackage, detect_workspace_packages};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

mod coverage;
use coverage::package_coverage;

pub fn scan_workspace_with_config(
    path: &Path,
    scan_config: &ScanConfig,
) -> io::Result<ScanSummary> {
    let plan = WorkspaceScanPlan::detect(path, scan_config);
    if plan.packages.is_empty() {
        let mut summary = scan_path_with_config(path, scan_config)?;
        summary.artifacts.diagnostics.push(
            ScanDiagnostic::warning(
                "workspace.no-packages",
                "--workspace was requested but no workspace packages were found; scanned as a single package",
            )
            .with_path(path),
        );
        return Ok(summary);
    }

    plan.execute()
}

pub fn scan_workspace_session(session: &AnalysisSession) -> io::Result<ScanSummary> {
    let plan = WorkspaceScanPlan::detect(session.analysis_path(), session.scan_config());
    if plan.packages.is_empty() {
        let mut summary = crate::scan::scanner::scan_session(session)?;
        summary.artifacts.diagnostics.push(
            ScanDiagnostic::warning(
                "workspace.no-packages",
                "--workspace was requested but no workspace packages were found; scanned as a single package",
            )
            .with_path(session.analysis_path()),
        );
        return Ok(summary);
    }

    plan.execute()
}

struct WorkspaceScanPlan<'a> {
    root: &'a Path,
    scan_config: &'a ScanConfig,
    packages: Vec<WorkspacePackage>,
}

struct PackageScanResult {
    name: String,
    root: PathBuf,
    result: io::Result<ScanSummary>,
}

impl<'a> WorkspaceScanPlan<'a> {
    fn detect(root: &'a Path, scan_config: &'a ScanConfig) -> Self {
        Self {
            root,
            scan_config,
            packages: detect_workspace_packages(root),
        }
    }

    fn execute(&self) -> io::Result<ScanSummary> {
        let wall_start = Instant::now();
        let mut merged = self.scan_root()?;
        let mut coverage = vec![package_coverage("root", Path::new("."), &merged, self.root)];

        for package in self.scan_packages() {
            match package.result {
                Ok(pkg_summary) => {
                    let package_path = workspace_relative_path(self.root, &package.root)
                        .map(PathBuf::from)
                        .unwrap_or_else(|| package.root.clone());
                    coverage.push(package_coverage(
                        &package.name,
                        &package_path,
                        &pkg_summary,
                        self.root,
                    ));
                    merge_package_summary(&mut merged, pkg_summary, &package.name);
                }
                Err(err) => {
                    merged.artifacts.diagnostics.push(ScanDiagnostic::warning(
                        "workspace.package-scan-failed",
                        format!("failed to scan workspace package '{}': {err}", package.name),
                    ));
                    coverage.push(WorkspacePackageCoverage {
                        name: package.name,
                        path: workspace_relative_path(self.root, &package.root)
                            .map(PathBuf::from)
                            .unwrap_or(package.root),
                        reasons: vec![WorkspaceCoverageReason {
                            code: "workspace.package-scan-failed".to_string(),
                            count: 1,
                            explanation:
                                "The package scan failed before file coverage could be assessed."
                                    .to_string(),
                            examples: Vec::new(),
                        }],
                        ..WorkspacePackageCoverage::default()
                    });
                }
            }
        }

        finalize_workspace_summary(&mut merged, wall_start);
        merged.artifacts.workspace_coverage = coverage;
        Ok(merged)
    }

    fn scan_root(&self) -> io::Result<ScanSummary> {
        let root_scan_config = workspace_root_config(self.scan_config, self.root, &self.packages);
        scan_path_with_config(self.root, &root_scan_config)
    }

    fn scan_packages(&self) -> Vec<PackageScanResult> {
        self.packages
            .par_iter()
            .map(|pkg| PackageScanResult {
                name: pkg.name.clone(),
                root: pkg.root.clone(),
                result: scan_path_with_config(&pkg.root, self.scan_config),
            })
            .collect()
    }
}

fn finalize_workspace_summary(merged: &mut ScanSummary, wall_start: Instant) {
    deduplicate_workspace_findings(&mut merged.artifacts.findings);
    apply_workspace_hotspot_overlay(&mut merged.artifacts.findings);
    apply_cluster_overlay(&mut merged.artifacts.findings);
    sort_findings(&mut merged.artifacts.findings);
    merged.metrics.maintainability_score =
        compute_maintainability_score(&merged.artifacts.findings, merged.metrics.non_empty_lines);
    recompute_summary_metrics(merged);
    merged.scan_duration_us = wall_start.elapsed().as_micros() as u64;
}

fn workspace_root_config(
    scan_config: &ScanConfig,
    root: &Path,
    packages: &[WorkspacePackage],
) -> ScanConfig {
    let mut config = scan_config.clone();
    for package in packages {
        if let Some(relative_path) = workspace_relative_path(root, &package.root) {
            config.ignored_paths.push(relative_path);
        }
    }
    config
}

fn workspace_relative_path(root: &Path, package_root: &Path) -> Option<String> {
    package_root
        .strip_prefix(root)
        .ok()
        .and_then(|path| path.to_str())
        .filter(|path| !path.is_empty())
        .map(|path| path.replace('\\', "/"))
}

fn merge_package_summary(merged: &mut ScanSummary, mut package: ScanSummary, package_name: &str) {
    for finding in &mut package.artifacts.findings {
        finding.workspace_package = Some(package_name.to_string());
    }

    merged.metrics.files_analyzed += package.metrics.files_analyzed;
    merged.metrics.files_discovered += package.metrics.files_discovered;
    merged.metrics.directories_count += package.metrics.directories_count;
    merged.metrics.non_empty_lines += package.metrics.non_empty_lines;
    merged.metrics.large_files_skipped += package.metrics.large_files_skipped;
    merged.metrics.files_skipped_low_signal += package.metrics.files_skipped_low_signal;
    merged.metrics.binary_files_skipped += package.metrics.binary_files_skipped;
    merged.metrics.files_skipped_by_limit += package.metrics.files_skipped_by_limit;
    merged.metrics.files_skipped_repopilotignore += package.metrics.files_skipped_repopilotignore;

    if merged.repopilotignore_path.is_none() {
        merged.repopilotignore_path = package.repopilotignore_path.clone();
    }
    merged.metrics.skipped_bytes = merged
        .metrics
        .skipped_bytes
        .saturating_add(package.metrics.skipped_bytes);
    merged.metrics.hidden_suggestions_count = merged
        .metrics
        .hidden_suggestions_count
        .saturating_add(package.metrics.hidden_suggestions_count);
    merged
        .artifacts
        .diagnostics
        .extend(package.artifacts.diagnostics);
    merge_language_summaries(&mut merged.metrics.languages, package.metrics.languages);
    merged.artifacts.findings.extend(package.artifacts.findings);
}

fn deduplicate_workspace_findings(findings: &mut Vec<Finding>) {
    let mut seen: HashSet<(String, std::path::PathBuf, usize)> = HashSet::new();
    findings.retain(|f| {
        let key = f
            .evidence
            .first()
            .map(|e| (f.rule_id.clone(), e.path.clone(), e.line_start))
            .unwrap_or_else(|| (f.rule_id.clone(), std::path::PathBuf::new(), 0));
        seen.insert(key)
    });
}

fn merge_language_summaries(target: &mut Vec<LanguageSummary>, source: Vec<LanguageSummary>) {
    let mut counts: HashMap<String, LanguageSummary> = target
        .drain(..)
        .map(|language| (language.name.clone(), language))
        .collect();

    for language in source {
        let merged = counts.entry(language.name.clone()).or_default();
        merged.name = language.name;
        merged.files_analyzed += language.files_analyzed;
        merged.files_skipped += language.files_skipped;
        merged.files_unsupported += language.files_unsupported;
        if merged.support_level.is_none() {
            merged.support_level = language.support_level;
        }
    }

    let mut merged: Vec<_> = counts.into_values().collect();
    merged.sort_by(|left, right| {
        right
            .files_analyzed
            .cmp(&left.files_analyzed)
            .then_with(|| left.name.cmp(&right.name))
    });

    *target = merged;
}
