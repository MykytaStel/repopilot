mod build;
mod resolve;
mod source;
mod types;

#[cfg(test)]
mod tests;

pub use types::{
    CoverageLimitEntry, SymbolCallSite, SymbolCoverageLimit, SymbolImpact, SymbolImpactCoverage,
    SymbolImpactMap, SymbolImpactStatus, SymbolResolutionIssue,
};

pub(crate) use build::build_symbol_impact;

pub(crate) fn for_review(
    root: &std::path::Path,
    target: crate::review::diff::DiffTarget<'_>,
    changed_files: &[crate::review::diff::ChangedFile],
    summary: &crate::scan::types::ScanSummary,
) -> Option<SymbolImpactMap> {
    build_symbol_impact(
        root,
        target,
        changed_files,
        summary.artifacts.coupling_graph.as_ref(),
    )
}
