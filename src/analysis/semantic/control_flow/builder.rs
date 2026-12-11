use super::MAX_IR_FUNCTIONS;
use super::function::FunctionBuilder;
use super::grammar;
use super::model::{FlowCoverage, SemanticIr, SemanticLanguage};
use tree_sitter::Node;

pub(super) fn within_node_budget(root: Node<'_>, budget: usize) -> bool {
    let mut stack = vec![root];
    let mut visited = 0;
    while let Some(node) = stack.pop() {
        visited += 1;
        if visited > budget {
            return false;
        }
        let mut cursor = node.walk();
        stack.extend(node.children(&mut cursor));
    }
    true
}

pub(super) fn build(content: &str, root: Node<'_>, language: SemanticLanguage) -> SemanticIr {
    let mut functions = Vec::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if push_function(&mut functions, node, content, language) {
            functions.truncate(MAX_IR_FUNCTIONS);
            return SemanticIr::from_functions(functions, FlowCoverage::FunctionBudgetExceeded);
        }
        let mut cursor = node.walk();
        let children: Vec<Node<'_>> = node.named_children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    functions.sort_by_key(|function| function.range.byte_start);
    let coverage = if functions
        .iter()
        .any(|function| function.coverage == FlowCoverage::Partial)
    {
        FlowCoverage::Partial
    } else {
        FlowCoverage::Complete
    };
    SemanticIr::from_functions(functions, coverage)
}

fn push_function(
    functions: &mut Vec<super::model::FunctionFlow>,
    node: Node<'_>,
    content: &str,
    language: SemanticLanguage,
) -> bool {
    if !grammar::is_function(node) {
        return false;
    }
    let Some(body) = grammar::body(node) else {
        return false;
    };
    functions.push(FunctionBuilder::new(content, language, node, body).build());
    functions.len() > MAX_IR_FUNCTIONS
}
