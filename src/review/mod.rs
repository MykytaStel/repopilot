mod blast_radius;
mod ci;
mod content_signals;
pub mod contract;
pub mod decision;
pub mod diff;
mod feedback;
mod gate;
mod impact;
pub mod intent;
pub mod model;
mod ownership;
pub(crate) mod paths;
pub mod proof;
#[cfg(test)]
#[path = "proof_adapter_tests.rs"]
mod proof_adapter_tests;
mod readiness;
pub mod render;
mod report;
pub(crate) mod revisions;
mod signal_pass;
pub mod signals;
pub mod symbol_impact;
pub mod verification;

pub use blast_radius::compute_blast_radius;
pub use ci::review_report_for_ci;
pub use gate::{ReviewSignalGatePolicy, ReviewSignalGateResult};
pub use impact::{AffectedSurface, FileImpact, ImpactPaths, ImpactRoute, compute_impact_paths};
pub use ownership::{
    Owner, OwnershipAssessment, OwnershipDiagnostic, OwnershipDiscovery, OwnershipIndex,
    OwnershipSummary, PathOwnership,
};
pub use readiness::{
    MergeReadinessRecord, ReadinessReason, ReadinessReasonCode, ReadinessVerdict, derive_readiness,
};
pub use report::{
    ReviewInput, build_review_report, build_review_report_from_input,
    build_review_report_from_session, build_review_report_since, load_review_input,
    load_review_input_since,
};
