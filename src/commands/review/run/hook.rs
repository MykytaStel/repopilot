mod adapter;
mod decision;
mod lock;
mod policy;
mod signals;

use crate::cli::ReviewOptions;
use crate::commands::review::run::{finish, plan};
use crate::commands::snapshot::{self, SnapshotError, contract::SessionStatus};
use decision::{HookReviewDecision, HookReviewStatus};
use lock::{HookLock, LockError};
use policy::{gate_summary, next_action, render_report};
use repopilot::review::diff::resolve_git_root;
use std::error::Error;

pub(super) fn run(options: ReviewOptions) -> Result<(), Box<dyn Error>> {
    let client = options.hook_client.expect("hook mode has a client");
    let decision = if options.hook_timeout {
        timeout_decision(&options)
    } else {
        match review(&options) {
            Ok(decision) => decision,
            Err(error) => error_decision(&options, error.as_ref()),
        }
    };
    adapter::print(client, &decision);
    Ok(())
}

fn review(options: &ReviewOptions) -> Result<HookReviewDecision, Box<dyn Error>> {
    let session_id = options
        .session_id
        .as_deref()
        .expect("hook requires session id");
    let root = resolve_git_root(&options.path)?;
    let initial = snapshot::read_snapshot_for_session(&options.path, session_id)?;
    let _lock = match HookLock::acquire(&root, session_id) {
        Ok(lock) => lock,
        Err(LockError::Busy) => {
            let mut decision = HookReviewDecision::unavailable(
                HookReviewStatus::Busy,
                "Retry the stop review after the current review finishes.",
            );
            decision.should_block = !options.stop_hook_active;
            return Ok(decision);
        }
        Err(LockError::Io(error)) => return Err(Box::new(error)),
    };
    if initial
        .session
        .as_ref()
        .is_some_and(|session| session.status == SessionStatus::Completed)
        && let Some(result) = reuse_or_reopen(options, session_id, &initial)?
    {
        return Ok(result);
    }
    let snapshot = snapshot::read_snapshot_for_session(&options.path, session_id)?;
    let previous_keys = snapshot
        .session
        .as_ref()
        .expect("validated session")
        .last_hook_signals
        .clone();

    let review_plan = plan::prepare(options)?;
    let scan = plan::scan(options, &review_plan)?;
    let mut report = plan::build_report(options, &review_plan, scan.summary, &scan.session)?;
    let gates = finish::assess(options, &review_plan, &scan.session, &mut report)?;
    let captured_revision = repopilot::scan::session::WorkspaceRevision::capture(&options.path);
    if report.analysis_revision.as_deref() != Some(captured_revision.id()) {
        let mut decision = HookReviewDecision::unavailable(
            HookReviewStatus::StaleSession,
            format!(
                "Run `{}` again after the worktree is stable.",
                session_review_command(options)
            ),
        );
        decision.should_block = !options.stop_hook_active;
        return Ok(decision);
    }
    let report_json = render_report(&report, &gates.ci, &gates.review)?;
    let strict_gate_failed = gates.review.failed_signals > 0;
    let signals = signals::blocking_signals(&report, strict_gate_failed);
    let mut current_keys: Vec<String> = signals.iter().map(|signal| signal.key.clone()).collect();
    let ci_gate_key = gates
        .ci
        .as_ref()
        .filter(|ci| !ci.passed())
        .map(|ci| format!("ci-gate:{}:{}", ci.label(), ci.failed_findings));
    if let Some(key) = &ci_gate_key {
        current_keys.push(key.clone());
    }
    let fresh_keys = signals::fresh_keys(&current_keys, &previous_keys);
    let fresh = signals::fresh_signals(signals, &previous_keys);
    let fresh_gate_failure = ci_gate_key
        .as_ref()
        .is_some_and(|key| fresh_keys.iter().any(|fresh| fresh == key));
    let fresh_signal = !fresh.is_empty();
    let should_block = (fresh_signal || fresh_gate_failure) && !options.stop_hook_active;
    let acknowledged = options.stop_hook_active && !current_keys.is_empty();
    let (gate_ran, gate_status, gate_policy, gate_failures) =
        gate_summary(&gates.ci, &gates.review);
    let result_ref = snapshot::hook_result_reference(&options.path, session_id)?;
    let decision = HookReviewDecision {
        status: if should_block {
            HookReviewStatus::Feedback
        } else if acknowledged {
            HookReviewStatus::Acknowledged
        } else {
            HookReviewStatus::Completed
        },
        reviewed: true,
        gate_ran,
        gate_status,
        gate_policy,
        gate_failures,
        changed_files: report.changed_files.len(),
        findings: report.in_diff_count(),
        signals: fresh.into_iter().map(|signal| signal.summary).collect(),
        next_action: next_action(
            should_block,
            acknowledged,
            strict_gate_failed || gates.ci.as_ref().is_some_and(|gate| !gate.passed()),
            fresh_signal,
            &result_ref,
        ),
        diagnostic: None,
        result_ref: (!should_block).then_some(result_ref),
        should_block,
    };
    snapshot::record_hook_signals(&options.path, session_id, &current_keys)?;
    if should_block {
        return Ok(decision);
    }
    let record = serde_json::json!({
        "schema_version": 1,
        "decision": decision,
        "review": serde_json::from_str::<serde_json::Value>(&report_json)?,
    });
    snapshot::finish_hook_review(
        &options.path,
        session_id,
        &record,
        report.analysis_revision.as_deref(),
    )?;
    let mut completed: HookReviewDecision = serde_json::from_value(record["decision"].clone())?;
    completed.should_block = false;
    Ok(completed)
}

