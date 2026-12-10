use super::super::super::model::ReferenceKind;
use super::super::model::RawReference;
use super::Collector;
use super::node_lines;
use tree_sitter::Node;

impl Collector<'_> {
    pub(super) fn record_reference(&mut self, node: Node<'_>, scope: usize) {
        let Some(name) = node.utf8_text(self.content.as_bytes()).ok() else {
            return;
        };
        let Some(parent) = node.parent() else {
            return;
        };
        let kind = if parent.kind() == "call_expression"
            && parent
                .child_by_field_name("function")
                .is_some_and(|callee| callee.id() == node.id())
        {
            ReferenceKind::Call
        } else if node.kind() == "type_identifier" {
            ReferenceKind::Type
        } else {
            ReferenceKind::Read
        };
        let (line, _) = node_lines(node);
        self.raw_references.push(RawReference {
            name: name.to_string(),
            kind,
            scope_index: scope,
            line,
            byte_start: node.start_byte(),
            byte_end: node.end_byte(),
            is_test_file: self.test_file,
            unsupported_call_shape: false,
        });
    }

    pub(super) fn record_call(&mut self, node: Node<'_>, scope: usize) {
        let Some(callee) = node.child_by_field_name("function") else {
            return;
        };
        if callee.kind() == "identifier" {
            return;
        }
        let Some(name) = callee.utf8_text(self.content.as_bytes()).ok() else {
            return;
        };
        let (line, _) = node_lines(node);
        self.raw_references.push(RawReference {
            name: name.to_string(),
            kind: ReferenceKind::Call,
            scope_index: scope,
            line,
            byte_start: callee.start_byte(),
            byte_end: callee.end_byte(),
            is_test_file: self.test_file,
            unsupported_call_shape: true,
        });
    }

    pub(super) fn is_reference(&self, node: Node<'_>) -> bool {
        if self.declaration_nodes.contains(&node.id()) {
            return false;
        }
        let Some(parent) = node.parent() else {
            return false;
        };
        if matches!(
            parent.kind(),
            "import_specifier" | "export_specifier" | "import_clause" | "namespace_import"
        ) {
            return false;
        }
        if parent.kind() == "member_expression"
            && parent
                .child_by_field_name("property")
                .is_some_and(|property| property.id() == node.id())
        {
            return false;
        }
        if parent.kind() == "pair"
            && parent
                .child_by_field_name("key")
                .is_some_and(|key| key.id() == node.id())
        {
            return false;
        }
        !matches!(
            parent.kind(),
            "break_statement" | "continue_statement" | "labeled_statement"
        )
    }
}
