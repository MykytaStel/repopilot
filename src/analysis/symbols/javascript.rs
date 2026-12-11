mod defaults;
use defaults::{has_direct_type_modifier, span};

use super::{ExportedSymbolFact, ImportedSymbolFact, JavaScriptSymbolFacts, SymbolKind};
use crate::languages::import_support::extract_string_literal;
use tree_sitter::Node;

pub(crate) fn extract_javascript_symbol_facts(
    content: &str,
    language_label: Option<&str>,
    tree: &tree_sitter::Tree,
) -> Option<JavaScriptSymbolFacts> {
    if !matches!(
        language_label,
        Some("TypeScript" | "TypeScript React" | "JavaScript" | "JavaScript React")
    ) {
        return None;
    }
    let root = tree.root_node();
    if root.has_error() {
        return None;
    }
    let mut facts = JavaScriptSymbolFacts::default();
    extract_program(root, content, &mut facts);
    facts.exports.sort();
    facts.exports.dedup();
    facts.re_exports.sort();
    facts.re_exports.dedup();
    facts.imports.sort();
    facts.imports.dedup();
    Some(facts)
}

fn extract_program(program: Node<'_>, content: &str, facts: &mut JavaScriptSymbolFacts) {
    let mut cursor = program.walk();
    for statement in program.named_children(&mut cursor) {
        match statement.kind() {
            "export_statement" => extract_export(statement, content, facts),
            "import_statement" => extract_import(statement, content, facts),
            _ if defaults::uncertain_supply(statement, content) => {
                facts.re_exports.push("default".to_string())
            }
            _ => {}
        }
    }
}

fn extract_export(node: Node<'_>, content: &str, facts: &mut JavaScriptSymbolFacts) {
    if node.child_by_field_name("source").is_some() {
        extract_re_export(node, content, facts);
        return;
    }
    if has_direct_kind(node, "=") {
        facts.re_exports.push("default".to_string());
        return;
    }
    if has_direct_kind(node, "default") {
        defaults::extract_export(node, content, facts);
        return;
    }
    let statement_kind = if has_direct_type_modifier(node) {
        SymbolKind::Type
    } else {
        SymbolKind::Value
    };
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        match child.kind() {
            "export_clause" => extract_export_clause(child, content, statement_kind, facts),
            "lexical_declaration" | "variable_declaration" => {
                extract_variable_declarations(child, content, statement_kind, facts)
            }
            "function_declaration" | "class_declaration" | "enum_declaration" => {
                push_declaration(child, content, SymbolKind::Value, facts)
            }
            "type_alias_declaration" | "interface_declaration" => {
                push_declaration(child, content, SymbolKind::Type, facts)
            }
            _ => {}
        }
    }
}

// Forwarded symbols are owned by another module. A wildcard re-export therefore
// makes removal claims about this module unprovable.
fn extract_re_export(node: Node<'_>, content: &str, facts: &mut JavaScriptSymbolFacts) {
    let mut cursor = node.walk();
    let mut forwards_named_symbols = false;
    for child in node.named_children(&mut cursor) {
        match child.kind() {
            "export_clause" => {
                forwards_named_symbols = true;
                collect_re_exported_names(child, content, facts);
            }
            "namespace_export" => {
                forwards_named_symbols = true;
                record_namespace_export(child, content, facts);
            }
            _ => {}
        }
    }
    if !forwards_named_symbols {
        facts.wildcard_re_export = true;
    }
}

// A namespace re-export supplies only its declared alias.
fn record_namespace_export(node: Node<'_>, content: &str, facts: &mut JavaScriptSymbolFacts) {
    match node.named_child(0).and_then(|alias| {
        alias
            .utf8_text(content.as_bytes())
            .ok()
            .filter(|text| !text.is_empty())
    }) {
        Some(alias) => facts.re_exports.push(alias.to_string()),
        // An unreadable alias is treated as an unbounded forward.
        None => facts.wildcard_re_export = true,
    }
}

fn collect_re_exported_names(clause: Node<'_>, content: &str, facts: &mut JavaScriptSymbolFacts) {
    let mut cursor = clause.walk();
    for specifier in clause.named_children(&mut cursor) {
        if specifier.kind() != "export_specifier" {
            continue;
        }
        // `export { default as loadUser } from "..."` still supplies `loadUser`,
        // so only the exported side is checked for the `default` name.
        let name = semantic_field_text(specifier, "alias", content)
            .or_else(|| semantic_field_text(specifier, "name", content));
        if let Some(name) = name {
            facts.re_exports.push(name.to_string());
        }
    }
}

