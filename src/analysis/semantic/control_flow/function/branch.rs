use super::super::model::SemanticOperationKind;
use super::super::{grammar, operations};
use super::{EdgeCondition, FunctionBuilder, SemanticOperation, SourceRange};
use tree_sitter::Node;

impl FunctionBuilder<'_> {
    pub(super) fn branch(&mut self, node: Node<'_>, mut tails: Vec<u16>, depth: usize) -> Vec<u16> {
        let Some(condition) = grammar::branch_condition(node) else {
            self.record_unsupported(node, "branch condition is unavailable");
            return tails;
        };
        if tails.is_empty() {
            tails.push(self.new_block(SourceRange::from_node(node)));
        }
        let branch_block = *tails.last().expect("a branch has one source block");
        self.record_branch(branch_block, node, condition);
        let (then_body, else_body) = grammar::branch_bodies(node);
        let condition_value = grammar::constant_boolean(condition, self.content);
        let (_, then_tails) = self.branch_arm(
            branch_block,
            then_body,
            condition_value != Some(false),
            EdgeCondition::True,
            depth,
        );
        let (else_entry, else_tails) = self.branch_arm(
            branch_block,
            else_body,
            condition_value != Some(true),
            EdgeCondition::False,
            depth,
        );
        self.join_branch(
            branch_block,
            node,
            condition_value,
            else_body.is_some(),
            else_entry,
            (then_tails, else_tails),
        )
    }

    fn record_branch(&mut self, block: u16, node: Node<'_>, condition: Node<'_>) {
        self.extend_range(block, node);
        self.append_operations(
            block,
            operations::collect(condition, self.content, self.language),
        );
        self.append(
            block,
            SemanticOperation {
                kind: SemanticOperationKind::Branch {
                    condition: grammar::text(condition, self.content).unwrap_or_default(),
                },
                range: SourceRange::from_node(node),
            },
        );
    }

    fn join_branch(
        &mut self,
        branch_block: u16,
        node: Node<'_>,
        condition_value: Option<bool>,
        has_else: bool,
        else_entry: Option<u16>,
        arms: (Vec<u16>, Vec<u16>),
    ) -> Vec<u16> {
        let (then_tails, else_tails) = arms;
        let falls_through = !has_else || !then_tails.is_empty() || !else_tails.is_empty();
        let merge = falls_through.then(|| self.new_block(SourceRange::from_node(node)));
        if else_entry.is_none()
            && let Some(merge) = merge
            && condition_value != Some(true)
        {
            self.edge(branch_block, merge, EdgeCondition::False);
        }
        if let Some(merge) = merge {
            for tail in then_tails.into_iter().chain(else_tails) {
                self.edge(tail, merge, EdgeCondition::Next);
            }
            vec![merge]
        } else {
            Vec::new()
        }
    }

    fn branch_arm(
        &mut self,
        branch_block: u16,
        body: Option<Node<'_>>,
        enabled: bool,
        condition: EdgeCondition,
        depth: usize,
    ) -> (Option<u16>, Vec<u16>) {
        let Some(body) = body else {
            return (None, Vec::new());
        };
        let entry = self.new_block(SourceRange::from_node(body));
        if enabled {
            self.edge(branch_block, entry, condition);
        }
        let tails = self.sequence(body, vec![entry], depth);
        (Some(entry), tails)
    }
}
