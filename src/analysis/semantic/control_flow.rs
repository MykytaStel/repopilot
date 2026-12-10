//! Bounded, deterministic control-flow projection for test and contract review.

mod builder;
mod function;
mod grammar;
mod model;
mod operations;

#[cfg(test)]
mod tests;

pub use model::{
    BasicBlock, ControlFlowEdge, EdgeCondition, FlowCoverage, FunctionFlow, SemanticIr,
    SemanticLanguage, SemanticOperation, SemanticOperationKind, SourceRange, UnsupportedConstruct,
};

use crate::analysis::parse::{ParseLanguage, parse_label};
use tree_sitter::Tree;

pub const MAX_IR_SOURCE_BYTES: usize = 1024 * 1024;
pub const MAX_IR_NODES: usize = 50_000;
pub const MAX_IR_FUNCTIONS: usize = 256;
pub const MAX_CFG_BLOCKS: usize = 256;
pub const MAX_CFG_OPERATIONS: usize = 2_048;
pub const MAX_CFG_NESTING: usize = 16;

impl SemanticIr {
    /// Parse and project a source file for a supported language label.
    pub fn from_source(content: &str, language: &str) -> Option<Self> {
        if content.len() > MAX_IR_SOURCE_BYTES {
            return Some(Self::unavailable(FlowCoverage::SourceBudgetExceeded));
        }
        let tree = parse_label(content, language)?;
        Some(Self::from_tree(content, language, &tree))
    }

    pub(crate) fn from_tree(content: &str, label: &str, tree: &Tree) -> Self {
        let Some(language) = language(label) else {
            return Self::unavailable(FlowCoverage::UnsupportedLanguage);
        };
        if content.len() > MAX_IR_SOURCE_BYTES {
            return Self::unavailable(FlowCoverage::SourceBudgetExceeded);
        }
        if tree.root_node().has_error() {
            return Self::unavailable(FlowCoverage::SyntaxErrors);
        }
        if !builder::within_node_budget(tree.root_node(), MAX_IR_NODES) {
            return Self::unavailable(FlowCoverage::NodeBudgetExceeded);
        }
        builder::build(content, tree.root_node(), language)
    }

    fn unavailable(coverage: FlowCoverage) -> Self {
        Self {
            schema_version: 1,
            coverage,
            functions: Vec::new(),
            unsupported: Vec::new(),
        }
    }
}

fn language(label: &str) -> Option<SemanticLanguage> {
    match ParseLanguage::from_label(label)? {
        ParseLanguage::JavaScript | ParseLanguage::TypeScript | ParseLanguage::Tsx => {
            Some(SemanticLanguage::JavaScript)
        }
        ParseLanguage::Rust => Some(SemanticLanguage::Rust),
        ParseLanguage::Python => Some(SemanticLanguage::Python),
        ParseLanguage::Go => Some(SemanticLanguage::Go),
        _ => None,
    }
}
