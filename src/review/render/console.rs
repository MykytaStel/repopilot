use crate::baseline::gate::CiGateResult;
use crate::findings::types::Finding;
use crate::output::{DetailLevel, FindingRenderLimit};
use crate::review::ReviewSignalGateResult;
use crate::review::model::ReviewReport;
use crate::review::render::ReviewRenderOptions;
use crate::review::render::helpers::{
    verification_diagnostics_evidence, verification_duration_evidence,
};
use crate::review::signals::tiered::ReviewSignal;
use crate::verification::VerificationStatus;

const REVIEW_SIGNAL_DETAIL_LIMIT: usize = 20;

mod header;
mod inventory;
mod verdict;
mod weakened;

pub fn render_console(report: &ReviewReport, ci_gate: Option<&CiGateResult>) -> String {
    render_console_with_options(report, ci_gate, None, ReviewRenderOptions::full())
}

pub fn render_console_with_options(
    report: &ReviewReport,
    ci_gate: Option<&CiGateResult>,
    review_gate: Option<&ReviewSignalGateResult>,
    options: ReviewRenderOptions,
) -> String {
    let mut output = String::new();
    header::render(
        &mut output,
        report,
        ci_gate,
        review_gate,
        options.detail == DetailLevel::Full,
    );

    if options.detail == DetailLevel::Summary {
        return output;
    }

    render_console_details(&mut output, report, options);
    output
}

fn render_console_details(
    output: &mut String,
    report: &ReviewReport,
    options: ReviewRenderOptions,
) {
    inventory::render_changed_files(output, report, options.detail);

    if options.detail == DetailLevel::Full {
        render_blast_radius(output, report);
        render_impact_paths(output, report);
    }
    render_tiered_signals(output, report, options.detail);
    if let Some(map) = &report.symbol_impact {
        super::symbol_impact_render::render_console(output, map, options.detail);
    }
    render_findings_group(
        output,
        "In-diff findings",
        &report.in_diff_findings(),
        options.detail,
        options.findings_limit,
    );
    if options.detail == DetailLevel::Full {
        render_findings_group(
            output,
            "Out-of-diff findings",
            &report.out_of_diff_findings(),
            options.detail,
            options.findings_limit,
        );
    }

    render_verification(output, report);

    inventory::render_detail_hint(output, report, options.detail);
}

fn render_verification(output: &mut String, report: &ReviewReport) {
    if report.verification.is_empty() {
        return;
    }
    output.push_str("\nVerification:\n");
    for outcome in &report.verification {
        let duration = verification_duration_evidence(outcome);
        let timing = if outcome.reused {
            format!("cached; {duration}")
        } else {
            duration
        };
        output.push_str(&format!(
            "  - {}: {} ({})\n",
            outcome.check_id,
            verification_status_label(outcome.status),
            timing
        ));
        if !outcome.stdout_excerpt.is_empty() {
            output.push_str(&format!(
                "    stdout: {}\n",
                outcome.stdout_excerpt.trim_end()
            ));
        }
        if !outcome.stderr_excerpt.is_empty() {
            output.push_str(&format!(
                "    stderr: {}\n",
                outcome.stderr_excerpt.trim_end()
            ));
        }
        if let Some(diagnostics) = verification_diagnostics_evidence(outcome) {
            output.push_str(&format!("    diagnostics: {diagnostics}\n"));
        }
        if !outcome.revision_compatible {
            output.push_str("    workspace revision changed; evidence is incompatible\n");
        }
    }
}

fn verification_status_label(status: VerificationStatus) -> &'static str {
    match status {
        VerificationStatus::Passed => "PASSED",
        VerificationStatus::Failed => "FAILED",
        VerificationStatus::TimedOut => "TIMED OUT",
        VerificationStatus::Unavailable => "UNAVAILABLE",
        VerificationStatus::Cancelled => "CANCELLED",
        VerificationStatus::Skipped => "SKIPPED",
    }
}

fn render_blast_radius(output: &mut String, report: &ReviewReport) {
    if report.blast_radius.is_empty() {
        return;
    }

    output.push_str("\nBlast radius:\n");
    output.push_str("  The following files import changed files and may need extra review:\n");

    for path in &report.blast_radius {
        output.push_str(&format!("  - {}\n", path.display()));
    }
}