fn extract_export_clause(
    clause: Node<'_>,
    content: &str,
    statement_kind: SymbolKind,
    facts: &mut JavaScriptSymbolFacts,
) {
    let mut cursor = clause.walk();
    for specifier in clause.named_children(&mut cursor) {
        if specifier.kind() != "export_specifier" {
            continue;
        }
        let local_name = semantic_field_text(specifier, "name", content);
        let name = semantic_field_text(specifier, "alias", content).or(local_name);
        if local_name == Some("default") {
            continue;
        }
        if name == Some("default") && !defaults::is_local_binding(specifier, local_name, content) {
            facts.re_exports.push("default".to_string());
            continue;
        }
        if let Some(name) = name {
            let (line_start, line_end) = span(specifier);
            facts.exports.push(ExportedSymbolFact {
                name: name.to_string(),
                local_name: local_name.map(str::to_string),
                kind: if has_direct_type_modifier(specifier) {
                    SymbolKind::Type
                } else {
                    statement_kind
                },
                line_start,
                line_end,
            });
        }
    }
}

fn extract_variable_declarations(
    declaration: Node<'_>,
    content: &str,
    kind: SymbolKind,
    facts: &mut JavaScriptSymbolFacts,
) {
    let mut cursor = declaration.walk();
    for declarator in declaration.named_children(&mut cursor) {
        if declarator.kind() == "variable_declarator" {
            push_declaration(declarator, content, kind, facts);
        }
    }
}

fn push_declaration(
    node: Node<'_>,
    content: &str,
    kind: SymbolKind,
    facts: &mut JavaScriptSymbolFacts,
) {
    if let Some(name) = field_text(node, "name", content) {
        let (line_start, line_end) = span(node);
        facts.exports.push(ExportedSymbolFact {
            name: name.to_string(),
            local_name: Some(name.to_string()),
            kind,
            line_start,
            line_end,
        });
    }
}

fn extract_import(node: Node<'_>, content: &str, facts: &mut JavaScriptSymbolFacts) {
    let Some(module_specifier) = node
        .child_by_field_name("source")
        .and_then(|source| source.utf8_text(content.as_bytes()).ok())
        .and_then(extract_string_literal)
    else {
        return;
    };
    let statement_kind = if has_direct_type_modifier(node) {
        SymbolKind::Type
    } else {
        SymbolKind::Value
    };
    defaults::extract_import(node, content, module_specifier, statement_kind, facts);
    if let Some(named_imports) = find_descendant(node, "named_imports") {
        extract_named_imports(
            named_imports,
            content,
            module_specifier,
            statement_kind,
            facts,
        );
    }
}

fn extract_named_imports(
    named_imports: Node<'_>,
    content: &str,
    module_specifier: &str,
    statement_kind: SymbolKind,
    facts: &mut JavaScriptSymbolFacts,
) {
    let mut cursor = named_imports.walk();
    for specifier in named_imports.named_children(&mut cursor) {
        if specifier.kind() != "import_specifier" {
            continue;
        }
        let Some(imported_name) = semantic_field_text(specifier, "name", content) else {
            continue;
        };
        let local_name = field_text(specifier, "alias", content).unwrap_or(imported_name);
        let (line_start, line_end) = span(specifier);
        facts.imports.push(ImportedSymbolFact {
            imported_name: imported_name.to_string(),
            local_name: local_name.to_string(),
            kind: if has_direct_type_modifier(specifier) {
                SymbolKind::Type
            } else {
                statement_kind
            },
            module_specifier: module_specifier.to_string(),
            line_start,
            line_end,
            byte_start: specifier.start_byte(),
            byte_end: specifier.end_byte(),
        });
    }
}

fn has_direct_kind(node: Node<'_>, kind: &str) -> bool {
    let mut cursor = node.walk();
    node.children(&mut cursor).any(|child| child.kind() == kind)
}

fn find_descendant<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    if node.kind() == kind {
        return Some(node);
    }
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .find_map(|child| find_descendant(child, kind))
}

fn field_text<'a>(node: Node<'_>, field: &str, content: &'a str) -> Option<&'a str> {
    node.child_by_field_name(field)?
        .utf8_text(content.as_bytes())
        .ok()
        .filter(|text| !text.is_empty())
}

fn semantic_field_text<'a>(node: Node<'_>, field: &str, content: &'a str) -> Option<&'a str> {
    let field = node.child_by_field_name(field)?;
    let text = field
        .utf8_text(content.as_bytes())
        .ok()
        .filter(|text| !text.is_empty())?;
    if field.kind() == "string" {
        extract_string_literal(text)
    } else {
        Some(text)
    }
}

#[cfg(test)]
mod tests;
