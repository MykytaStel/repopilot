use crate::cli::ReviewOptions;
use crate::commands::review::run::{finish, plan};
use repopilot::review::model::ReviewReport;
use std::error::Error;

pub(super) enum AnalysisOutcome {
    Ready(Box<HookAnalysis>),
    Stale,
}

pub(super) struct HookAnalysis {
    pub report: ReviewReport,
    pub report_json: String,
    pub gates: finish::ReviewGates,
    pub revision: String,
}

pub(super) fn analyze(options: &ReviewOptions) -> Result<AnalysisOutcome, Box<dyn Error>> {
    let review_plan = plan::prepare(options)?;
    let scan = plan::scan(options, &review_plan)?;
    let mut report = plan::build_report(options, &review_plan, scan.summary, &scan.session)?;
    let gates = finish::assess(options, &review_plan, &scan.session, &mut report)?;
    let revision = repopilot::scan::session::WorkspaceRevision::capture(&options.path);
    if report.analysis_revision.as_deref() != Some(revision.id()) {
        return Ok(AnalysisOutcome::Stale);
    }
    let report_json = super::policy::render_report(&report, &gates.ci, &gates.review)?;
    Ok(AnalysisOutcome::Ready(Box::new(HookAnalysis {
        report,
        report_json,
        gates,
        revision: revision.id().to_string(),
    })))
}