/// Bounded-depth dependency impact: per changed file, its direct and
/// transitive dependents up to the configured depth, plus a rolled-up
/// affected-surface summary. Additive to (and independent of) blast radius.
fn render_impact_paths(output: &mut String, report: &ReviewReport) {
    let impact = &report.impact_paths;
    if impact.files.is_empty() {
        return;
    }

    output.push_str("\nImpact paths [preview]:\n");
    output.push_str(&format!(
        "  {} file(s) across {} director{} may be affected (depth {}):\n",
        impact.affected_surface.impacted_files,
        impact.affected_surface.affected_directories.len(),
        if impact.affected_surface.affected_directories.len() == 1 {
            "y"
        } else {
            "ies"
        },
        impact.depth,
    ));

    let mut remaining = REVIEW_SIGNAL_DETAIL_LIMIT;
    for file_impact in &impact.files {
        if !render_impact_file(output, file_impact, &mut remaining) {
            return;
        }
    }
}

fn render_impact_file(
    output: &mut String,
    file_impact: &crate::review::impact::FileImpact,
    remaining: &mut usize,
) -> bool {
    output.push_str(&format!("  - {}\n", file_impact.path.display()));
    for dependent in &file_impact.direct_dependents {
        if !render_impact_dependent(output, "direct", dependent, remaining) {
            return false;
        }
    }
    for dependent in &file_impact.transitive_dependents {
        if !render_impact_dependent(output, "transitive", dependent, remaining) {
            return false;
        }
    }
    for route in &file_impact.routes {
        if !render_impact_route(output, route, remaining) {
            return false;
        }
    }
    true
}

fn render_impact_dependent(
    output: &mut String,
    label: &str,
    dependent: &std::path::Path,
    remaining: &mut usize,
) -> bool {
    if *remaining == 0 {
        output.push_str("    ... (truncated)\n");
        return false;
    }
    output.push_str(&format!("      {label}: {}\n", dependent.display()));
    *remaining -= 1;
    true
}

fn render_impact_route(
    output: &mut String,
    route: &crate::review::impact::ImpactRoute,
    remaining: &mut usize,
) -> bool {
    if *remaining == 0 {
        output.push_str("    ... (truncated)\n");
        return false;
    }
    let route = route
        .files
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join(" -> ");
    output.push_str(&format!("      path: {route}\n"));
    *remaining -= 1;
    true
}

fn render_tiered_signals(output: &mut String, report: &ReviewReport, detail: DetailLevel) {
    let tiered = &report.tiered_signals;
    if tiered.is_empty() {
        return;
    }

    output.push_str("\nReview signals [preview]:\n");
    output.push_str(
        "  Where to look first in this diff \u{2014} flags, not verdicts. Open the report before merging.\n",
    );

    let mut remaining = if detail == DetailLevel::Full {
        usize::MAX
    } else {
        REVIEW_SIGNAL_DETAIL_LIMIT
    };
    render_tier_group(
        output,
        "Definitely sensitive",
        &tiered.definitely,
        &mut remaining,
    );
    if report.boundary_missing_test {
        output.push_str(
            "    \u{26a0} A code boundary changed but no test did \u{2014} confirm it's still covered.\n",
        );
    }
    render_tier_group(output, "Maybe sensitive", &tiered.maybe, &mut remaining);
    render_tier_group(output, "Large diff / noise", &tiered.noise, &mut remaining);
    if tiered.has_taint_signal() {
        output.push_str(
            "  Taint signals trace input \u{2192} sink reachability \u{2014} a path exists, not a confirmed vulnerability. Verify before acting.\n",
        );
    }
    if let Some(top_signal) = tiered
        .definitely
        .iter()
        .chain(&tiered.maybe)
        .find(|signal| !signal.suppressed && !signal.signal_id.is_empty())
    {
        output.push_str(&format!(
            "  Explain top signal: repopilot review --explain-signal {}\n",
            top_signal.signal_id
        ));
    }
}

