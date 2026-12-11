//! CFG-backed test-contract checks for a deliberately small syntax subset.

use crate::analysis::semantic::{FlowCoverage, FunctionFlow, SemanticIr};
use crate::review::signals::content::ReviewSource;
use tree_sitter::Node;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct TestSemanticFacts {
    body_range: Option<(usize, usize)>,
    function_range: Option<(usize, usize)>,
    is_async: bool,
    sites: Vec<AssertionSite>,
    pub(super) unreachable_lines: Vec<usize>,
    pub(super) trivialized_lines: Vec<usize>,
    pub(super) detached_async_lines: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AssertionSite {
    byte_start: usize,
    byte_end: usize,
    line: usize,
    negative_dom_query: bool,
    wait_for_start: Option<usize>,
    detached_async: bool,
}

impl TestSemanticFacts {
    pub(super) fn of(test: Node<'_>, content: &str) -> Self {
        let Some(function) = test_function(test) else {
            return Self::default();
        };
        let Some(body) = function.child_by_field_name("body") else {
            return Self::default();
        };
        let header = content
            .get(function.start_byte()..body.start_byte())
            .unwrap_or_default()
            .trim_start();
        Self {
            body_range: Some((body.start_byte(), body.end_byte())),
            function_range: Some((function.start_byte(), function.end_byte())),
            is_async: header.starts_with("async"),
            ..Self::default()
        }
    }

    pub(super) fn record(&mut self, node: Node<'_>, content: &str) {
        let function_range = self.function_range;
        self.sites.push(AssertionSite {
            byte_start: node.start_byte(),
            byte_end: node.end_byte(),
            line: node.start_position().row + 1,
            negative_dom_query: is_negative_dom_query(node, content),
            wait_for_start: function_range
                .and_then(|range| wait_for_ancestor(node, range, content)),
            detached_async: self.is_async
                && function_range
                    .is_some_and(|range| is_detached_promise_matcher(node, range, content)),
        });
    }

    fn annotate(&mut self, ir: &SemanticIr) {
        self.unreachable_lines.clear();
        self.trivialized_lines.clear();
        self.detached_async_lines.clear();
        let test_flow = self.body_range.and_then(|range| {
            ir.functions
                .iter()
                .find(|flow| (flow.body_range.byte_start, flow.body_range.byte_end) == range)
        });
        for site in &self.sites {
            let assertion_flow = enclosing_flow(&ir.functions, site.byte_start, site.byte_end);
            if assertion_flow.and_then(|flow| flow.reachable_at(site.byte_start)) == Some(false) {
                self.unreachable_lines.push(site.line);
            }
            if site.negative_dom_query
                && site.wait_for_start.is_some_and(|byte| {
                    test_flow.is_some_and(|flow| flow.call_dominates("unmount", byte))
                })
            {
                self.trivialized_lines.push(site.line);
            }
            if site.detached_async {
                self.detached_async_lines.push(site.line);
            }
        }
        self.unreachable_lines.sort_unstable();
        self.trivialized_lines.sort_unstable();
        self.detached_async_lines.sort_unstable();
    }
}

pub(super) fn annotate(source: &ReviewSource, scan: &mut super::scan::Scan) {
    let (Some(tree), Some(label)) = (source.tree(), source.language_label()) else {
        return;
    };
    let ir = SemanticIr::from_tree(source.content(), label, tree);
    for test in &mut scan.tests {
        test.semantic.annotate(&ir);
    }
}

fn enclosing_flow(functions: &[FunctionFlow], start: usize, end: usize) -> Option<&FunctionFlow> {
    functions
        .iter()
        .filter(|flow| flow.body_range.byte_start <= start && flow.body_range.byte_end >= end)
        .min_by_key(|flow| {
            flow.body_range
                .byte_end
                .saturating_sub(flow.body_range.byte_start)
        })
        .filter(|flow| flow.coverage == FlowCoverage::Complete)
}

fn test_function(test: Node<'_>) -> Option<Node<'_>> {
    if is_function(test) {
        return Some(test);
    }
    if !matches!(test.kind(), "call_expression" | "call") {
        return None;
    }
    let arguments = test.child_by_field_name("arguments")?;
    let mut cursor = arguments.walk();
    arguments
        .named_children(&mut cursor)
        .find(|child| is_function(*child))
}

fn is_function(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "arrow_function"
            | "function_expression"
            | "function_declaration"
            | "function_definition"
            | "function_item"
            | "method_definition"
            | "method_declaration"
            | "func_literal"
            | "closure_expression"
    )
}

fn wait_for_ancestor(
    node: Node<'_>,
    function_range: (usize, usize),
    content: &str,
) -> Option<usize> {
    let mut current = node.parent();
    while let Some(candidate) = current {
        if candidate.start_byte() < function_range.0 || candidate.end_byte() > function_range.1 {
            return None;
        }
        if matches!(candidate.kind(), "call_expression" | "call")
            && candidate
                .child_by_field_name("function")
                .or_else(|| candidate.child(0))
                .and_then(|callee| callee.utf8_text(content.as_bytes()).ok())
                .is_some_and(|callee| callee.trim() == "waitFor")
        {
            return Some(candidate.start_byte());
        }
        current = candidate.parent();
    }
    None
}

fn is_negative_dom_query(node: Node<'_>, content: &str) -> bool {
    let Ok(text) = node.utf8_text(content.as_bytes()) else {
        return false;
    };
    let compact: String = text.split_whitespace().collect();
    compact.contains("expect(screen.queryBy") && compact.contains(").not.toBeInTheDocument(")
}

fn is_detached_promise_matcher(
    node: Node<'_>,
    function_range: (usize, usize),
    content: &str,
) -> bool {
    let Ok(text) = node.utf8_text(content.as_bytes()) else {
        return false;
    };
    let compact: String = text.split_whitespace().collect();
    if !compact.contains(".resolves.") && !compact.contains(".rejects.") {
        return false;
    }
    let mut current = node.parent();
    while let Some(candidate) = current {
        if (candidate.start_byte(), candidate.end_byte()) == function_range {
            return true;
        }
        if candidate.start_byte() < function_range.0 || candidate.end_byte() > function_range.1 {
            return false;
        }
        if is_function(candidate)
            && (candidate.start_byte(), candidate.end_byte()) != function_range
        {
            return false;
        }
        if matches!(
            candidate.kind(),
            "await_expression" | "return_statement" | "return_expression"
        ) {
            return false;
        }
        current = candidate.parent();
    }
    true
}
