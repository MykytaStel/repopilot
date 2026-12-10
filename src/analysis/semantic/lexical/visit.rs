use super::model::{LexicalModule, LexicalScope, RawReference};

mod declarations;
mod references;
mod scopes;
use super::super::model::{
    ImportBinding, LexicalCoverage, Namespace, ScopeKind, ScopeLimit, SymbolDeclaration, SymbolKind,
};
use crate::analysis::symbols::{ImportedSymbolFact, SymbolKind as FactSymbolKind};
use crate::audits::context::classify::helpers::is_test_file;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use tree_sitter::Node;

pub(super) fn collect(
    path: &Path,
    content: &str,
    tree: &tree_sitter::Tree,
    imports: &[ImportedSymbolFact],
) -> LexicalModule {
    let mut collector = Collector::new(path, content, is_test_file(path));
    for import in imports {
        collector.add_import(import);
    }
    collector.visit(tree.root_node(), 0);
    LexicalModule {
        module: path.to_path_buf(),
        coverage: if collector.scope_limits.is_empty() {
            LexicalCoverage::IndexedSubset
        } else {
            LexicalCoverage::Partial
        },
        scope_limits: collector.scope_limits,
        declarations: collector.declarations,
        references: Vec::new(),
        calls: Vec::new(),
        scopes: collector.scopes,
        raw_references: collector.raw_references,
    }
}

struct Collector<'a> {
    path: &'a Path,
    content: &'a str,
    test_file: bool,
    scopes: Vec<LexicalScope>,
    declarations: Vec<SymbolDeclaration>,
    raw_references: Vec<RawReference>,
    declaration_nodes: HashSet<usize>,
    declaration_by_node: HashMap<usize, String>,
    node_scopes: HashMap<usize, usize>,
    scope_ordinals: BTreeMap<(String, ScopeKind, String), usize>,
    declaration_ordinals: BTreeMap<(String, String, SymbolKind), usize>,
    scope_limits: BTreeSet<ScopeLimit>,
}

pub(super) struct DeclarationSpec {
    pub scope: usize,
    pub name: String,
    pub kind: SymbolKind,
    pub namespace: Namespace,
    pub byte_start: usize,
    pub byte_end: usize,
    pub line_start: usize,
    pub line_end: usize,
    pub exported: bool,
    pub shape: String,
    pub bind_to_scope: bool,
}

impl<'a> Collector<'a> {
    fn new(path: &'a Path, content: &'a str, test_file: bool) -> Self {
        Self {
            path,
            content,
            test_file,
            scopes: vec![LexicalScope {
                id: "module".to_string(),
                kind: ScopeKind::Module,
                parent: None,
                bindings: BTreeMap::new(),
                function_owner: None,
            }],
            declarations: Vec::new(),
            raw_references: Vec::new(),
            declaration_nodes: HashSet::new(),
            declaration_by_node: HashMap::new(),
            node_scopes: HashMap::new(),
            scope_ordinals: BTreeMap::new(),
            declaration_ordinals: BTreeMap::new(),
            scope_limits: BTreeSet::new(),
        }
    }

    fn add_import(&mut self, import: &ImportedSymbolFact) {
        let namespace = match import.kind {
            FactSymbolKind::Value => Namespace::Value,
            FactSymbolKind::Type => Namespace::Type,
        };
        let synthetic = self.declare(DeclarationSpec {
            scope: 0,
            name: import.local_name.clone(),
            kind: SymbolKind::Import,
            namespace,
            byte_start: import.byte_start,
            byte_end: import.byte_end,
            line_start: import.line_start,
            line_end: import.line_end,
            exported: false,
            shape: format!(
                "import:{}:{}",
                import.module_specifier, import.imported_name
            ),
            bind_to_scope: true,
        });
        self.declaration_by_node
            .insert(import.byte_start, synthetic);
        if let Some(declaration) = self.declarations.last_mut() {
            declaration.import = Some(ImportBinding {
                module_specifier: import.module_specifier.clone(),
                imported_name: import.imported_name.clone(),
            });
        }
    }

    fn visit(&mut self, node: Node<'_>, inherited_scope: usize) {
        if let Some((name, kind, namespace, shape)) = self.declaration(node) {
            let declaration_scope = if node.kind() == "variable_declarator" {
                self.variable_scope(node, inherited_scope)
            } else {
                inherited_scope
            };
            self.add_node_declaration(node, declaration_scope, name, kind, namespace, shape);
        }

        let scope = if node.kind() == "program" {
            0
        } else if let Some(kind) = scope_kind(node.kind()) {
            self.new_scope(node, inherited_scope, kind)
        } else {
            inherited_scope
        };
        self.node_scopes.insert(node.id(), scope);

        if matches!(
            node.kind(),
            "function_declaration"
                | "function_expression"
                | "arrow_function"
                | "generator_function_declaration"
                | "method_definition"
        ) {
            self.add_parameters(node, scope);
        }
        if node.kind() == "catch_clause"
            && let Some(parameter) = node.child_by_field_name("parameter")
        {
            self.add_pattern(parameter, scope, SymbolKind::CatchBinding, Namespace::Value);
        }
        if node.kind() == "call_expression" {
            self.record_call(node, scope);
        }
        if matches!(node.kind(), "identifier" | "type_identifier") && self.is_reference(node) {
            self.record_reference(node, scope);
        }

        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            self.visit(child, scope);
        }
    }
}

fn scope_kind(kind: &str) -> Option<ScopeKind> {
    match kind {
        "function_declaration"
        | "function_expression"
        | "generator_function_declaration"
        | "arrow_function"
        | "method_definition" => Some(ScopeKind::Function),
        "statement_block" | "switch_body" => Some(ScopeKind::Block),
        "class_body" => Some(ScopeKind::Class),
        "catch_clause" => Some(ScopeKind::Catch),
        "for_statement" | "for_in_statement" => Some(ScopeKind::Loop),
        _ => None,
    }
}

fn scope_anchor(node: Node<'_>, content: &str) -> String {
    if let Some(name) = node.child_by_field_name("name")
        && let Ok(name) = name.utf8_text(content.as_bytes())
    {
        return name.to_string();
    }
    if node.kind() == "arrow_function"
        && let Some(parent) = node.parent()
        && parent.kind() == "variable_declarator"
        && let Some(name) = parent.child_by_field_name("name")
        && let Ok(name) = name.utf8_text(content.as_bytes())
    {
        return name.to_string();
    }
    if node.kind() == "arrow_function"
        && let Some(parent) = node.parent()
        && parent.kind() == "variable_declarator"
        && let Some(name) = parent.child_by_field_name("name")
        && let Ok(name) = name.utf8_text(content.as_bytes())
    {
        return name.to_string();
    }
    "anonymous".to_string()
}

fn declaration_shape(node: Node<'_>, kind: SymbolKind) -> String {
    let mut shape = format!("{kind:?}:{}", node.kind());
    if let Some(parameters) = node.child_by_field_name("parameters") {
        shape.push_str(&format!(":params:{}", parameters.named_child_count()));
    }
    if let Some(value) = node.child_by_field_name("value") {
        shape.push_str(&format!(":value:{}", value.kind()));
    }
    shape
}

fn has_export_ancestor(node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if parent.kind() == "export_statement" {
        return true;
    }
    matches!(
        parent.kind(),
        "lexical_declaration" | "variable_declaration"
    ) && parent
        .parent()
        .is_some_and(|grandparent| grandparent.kind() == "export_statement")
}

fn node_lines(node: Node<'_>) -> (usize, usize) {
    (node.start_position().row + 1, node.end_position().row + 1)
}
