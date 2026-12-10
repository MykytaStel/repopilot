use super::super::super::model::{Namespace, ScopeKind, ScopeLimit, SymbolKind};
use super::super::model::LexicalScope;
use super::{Collector, DeclarationSpec};
use super::{node_lines, scope_anchor};
use std::collections::BTreeMap;
use tree_sitter::Node;

impl Collector<'_> {
    pub(super) fn new_scope(&mut self, node: Node<'_>, parent: usize, kind: ScopeKind) -> usize {
        let anchor = scope_anchor(node, self.content);
        let parent_id = self.scopes[parent].id.clone();
        let ordinal = self
            .scope_ordinals
            .entry((parent_id.clone(), kind, anchor.clone()))
            .or_default();
        let id = format!("{parent_id}/{kind:?}:{anchor}#{ordinal}");
        *ordinal += 1;
        let owner = if kind == ScopeKind::Function {
            self.function_owner(node, parent)
                .or_else(|| self.scopes[parent].function_owner.clone())
        } else {
            self.scopes[parent].function_owner.clone()
        };
        let index = self.scopes.len();
        self.scopes.push(LexicalScope {
            id,
            kind,
            parent: Some(parent),
            bindings: BTreeMap::new(),
            function_owner: owner,
        });
        index
    }

    fn function_owner(&self, node: Node<'_>, parent: usize) -> Option<String> {
        if let Some(name) = node.child_by_field_name("name")
            && let Some(id) = self.declaration_by_node.get(&name.id())
        {
            return Some(id.clone());
        }
        if node.kind() == "arrow_function"
            && let Some(parent_node) = node.parent()
            && parent_node.kind() == "variable_declarator"
        {
            return self.declaration_by_node.get(&parent_node.id()).cloned();
        }
        self.scopes[parent].function_owner.clone()
    }

    pub(super) fn variable_scope(&self, node: Node<'_>, current: usize) -> usize {
        let is_var = node
            .parent()
            .is_some_and(|parent| parent.kind() == "variable_declaration");
        if !is_var {
            return current;
        }
        let mut scope = current;
        while self.scopes[scope].kind != ScopeKind::Function
            && self.scopes[scope].kind != ScopeKind::Module
        {
            let Some(parent) = self.scopes[scope].parent else {
                break;
            };
            scope = parent;
        }
        scope
    }

    pub(super) fn add_parameters(&mut self, node: Node<'_>, scope: usize) {
        let Some(parameters) = node.child_by_field_name("parameters") else {
            return;
        };
        let mut cursor = parameters.walk();
        for parameter in parameters.named_children(&mut cursor) {
            self.add_pattern(parameter, scope, SymbolKind::Parameter, Namespace::Value);
        }
    }

    pub(super) fn add_pattern(
        &mut self,
        node: Node<'_>,
        scope: usize,
        kind: SymbolKind,
        ns: Namespace,
    ) {
        if node.kind() == "identifier" || node.kind() == "type_identifier" {
            let Some(name) = node.utf8_text(self.content.as_bytes()).ok() else {
                return;
            };
            let (line_start, line_end) = node_lines(node);
            let (byte_start, byte_end) = (node.start_byte(), node.end_byte());
            let id = self.declare(DeclarationSpec {
                scope,
                name: name.to_string(),
                kind,
                namespace: ns,
                byte_start,
                byte_end,
                line_start,
                line_end,
                exported: false,
                shape: format!("{kind:?}:binding"),
                bind_to_scope: true,
            });
            self.declaration_nodes.insert(node.id());
            self.declaration_by_node.insert(node.id(), id);
            return;
        }
        if matches!(
            node.kind(),
            "assignment_pattern" | "required_parameter" | "optional_parameter" | "rest_pattern"
        ) && let Some(pattern) = node
            .child_by_field_name("left")
            .or_else(|| node.child_by_field_name("pattern"))
            .or_else(|| node.named_child(0))
        {
            self.add_pattern(pattern, scope, kind, ns);
            return;
        }
        self.scope_limits.insert(ScopeLimit::DestructuringBinding);
    }
}
