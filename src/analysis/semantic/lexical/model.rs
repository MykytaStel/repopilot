use super::super::model::{
    DirectCallSite, LexicalCoverage, LexicalReference, ScopeLimit, SymbolDeclaration,
};
use std::collections::BTreeSet;

pub(crate) struct LexicalModule {
    pub module: std::path::PathBuf,
    pub coverage: LexicalCoverage,
    pub scope_limits: BTreeSet<ScopeLimit>,
    pub declarations: Vec<SymbolDeclaration>,
    pub references: Vec<LexicalReference>,
    pub calls: Vec<DirectCallSite>,
    pub(crate) scopes: Vec<LexicalScope>,
    pub(crate) raw_references: Vec<RawReference>,
}

pub(crate) struct LexicalScope {
    pub id: String,
    pub kind: super::super::model::ScopeKind,
    pub parent: Option<usize>,
    pub bindings: std::collections::BTreeMap<String, Vec<usize>>,
    pub function_owner: Option<String>,
}

pub(crate) struct RawReference {
    pub name: String,
    pub kind: super::super::model::ReferenceKind,
    pub scope_index: usize,
    pub line: usize,
    pub byte_start: usize,
    pub byte_end: usize,
    pub is_test_file: bool,
    pub unsupported_call_shape: bool,
}
