use super::decision::HookSignalSummary;
use repopilot::review::model::ReviewReport;
use repopilot::review::signals::tiered::ReviewSignal;
use std::collections::BTreeMap;

pub(super) struct BlockingSignal {
    pub key: String,
    pub summary: HookSignalSummary,
}

pub(super) fn blocking_signals(
    report: &ReviewReport,
    strict_gate_failed: bool,
) -> Vec<BlockingSignal> {
    report
        .tiered_signals
        .definitely
        .iter()
        .chain(report.tiered_signals.maybe.iter())
        .filter(|signal| {
            !signal.suppressed
                && (weakens_checks(&signal.kind) || (strict_gate_failed && signal.gate_eligible))
        })
        .map(blocking_signal)
        .collect()
}

fn blocking_signal(signal: &ReviewSignal) -> BlockingSignal {
    let key = serde_json::to_string(&(
        &signal.kind,
        &signal.path,
        signal.line,
        &signal.headline,
        &signal.detail,
    ))
    .unwrap_or_else(|_| {
        format!(
            "{}:{}:{}",
            signal.kind,
            signal.path,
            signal.line.unwrap_or(0)
        )
    });
    BlockingSignal {
        key,
        summary: HookSignalSummary {
            kind: signal.kind.clone(),
            path: signal.path.clone(),
            line: signal.line,
            headline: signal.headline.clone(),
            detail: signal.detail.clone(),
        },
    }
}

pub(super) fn fresh_signals(
    signals: Vec<BlockingSignal>,
    previous: &[String],
) -> Vec<BlockingSignal> {
    let mut remaining = BTreeMap::<String, usize>::new();
    for key in previous {
        *remaining.entry(key.clone()).or_default() += 1;
    }
    let mut fresh = Vec::new();
    for signal in signals {
        let count = remaining.entry(signal.key.clone()).or_default();
        if *count == 0 {
            fresh.push(signal);
        } else {
            *count -= 1;
        }
    }
    fresh
}

pub(super) fn fresh_keys(current: &[String], previous: &[String]) -> Vec<String> {
    let mut remaining = BTreeMap::<String, usize>::new();
    for key in previous {
        *remaining.entry(key.clone()).or_default() += 1;
    }
    let mut fresh = Vec::new();
    for key in current {
        let count = remaining.entry(key.clone()).or_default();
        if *count == 0 {
            fresh.push(key.clone());
        } else {
            *count -= 1;
        }
    }
    fresh
}

fn weakens_checks(kind: &str) -> bool {
    kind.starts_with("integrity.")
        || matches!(
            kind,
            "behavioral.auth-check-removed"
                | "behavioral.test-deleted-or-emptied"
                | "behavioral.removed-export-still-imported"
                | "taint.sql"
                | "taint.exec"
                | "taint.path"
        )
        || kind.starts_with("behavioral.rust-public-")
}