fn render_tier_group(
    output: &mut String,
    label: &str,
    signals: &[ReviewSignal],
    remaining: &mut usize,
) {
    let active = signals
        .iter()
        .filter(|signal| !signal.suppressed)
        .collect::<Vec<_>>();
    if active.is_empty() {
        return;
    }

    output.push_str(&format!("  {label}:\n"));
    let shown = active.len().min(*remaining);
    for signal in active.iter().take(shown) {
        output.push_str(&format!(
            "    \u{2691} {}{}{}{}\n",
            signal.headline,
            render_signal_location(signal),
            render_signal_detail(signal),
            render_reach_suffix(signal.blast_radius),
        ));
        if let Some(plan) = &signal.verification_plan
            && let Some(step) = console_verification_step(plan)
        {
            output.push_str(&format!("      Verify: {step}\n"));
        }
    }
    *remaining = remaining.saturating_sub(shown);
    if active.len() > shown {
        output.push_str(&format!(
            "    ... {} additional signal(s) omitted; use --detail full or JSON for the full list\n",
            active.len() - shown
        ));
    }
}

fn render_signal_location(signal: &ReviewSignal) -> String {
    if signal.path.is_empty() {
        return String::new();
    }
    match signal.line {
        Some(line) => format!(" \u{2014} {}:{line}", signal.path),
        None => format!(" \u{2014} {}", signal.path),
    }
}

fn render_signal_detail(signal: &ReviewSignal) -> String {
    match &signal.detail {
        Some(detail) if !detail.is_empty() => format!("  {detail}"),
        _ => String::new(),
    }
}

fn render_reach_suffix(blast_radius: usize) -> String {
    match blast_radius {
        0 => String::new(),
        1 => "  (imported by 1 file)".to_string(),
        count => format!("  (imported by {count} files)"),
    }
}

fn console_verification_step(
    plan: &crate::review::signals::tiered::ReviewSignalVerificationPlan,
) -> Option<&str> {
    if plan.steps.len() >= 2 {
        Some(plan.steps[plan.steps.len() - 2].as_str())
    } else {
        plan.steps.first().map(String::as_str)
    }
}

fn render_findings_group(
    output: &mut String,
    label: &str,
    findings: &[&Finding],
    detail: DetailLevel,
    findings_limit: FindingRenderLimit,
) {
    if findings.is_empty() {
        return;
    }
    output.push_str(&format!("\n{label}: {}\n", findings.len()));

    let shown = match detail {
        DetailLevel::Summary => 0,
        DetailLevel::Findings => findings_limit.compact_limit(findings.len()),
        DetailLevel::Full => findings_limit.detailed_limit(findings.len()),
    };

    for finding in findings.iter().take(shown) {
        let location = finding
            .evidence
            .first()
            .map(|evidence| format!("{}:{}", evidence.path.display(), evidence.line_start))
            .unwrap_or_else(|| ".".to_string());
        output.push_str(&format!(
            "  [{} {} confidence={}] {} - {} — {}\n",
            finding.risk.priority.label(),
            finding.severity_label(),
            finding.confidence_label(),
            finding.rule_id,
            finding.title,
            location
        ));

        if detail != DetailLevel::Full {
            continue;
        }
        for evidence in &finding.evidence {
            let snippet = crate::findings::redaction::human_evidence_snippet(
                finding,
                evidence.snippet.trim(),
            );
            output.push_str(&format!(
                "    Evidence: {}:{} - {}\n",
                evidence.path.display(),
                evidence.line_start,
                snippet
            ));
        }
        output.push_str(&format!(
            "    Recommendation: {}\n",
            finding.recommendation_or_default()
        ));
        if let Some(plan) = crate::findings::verification::build_verification_plan(finding) {
            output.push_str("    Verification:\n");
            for step in plan.steps {
                let step = crate::findings::redaction::human_verification_step(finding, &step);
                output.push_str(&format!("      - {step}\n"));
            }
        }
    }

    if shown < findings.len() {
        output.push_str(&format!(
            "  ... {} additional finding(s); use --detail full or --max-findings none\n",
            findings.len() - shown
        ));
    }
}
