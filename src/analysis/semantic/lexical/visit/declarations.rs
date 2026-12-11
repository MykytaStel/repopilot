use super::super::super::model::{Namespace, ScopeLimit, SymbolKind};
use super::{Collector, DeclarationSpec};
use super::{declaration_shape, has_export_ancestor, node_lines};
use crate::scan::cache::stable_hash_hex;
use tree_sitter::Node;

impl Collector<'_> {
    pub(super) fn declaration(
        &mut self,
        node: Node<'_>,
    ) -> Option<(String, SymbolKind, Namespace, String)> {
        let kind = match node.kind() {
            "function_declaration" | "generator_function_declaration" => SymbolKind::Function,
            "method_definition" => SymbolKind::Method,
            "class_declaration" => SymbolKind::Class,
            "type_alias_declaration" | "interface_declaration" => SymbolKind::Type,
            "variable_declarator" => SymbolKind::Variable,
            "enum_declaration" | "namespace_declaration" | "internal_module" => {
                self.scope_limits.insert(ScopeLimit::UnsupportedDeclaration);
                return None;
            }
            _ => return None,
        };
        let name_node = node.child_by_field_name("name")?;
        if !matches!(
            name_node.kind(),
            "identifier"
                | "type_identifier"
                | "property_identifier"
                | "private_property_identifier"
        ) {
            self.scope_limits.insert(ScopeLimit::DestructuringBinding);
            return None;
        }
        let name = name_node
            .utf8_text(self.content.as_bytes())
            .ok()?
            .to_string();
        let namespace = if kind == SymbolKind::Type {
            Namespace::Type
        } else {
            Namespace::Value
        };
        let shape = declaration_shape(node, kind);
        Some((name, kind, namespace, shape))
    }

    pub(super) fn add_node_declaration(
        &mut self,
        node: Node<'_>,
        scope: usize,
        name: String,
        kind: SymbolKind,
        namespace: Namespace,
        shape: String,
    ) {
        let (start, end) = (node.start_byte(), node.end_byte());
        let (line_start, line_end) = node_lines(node);
        let name_node = node.child_by_field_name("name").unwrap_or(node);
        let id = self.declare(DeclarationSpec {
            scope,
            name,
            kind,
            namespace,
            byte_start: start,
            byte_end: end,
            line_start,
            line_end,
            exported: kind != SymbolKind::Method && has_export_ancestor(node),
            shape,
            bind_to_scope: kind != SymbolKind::Method,
        });
        self.declaration_nodes.insert(name_node.id());
        self.declaration_by_node.insert(node.id(), id.clone());
        self.declaration_by_node.insert(name_node.id(), id);
    }

    pub(super) fn declare(&mut self, spec: DeclarationSpec) -> String {
        let id = self.declaration_id(&spec);
        let index = self.declarations.len();
        self.declarations.push(self.build_declaration(&spec, &id));
        if spec.bind_to_scope {
            self.scopes[spec.scope]
                .bindings
                .entry(spec.name)
                .or_default()
                .push(index);
        }
        id
    }

    fn declaration_id(&mut self, spec: &DeclarationSpec) -> String {
        let scope_id = self.scopes[spec.scope].id.clone();
        let ordinal = self
            .declaration_ordinals
            .entry((scope_id.clone(), spec.name.clone(), spec.kind))
            .or_default();
        let identity = format!(
            "{}\0{}\0{}\0{:?}\0{}",
            self.path.display(),
            scope_id,
            spec.name,
            spec.kind,
            *ordinal
        );
        *ordinal += 1;
        stable_hash_hex(identity.as_bytes())[..20].to_string()
    }

    fn build_declaration(
        &self,
        spec: &DeclarationSpec,
        id: &str,
    ) -> super::super::super::model::SymbolDeclaration {
        super::super::super::model::SymbolDeclaration {
            id: id.to_string(),
            module: self.path.to_path_buf(),
            name: spec.name.clone(),
            kind: spec.kind,
            namespace: spec.namespace,
            scope_id: self.scopes[spec.scope].id.clone(),
            scope_kind: self.scopes[spec.scope].kind,
            line_start: spec.line_start,
            line_end: spec.line_end,
            byte_start: spec.byte_start,
            byte_end: spec.byte_end,
            exported: spec.exported,
            import: None,
            shape: spec.shape.clone(),
            content_hash: self
                .content
                .get(spec.byte_start..spec.byte_end)
                .map(|snippet| stable_hash_hex(snippet.as_bytes()))
                .unwrap_or_default(),
        }
    }
}
