use serde::Serialize;
use std::collections::{BTreeSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SemanticLanguage {
    JavaScript,
    Rust,
    Python,
    Go,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum FlowCoverage {
    Complete,
    Partial,
    UnsupportedLanguage,
    SourceBudgetExceeded,
    NodeBudgetExceeded,
    FunctionBudgetExceeded,
    SyntaxErrors,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SourceRange {
    pub byte_start: usize,
    pub byte_end: usize,
    pub line_start: usize,
    pub line_end: usize,
}

impl SourceRange {
    pub(super) fn from_node(node: tree_sitter::Node<'_>) -> Self {
        Self {
            byte_start: node.start_byte(),
            byte_end: node.end_byte(),
            line_start: node.start_position().row + 1,
            line_end: node.end_position().row + 1,
        }
    }

    pub(super) fn cover(&mut self, other: &Self) {
        if other.byte_start < self.byte_start {
            self.byte_start = other.byte_start;
            self.line_start = other.line_start;
        }
        if other.byte_end > self.byte_end {
            self.byte_end = other.byte_end;
            self.line_end = other.line_end;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EdgeCondition {
    Next,
    True,
    False,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ControlFlowEdge {
    pub target: u16,
    pub condition: EdgeCondition,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum SemanticOperationKind {
    Assignment {
        target: Option<String>,
        value: Option<String>,
    },
    Call {
        callee: String,
    },
    Branch {
        condition: String,
    },
    Return {
        value: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SemanticOperation {
    pub kind: SemanticOperationKind,
    pub range: SourceRange,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BasicBlock {
    pub id: u16,
    pub range: SourceRange,
    pub operations: Vec<SemanticOperation>,
    pub successors: Vec<ControlFlowEdge>,
    pub reachable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnsupportedConstruct {
    pub kind: String,
    pub range: SourceRange,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FunctionFlow {
    pub name: Option<String>,
    pub range: SourceRange,
    pub body_range: SourceRange,
    pub entry_block: u16,
    pub coverage: FlowCoverage,
    pub blocks: Vec<BasicBlock>,
    pub unsupported: Vec<UnsupportedConstruct>,
}

impl FunctionFlow {
    /// Returns the smallest reachable block containing this byte offset.
    pub fn reachable_at(&self, byte: usize) -> Option<bool> {
        if self.coverage != FlowCoverage::Complete {
            return None;
        }
        self.blocks
            .iter()
            .filter(|block| block.range.byte_start <= byte && byte < block.range.byte_end)
            .min_by_key(|block| block.range.byte_end.saturating_sub(block.range.byte_start))
            .map(|block| block.reachable)
    }

    /// Whether a uniquely named call dominates a later source location.
    pub fn call_dominates(&self, callee: &str, byte: usize) -> bool {
        if self.coverage != FlowCoverage::Complete {
            return false;
        }
        let Some(target) = self.block_at(byte) else {
            return false;
        };
        if !target.reachable {
            return false;
        }
        self.blocks.iter().any(|block| {
            block.reachable
                && block.operations.iter().any(|operation| {
                    let SemanticOperationKind::Call { callee: observed } = &operation.kind else {
                        return false;
                    };
                    observed == callee
                        && operation.range.byte_end <= byte
                        && (block.id == target.id || !self.reachable_avoiding(target.id, block.id))
                })
        })
    }

    fn block_at(&self, byte: usize) -> Option<&BasicBlock> {
        self.blocks
            .iter()
            .filter(|block| block.range.byte_start <= byte && byte < block.range.byte_end)
            .min_by_key(|block| block.range.byte_end.saturating_sub(block.range.byte_start))
    }

    fn reachable_avoiding(&self, target: u16, avoided: u16) -> bool {
        if !self
            .blocks
            .get(usize::from(target))
            .is_some_and(|block| block.reachable)
        {
            return false;
        }
        let mut queue = VecDeque::from([self.entry_block]);
        let mut visited = BTreeSet::new();
        while let Some(id) = queue.pop_front() {
            if id == avoided || !visited.insert(id) {
                continue;
            }
            if id == target {
                return true;
            }
            if let Some(block) = self.blocks.get(usize::from(id)) {
                queue.extend(block.successors.iter().map(|edge| edge.target));
            }
        }
        false
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SemanticIr {
    pub schema_version: u32,
    pub coverage: FlowCoverage,
    pub functions: Vec<FunctionFlow>,
    pub unsupported: Vec<UnsupportedConstruct>,
}

impl SemanticIr {
    pub(crate) fn from_functions(functions: Vec<FunctionFlow>, coverage: FlowCoverage) -> Self {
        let unsupported = functions
            .iter()
            .flat_map(|function| function.unsupported.iter().cloned())
            .collect();
        Self {
            schema_version: 1,
            coverage,
            functions,
            unsupported,
        }
    }
}

pub(super) fn mark_reachable(blocks: &mut [BasicBlock], entry: u16) {
    let mut queue = VecDeque::from([entry]);
    while let Some(id) = queue.pop_front() {
        let Some(block) = blocks.get_mut(usize::from(id)) else {
            continue;
        };
        if block.reachable {
            continue;
        }
        block.reachable = true;
        queue.extend(block.successors.iter().map(|edge| edge.target));
    }
}
