use super::{SemanticLanguage, SourceRange};
use tree_sitter::Node;

pub(super) fn is_function(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "function_declaration"
            | "generator_function_declaration"
            | "function_expression"
            | "arrow_function"
            | "function_definition"
            | "function_item"
            | "method_definition"
            | "method_declaration"
            | "func_literal"
            | "closure_expression"
    )
}

pub(super) fn body(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("body")
}

pub(super) fn function_name(node: Node<'_>, content: &str) -> Option<String> {
    node.child_by_field_name("name")
        .and_then(|name| text(name, content))
        .or_else(|| {
            let parent = node.parent()?;
            (parent.kind() == "variable_declarator")
                .then(|| {
                    parent
                        .child_by_field_name("name")
                        .and_then(|name| text(name, content))
                })
                .flatten()
        })
}

pub(super) fn statements(node: Node<'_>) -> Vec<Node<'_>> {
    if !matches!(
        node.kind(),
        "block"
            | "statement_block"
            | "compound_statement"
            | "program"
            | "source_file"
            | "statement_list"
            | "else_clause"
            | "elif_clause"
    ) {
        return vec![node];
    }
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .filter(|child| !matches!(child.kind(), "comment" | "line_comment" | "block_comment"))
        .collect()
}

pub(super) fn is_statement_container(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "else_clause" | "block" | "statement_block" | "compound_statement" | "statement_list"
    )
}

pub(super) fn branch(node: Node<'_>, language: SemanticLanguage) -> Option<Node<'_>> {
    let candidate = if matches!(node.kind(), "if_statement" | "if_expression") {
        node
    } else if node.kind() == "expression_statement" {
        node.named_child(0)?
    } else {
        return None;
    };
    let recognized = match language {
        SemanticLanguage::Rust => candidate.kind() == "if_expression",
        SemanticLanguage::Python => {
            matches!(candidate.kind(), "if_statement" | "elif_clause")
        }
        _ => candidate.kind() == "if_statement" || candidate.kind() == "if_expression",
    };
    recognized.then_some(candidate)
}

pub(super) fn branch_condition(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("condition")
}

pub(super) fn branch_bodies(node: Node<'_>) -> (Option<Node<'_>>, Option<Node<'_>>) {
    let then_body = node
        .child_by_field_name("consequence")
        .or_else(|| node.child_by_field_name("body"));
    (then_body, node.child_by_field_name("alternative"))
}

pub(super) fn is_return(node: Node<'_>) -> Option<Node<'_>> {
    if matches!(node.kind(), "return_statement" | "return_expression") {
        return Some(node);
    }
    (node.kind() == "expression_statement")
        .then(|| node.named_child(0))
        .flatten()
        .filter(|child| child.kind() == "return_expression")
}

pub(super) fn return_value(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("value").or_else(|| {
        (node.named_child_count() > 0)
            .then(|| node.named_child(0))
            .flatten()
    })
}

pub(super) fn unsupported_control(node: Node<'_>) -> bool {
    let candidate = if node.kind() == "expression_statement" {
        node.named_child(0).unwrap_or(node)
    } else {
        node
    };
    matches!(
        candidate.kind(),
        "for_statement"
            | "for_in_statement"
            | "while_statement"
            | "do_statement"
            | "for_expression"
            | "while_expression"
            | "loop_expression"
            | "switch_statement"
            | "switch_expression"
            | "expression_switch_statement"
            | "type_switch_statement"
            | "select_statement"
            | "match_expression"
            | "try_statement"
            | "try_expression"
            | "throw_statement"
            | "raise_statement"
    )
}

pub(super) fn assignment_parts(
    node: Node<'_>,
    language: SemanticLanguage,
) -> Option<(Node<'_>, Node<'_>)> {
    let kind = node.kind();
    let assignment = match language {
        SemanticLanguage::JavaScript => {
            matches!(kind, "variable_declarator" | "assignment_expression")
        }
        SemanticLanguage::Python => matches!(kind, "assignment" | "augmented_assignment"),
        SemanticLanguage::Go => matches!(kind, "short_var_declaration" | "assignment_statement"),
        SemanticLanguage::Rust => matches!(kind, "let_declaration" | "assignment_expression"),
    };
    if !assignment {
        return None;
    }
    let target = node
        .child_by_field_name("name")
        .or_else(|| node.child_by_field_name("left"))
        .or_else(|| node.child_by_field_name("pattern"))?;
    let value = node
        .child_by_field_name("value")
        .or_else(|| node.child_by_field_name("right"))?;
    Some((target, value))
}

pub(super) fn call_callee(node: Node<'_>, content: &str) -> Option<String> {
    if !matches!(node.kind(), "call_expression" | "call") {
        return None;
    }
    node.child_by_field_name("function")
        .or_else(|| node.child(0))
        .and_then(|callee| text(callee, content))
}

pub(super) fn text(node: Node<'_>, content: &str) -> Option<String> {
    let value = node.utf8_text(content.as_bytes()).ok()?;
    Some(
        value
            .split_whitespace()
            .collect::<String>()
            .chars()
            .take(120)
            .collect(),
    )
}

pub(super) fn constant_boolean(node: Node<'_>, content: &str) -> Option<bool> {
    match normalize_condition(node.utf8_text(content.as_bytes()).ok()?) {
        "true" | "True" => Some(true),
        "false" | "False" => Some(false),
        _ => None,
    }
}

fn normalize_condition(mut text: &str) -> &str {
    text = text.trim();
    while text.starts_with('(') && text.ends_with(')') && text.len() >= 2 {
        text = text[1..text.len() - 1].trim();
    }
    text
}

pub(super) fn anchor_range(node: Node<'_>) -> SourceRange {
    let mut range = SourceRange::from_node(node);
    range.byte_end = range.byte_start.saturating_add(1).min(range.byte_end);
    range.line_end = range.line_start;
    range
}
