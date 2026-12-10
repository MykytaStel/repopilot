use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum HookReviewStatus {
    Feedback,
    Completed,
    Acknowledged,
    AlreadyCompleted,
    MissingBaseline,
    Busy,
    Timeout,
    StaleSession,
    ReviewFailed,
    TrustRejected,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum HookGateStatus {
    NotRun,
    NotConfigured,
    Passed,
    Failed,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct HookSignalSummary {
    pub kind: String,
    pub path: String,
    pub line: Option<usize>,
    pub headline: String,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct HookReviewDecision {
    pub status: HookReviewStatus,
    pub reviewed: bool,
    pub gate_ran: bool,
    pub gate_status: HookGateStatus,
    pub gate_policy: String,
    pub gate_failures: usize,
    pub changed_files: usize,
    pub findings: usize,
    pub signals: Vec<HookSignalSummary>,
    pub next_action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostic: Option<String>,
    pub result_ref: Option<String>,
    pub should_block: bool,
}

impl HookReviewDecision {
    pub fn unavailable(status: HookReviewStatus, next_action: impl Into<String>) -> Self {
        Self {
            status,
            reviewed: false,
            gate_ran: false,
            gate_status: HookGateStatus::NotRun,
            gate_policy: "not run".to_string(),
            gate_failures: 0,
            changed_files: 0,
            findings: 0,
            signals: Vec::new(),
            next_action: next_action.into(),
            diagnostic: None,
            result_ref: None,
            should_block: false,
        }
    }

    pub fn message(&self) -> String {
        let reviewed = if self.reviewed {
            format!(
                "review performed ({} changed file(s), {} finding(s))",
                self.changed_files, self.findings
            )
        } else {
            "review not run".to_string()
        };
        let gate = match self.gate_status {
            HookGateStatus::NotRun => "gate not run".to_string(),
            HookGateStatus::NotConfigured => "gate not configured".to_string(),
            HookGateStatus::Passed => format!("gate passed ({})", self.gate_policy),
            HookGateStatus::Failed => format!(
                "gate fired ({}, {} failure(s))",
                self.gate_policy, self.gate_failures
            ),
        };
        let mut message = format!(
            "RepoPilot: {} [{}]; {}.",
            reviewed,
            status_label(&self.status),
            gate
        );
        for signal in self.signals.iter().take(5) {
            let location = signal.line.map_or_else(
                || signal.path.clone(),
                |line| format!("{}:{line}", signal.path),
            );
            let detail = signal
                .detail
                .as_deref()
                .map(|detail| format!(": {detail}"))
                .unwrap_or_default();
            message.push_str(&format!(
                "\n- {} — {} ({}){}",
                signal.headline, location, signal.kind, detail
            ));
        }
        if let Some(diagnostic) = &self.diagnostic {
            message.push_str(&format!("\nDetails: {diagnostic}"));
        }
        if let Some(reference) = &self.result_ref {
            message.push_str(&format!("\nSaved review: {reference}."));
        }
        message.push_str(&format!("\nNext action: {}", self.next_action));
        message
    }
}

fn status_label(status: &HookReviewStatus) -> &'static str {
    match status {
        HookReviewStatus::Feedback => "feedback requested",
        HookReviewStatus::Completed => "completed",
        HookReviewStatus::Acknowledged => "acknowledged after one feedback pass",
        HookReviewStatus::AlreadyCompleted => "previous result reused",
        HookReviewStatus::MissingBaseline => "baseline missing",
        HookReviewStatus::Busy => "another review is running",
        HookReviewStatus::Timeout => "hook timed out",
        HookReviewStatus::StaleSession => "session is stale",
        HookReviewStatus::ReviewFailed => "review failed",
        HookReviewStatus::TrustRejected => "hook trust was rejected",
    }
}
