use super::decision::HookGateStatus;
use repopilot::output::OutputFormat;
use repopilot::review::model::ReviewReport;
use repopilot::review::render::{ReviewRenderOptions, render_with_options};
use std::error::Error;

pub(super) fn render_report(
    report: &ReviewReport,
    ci_gate: &Option<repopilot::baseline::gate::CiGateResult>,
    review_gate: &repopilot::review::ReviewSignalGateResult,
) -> Result<String, Box<dyn Error>> {
    Ok(render_with_options(
        report,
        OutputFormat::Json,
        ci_gate.as_ref(),
        Some(review_gate),
        ReviewRenderOptions::full(),
    )?)
}

pub(super) fn gate_summary(
    ci: &Option<repopilot::baseline::gate::CiGateResult>,
    review: &repopilot::review::ReviewSignalGateResult,
) -> (bool, HookGateStatus, String, usize) {
    let review_ran = review.enabled();
    let gate_ran = ci.is_some() || review_ran;
    let failures = ci.as_ref().map_or(0, |gate| gate.failed_findings) + review.failed_signals;
    let policy = [
        ci.as_ref().map(|gate| format!("ci:{}", gate.label())),
        review_ran.then(|| format!("review:{}", review.label())),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ");
    let status = if !gate_ran {
        HookGateStatus::NotConfigured
    } else if failures > 0 {
        HookGateStatus::Failed
    } else {
        HookGateStatus::Passed
    };
    (
        gate_ran,
        status,
        if policy.is_empty() {
            "not configured".to_string()
        } else {
            policy
        },
        failures,
    )
}

pub(super) fn next_action(
    blocked: bool,
    acknowledged: bool,
    gate_failed: bool,
    has_signal: bool,
    result_ref: &str,
) -> String {
    if blocked {
        if has_signal {
            "Restore the reported safeguard.".to_string()
        } else {
            "Resolve the failed configured gate.".to_string()
        }
    } else if acknowledged && gate_failed {
        format!("Resolve the failed gate before merging; see {result_ref}.")
    } else {
        format!("Review the saved report before merging: {result_ref}.")
    }
}
