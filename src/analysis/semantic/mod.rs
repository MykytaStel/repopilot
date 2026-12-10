//! Experimental JS/TS symbol analysis.
//!
//! The index is a bounded syntax projection, not a compiler symbol table.
//! Resolution depends on the source inventory supplied by the caller.

mod control_flow;
mod index;
mod lexical;
mod matching;
mod model;
mod resolution;
mod surface;

pub use control_flow::{
    BasicBlock, ControlFlowEdge, EdgeCondition, FlowCoverage, FunctionFlow, SemanticIr,
    SemanticLanguage, SemanticOperation, SemanticOperationKind, SourceRange, UnsupportedConstruct,
};
pub use index::{MAX_MODULE_BYTES, SourceModule, SymbolIndex};
pub use matching::{
    SymbolChangeKind, SymbolDelta, SymbolMatchReason, compare_declarations, export_identity,
};
pub use model::{
    DirectCallSite, ExportSymbol, ImportBinding, ImportReference, IndexError, LexicalCoverage,
    LexicalReference, LocalAmbiguityReason, LocalResolution, LocalUnresolvedReason, ModuleCoverage,
    ModuleSurface, Namespace, ReferenceKind, Resolution, ScopeKind, ScopeLimit, SymbolDeclaration,
    SymbolKind, UnresolvedReason,
};

#[cfg(test)]
mod tests;