fn reuse_or_reopen(
    options: &ReviewOptions,
    session_id: &str,
    snapshot: &snapshot::Snapshot,
) -> Result<Option<HookReviewDecision>, Box<dyn Error>> {
    let revision = repopilot::scan::session::WorkspaceRevision::capture(&options.path);
    let session = snapshot.session.as_ref().expect("validated session record");
    if session.last_review_revision.as_deref() == Some(revision.id()) {
        return completed_result(options, session_id).map(Some);
    }
    snapshot::resume_hook_review(&options.path, session_id)?;
    Ok(None)
}

fn completed_result(
    options: &ReviewOptions,
    session_id: &str,
) -> Result<HookReviewDecision, Box<dyn Error>> {
    let result = snapshot::read_hook_review_result(&options.path, session_id)?
        .ok_or_else(|| "completed session has no saved hook result".to_string())?;
    let mut decision: HookReviewDecision = serde_json::from_value(result["decision"].clone())?;
    decision.status = HookReviewStatus::AlreadyCompleted;
    decision.should_block = false;
    Ok(decision)
}

fn timeout_decision(options: &ReviewOptions) -> HookReviewDecision {
    let mut decision = HookReviewDecision::unavailable(
        HookReviewStatus::Timeout,
        format!(
            "Run `{}` manually outside the hook time limit.",
            session_review_command(options)
        ),
    );
    decision.should_block = !options.stop_hook_active;
    decision
}

fn error_decision(options: &ReviewOptions, error: &(dyn Error + 'static)) -> HookReviewDecision {
    let status = match error.downcast_ref::<SnapshotError>() {
        Some(SnapshotError::Missing { .. }) => HookReviewStatus::MissingBaseline,
        Some(SnapshotError::RecoveryRequired { action, details })
            if *action == snapshot::contract::RecoveryAction::StartNewSession
                && details.contains("no snapshot found") =>
        {
            HookReviewStatus::MissingBaseline
        }
        Some(SnapshotError::RecoveryRequired { .. }) => HookReviewStatus::StaleSession,
        _ => HookReviewStatus::ReviewFailed,
    };
    let action = match status {
        HookReviewStatus::MissingBaseline => {
            manual_action("Run `repopilot review --base <target>` manually to review the change.")
        }
        HookReviewStatus::StaleSession => {
            manual_action("Start a new baseline with `repopilot snapshot`.")
        }
        _ => manual_action(&format!(
            "Run `{}` manually and inspect the CLI error.",
            session_review_command(options)
        )),
    };
    let mut decision = HookReviewDecision::unavailable(status, action);
    decision.diagnostic = Some(error.to_string());
    decision.should_block = !options.stop_hook_active;
    decision
}

fn manual_action(action: &str) -> String {
    action.to_string()
}

fn session_review_command(options: &ReviewOptions) -> String {
    let id = options.session_id.as_deref().unwrap_or("");
    format!(
        "repopilot review --since-snapshot --session-id {}",
        shell_quote(id)
    )
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}
