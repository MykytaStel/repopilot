use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum IndexError {
    #[error("symbol index root must be absolute and normalized")]
    InvalidRoot,
    #[error("invalid repository-relative module path: {0:?}")]
    InvalidPath(PathBuf),
    #[error("duplicate module path: {0:?}")]
    DuplicatePath(PathBuf),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Namespace {
    Value,
    Type,
}

impl Namespace {
    pub(super) fn from_kind(kind: crate::analysis::symbols::SymbolKind) -> Self {
        match kind {
            crate::analysis::symbols::SymbolKind::Value => Self::Value,
            crate::analysis::symbols::SymbolKind::Type => Self::Type,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ModuleCoverage {
    IndexedSurface,
    UnsupportedLanguage,
    SourceBudgetExceeded,
    ParseUnavailable,
    FactsUnavailable,
    SyntaxErrors,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum LexicalCoverage {
    IndexedSubset,
    Partial,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ScopeLimit {
    DestructuringBinding,
    DecoratedDeclaration,
    UnsupportedDeclaration,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct ExportSymbol {
    pub module: PathBuf,
    pub name: String,
    pub local_name: Option<String>,
    pub namespace: Namespace,
    pub line_start: usize,
    pub line_end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModuleSurface {
    pub coverage: ModuleCoverage,
    pub lexical_coverage: LexicalCoverage,
    pub scope_limits: BTreeSet<ScopeLimit>,
    pub exports: BTreeMap<String, Vec<ExportSymbol>>,
    pub forwarded_names: BTreeSet<String>,
    pub wildcard_forwarding: bool,
}

impl ModuleSurface {
    pub(super) fn unavailable(coverage: ModuleCoverage) -> Self {
        Self {
            coverage,
            lexical_coverage: LexicalCoverage::Unavailable,
            scope_limits: BTreeSet::new(),
            exports: BTreeMap::new(),
            forwarded_names: BTreeSet::new(),
            wildcard_forwarding: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum UnresolvedReason {
    UnsupportedSpecifier,
    ModuleNotObserved,
    ModuleFactsUnavailable,
    ForwardedExport,
    ExportNotObserved,
    NamespaceUncertain,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum Resolution {
    UniqueObserved { export: ExportSymbol },
    AmbiguousModules { candidates: Vec<PathBuf> },
    AmbiguousExports { candidates: Vec<ExportSymbol> },
    Unresolved { reason: UnresolvedReason },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImportReference {
    pub module: PathBuf,
    pub module_specifier: String,
    pub imported_name: String,
    pub local_name: String,
    pub namespace: Namespace,
    pub line_start: usize,
    pub line_end: usize,
    pub byte_start: usize,
    pub byte_end: usize,
    pub resolution: Resolution,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ScopeKind {
    Module,
    Function,
    Block,
    Class,
    Catch,
    Loop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SymbolKind {
    Function,
    Method,
    Variable,
    Class,
    Type,
    Import,
    Parameter,
    CatchBinding,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SymbolDeclaration {
    pub id: String,
    pub module: PathBuf,
    pub name: String,
    pub kind: SymbolKind,
    pub namespace: Namespace,
    pub scope_id: String,
    pub scope_kind: ScopeKind,
    pub line_start: usize,
    pub line_end: usize,
    pub byte_start: usize,
    pub byte_end: usize,
    pub exported: bool,
    pub import: Option<ImportBinding>,
    /// Structural declaration shape used only for conservative cross-revision
    /// matching when a local name changes.
    pub shape: String,
    pub content_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImportBinding {
    pub module_specifier: String,
    pub imported_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReferenceKind {
    Read,
    Write,
    Call,
    Type,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum LocalResolution {
    Unique {
        declaration_id: String,
    },
    Ambiguous {
        candidates: Vec<String>,
        reason: LocalAmbiguityReason,
    },
    Unresolved {
        reason: LocalUnresolvedReason,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum LocalAmbiguityReason {
    DuplicateBindingsInScope,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum LocalUnresolvedReason {
    NoBindingInScope,
    UnsupportedBindingPattern,
    ImportUnresolved,
    UnsupportedCallShape,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LexicalReference {
    pub module: PathBuf,
    pub name: String,
    pub kind: ReferenceKind,
    pub scope_id: String,
    pub line: usize,
    pub byte_start: usize,
    pub byte_end: usize,
    pub resolution: LocalResolution,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DirectCallSite {
    pub module: PathBuf,
    pub callee: String,
    pub scope_id: String,
    pub caller_symbol: Option<String>,
    pub line: usize,
    pub byte_start: usize,
    pub byte_end: usize,
    pub is_test_file: bool,
    pub resolution: LocalResolution,
}
