mod branch;
mod flow;

use super::grammar;
use super::model::{
    BasicBlock, ControlFlowEdge, EdgeCondition, FlowCoverage, FunctionFlow, SemanticLanguage,
    SemanticOperation, SourceRange, UnsupportedConstruct, mark_reachable,
};
use super::{MAX_CFG_BLOCKS, MAX_CFG_OPERATIONS};
use tree_sitter::Node;

pub(super) struct FunctionBuilder<'a> {
    content: &'a str,
    language: SemanticLanguage,
    function: Node<'a>,
    body: Node<'a>,
    blocks: Vec<BasicBlock>,
    unsupported: Vec<UnsupportedConstruct>,
    coverage: FlowCoverage,
    operation_count: usize,
}

impl<'a> FunctionBuilder<'a> {
    pub(super) fn new(
        content: &'a str,
        language: SemanticLanguage,
        function: Node<'a>,
        body: Node<'a>,
    ) -> Self {
        Self {
            content,
            language,
            function,
            body,
            blocks: Vec::new(),
            unsupported: Vec::new(),
            coverage: FlowCoverage::Complete,
            operation_count: 0,
        }
    }

    pub(super) fn build(mut self) -> FunctionFlow {
        let entry = self.new_block(grammar::anchor_range(self.body));
        self.sequence(self.body, vec![entry], 0);
        mark_reachable(&mut self.blocks, entry);
        FunctionFlow {
            name: grammar::function_name(self.function, self.content),
            range: SourceRange::from_node(self.function),
            body_range: SourceRange::from_node(self.body),
            entry_block: entry,
            coverage: self.coverage,
            blocks: self.blocks,
            unsupported: self.unsupported,
        }
    }

    fn ensure_tail(&mut self, tails: &mut Vec<u16>, statement: Node<'_>) -> u16 {
        if let Some(tail) = tails.last() {
            *tail
        } else {
            let block = self.new_block(SourceRange::from_node(statement));
            tails.push(block);
            block
        }
    }

    fn new_block(&mut self, range: SourceRange) -> u16 {
        if self.blocks.len() >= MAX_CFG_BLOCKS {
            self.coverage = FlowCoverage::Partial;
            self.record_unsupported_range(&range, "basic-block budget exceeded");
            return u16::try_from(self.blocks.len().saturating_sub(1)).unwrap_or(0);
        }
        let id = u16::try_from(self.blocks.len()).expect("block budget fits u16");
        self.blocks.push(BasicBlock {
            id,
            range,
            operations: Vec::new(),
            successors: Vec::new(),
            reachable: false,
        });
        id
    }

    fn extend_range(&mut self, block: u16, node: Node<'_>) {
        if let Some(block) = self.blocks.get_mut(usize::from(block)) {
            block.range.cover(&SourceRange::from_node(node));
        }
    }

    fn append_operations(&mut self, block: u16, operations: Vec<SemanticOperation>) {
        for operation in operations {
            self.append(block, operation);
        }
    }

    fn append(&mut self, block: u16, operation: SemanticOperation) {
        self.operation_count += 1;
        if self.operation_count > MAX_CFG_OPERATIONS {
            self.record_unsupported_range(&operation.range, "operation budget exceeded");
            return;
        }
        if let Some(block) = self.blocks.get_mut(usize::from(block)) {
            block.range.cover(&operation.range);
            block.operations.push(operation);
        }
    }

    fn edge(&mut self, source: u16, target: u16, condition: EdgeCondition) {
        if let Some(source) = self.blocks.get_mut(usize::from(source)) {
            source
                .successors
                .push(ControlFlowEdge { target, condition });
            source
                .successors
                .sort_by_key(|edge| (edge.condition as u8, edge.target));
            source.successors.dedup();
        }
    }

    fn record_unsupported(&mut self, node: Node<'_>, reason: &str) {
        self.record_unsupported_range(&SourceRange::from_node(node), reason);
    }

    fn record_unsupported_range(&mut self, range: &SourceRange, reason: &str) {
        self.coverage = FlowCoverage::Partial;
        self.unsupported.push(UnsupportedConstruct {
            kind: "unsupported-control-flow".to_string(),
            range: range.clone(),
            reason: reason.to_string(),
        });
    }
}
