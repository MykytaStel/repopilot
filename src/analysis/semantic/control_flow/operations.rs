use super::grammar;
use super::{SemanticLanguage, SemanticOperation, SemanticOperationKind, SourceRange};
use tree_sitter::Node;

pub(super) fn collect(
    node: Node<'_>,
    content: &str,
    language: SemanticLanguage,
) -> Vec<SemanticOperation> {
    let mut stack = vec![node];
    let mut operations = Vec::new();
    while let Some(current) = stack.pop() {
        if current.id() != node.id() && grammar::is_function(current) {
            continue;
        }
        if let Some((target, value)) = grammar::assignment_parts(current, language) {
            operations.push(SemanticOperation {
                kind: SemanticOperationKind::Assignment {
                    target: grammar::text(target, content),
                    value: grammar::text(value, content),
                },
                range: SourceRange::from_node(current),
            });
        }
        if let Some(callee) = grammar::call_callee(current, content) {
            operations.push(SemanticOperation {
                kind: SemanticOperationKind::Call { callee },
                range: SourceRange::from_node(current),
            });
        }
        let mut cursor = current.walk();
        let children: Vec<Node<'_>> = current.named_children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    operations.sort_by(|left, right| {
        left.range
            .byte_start
            .cmp(&right.range.byte_start)
            .then_with(|| right.range.byte_end.cmp(&left.range.byte_end))
            .then_with(|| operation_order(&left.kind).cmp(&operation_order(&right.kind)))
    });
    operations
}

fn operation_order(kind: &SemanticOperationKind) -> u8 {
    match kind {
        SemanticOperationKind::Assignment { .. } => 0,
        SemanticOperationKind::Branch { .. } => 1,
        SemanticOperationKind::Call { .. } => 2,
        SemanticOperationKind::Return { .. } => 3,
    }
}
