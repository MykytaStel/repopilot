use crate::analysis::semantic::{SymbolChangeKind, SymbolDeclaration};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SymbolImpactStatus {
    CompleteForObservedInventory,
    Partial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SymbolCoverageLimit {
    CouplingGraphUnavailable,
    ModuleBudgetReached,
    ByteBudgetReached,
    SourceUnavailable,
    ModuleParseUnavailable,
    UnsupportedScopeConstruct,
    UnsupportedCallShape,
    CachedFactsContainNoLexicalIndex,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SymbolImpactCoverage {
    pub status: SymbolImpactStatus,
    pub modules_considered: usize,
    pub modules_indexed: usize,
    pub omitted_modules: usize,
    pub source_bytes_indexed: usize,
    pub limits: Vec<CoverageLimitEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CoverageLimitEntry {
    pub path: Option<String>,
    pub reason: SymbolCoverageLimit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SymbolImpactMap {
    pub schema_version: u32,
    pub coverage: SymbolImpactCoverage,
    pub symbols: Vec<SymbolImpact>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SymbolImpact {
    pub kind: SymbolChangeKind,
    pub name: String,
    pub export_name_before: Option<String>,
    pub export_name_after: Option<String>,
    pub before: Option<SymbolDeclaration>,
    pub after: Option<SymbolDeclaration>,
    pub before_candidates: Vec<SymbolDeclaration>,
    pub after_candidates: Vec<SymbolDeclaration>,
    pub callers_before: Vec<SymbolCallSite>,
    pub callers_after: Vec<SymbolCallSite>,
    pub tests_before: Vec<SymbolCallSite>,
    pub tests_after: Vec<SymbolCallSite>,
    pub unresolved: Vec<SymbolResolutionIssue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SymbolCallSite {
    pub path: String,
    pub line: usize,
    pub callee: String,
    pub caller: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SymbolResolutionIssue {
    pub path: String,
    pub line: usize,
    pub callee: String,
    pub reason: String,
    pub candidates: Vec<String>,
    pub is_test: bool,
}
