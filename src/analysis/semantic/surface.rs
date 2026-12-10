use super::lexical::{self, LexicalModule};
use super::model::{ExportSymbol, ModuleCoverage, ModuleSurface, Namespace};
use crate::analysis::parse::ParsedFile;
use crate::analysis::symbols::{ImportedSymbolFact, JavaScriptSymbolFacts};
use std::path::{Component, Path, PathBuf};

pub(super) struct ModuleAnalysis {
    pub surface: ModuleSurface,
    pub imports: Vec<ImportedSymbolFact>,
    pub lexical: Option<LexicalModule>,
}

pub(super) fn checked_path(path: &Path) -> Result<PathBuf, super::IndexError> {
    if path.as_os_str().is_empty()
        || path.to_str().is_none()
        || !path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
    {
        return Err(super::IndexError::InvalidPath(path.to_path_buf()));
    }
    Ok(path.components().collect())
}

pub(super) fn language(path: &Path) -> Option<&'static str> {
    match path.extension()?.to_str()? {
        "ts" => Some("TypeScript"),
        "tsx" => Some("TypeScript React"),
        "js" | "mjs" => Some("JavaScript"),
        "jsx" => Some("JavaScript React"),
        _ => None,
    }
}

pub(super) fn analyze_source(path: &Path, content: &str, max_bytes: usize) -> ModuleAnalysis {
    let unavailable = |coverage| ModuleAnalysis {
        surface: ModuleSurface::unavailable(coverage),
        imports: Vec::new(),
        lexical: None,
    };
    let Some(label) = language(path) else {
        return unavailable(ModuleCoverage::UnsupportedLanguage);
    };
    if content.len() > max_bytes {
        return unavailable(ModuleCoverage::SourceBudgetExceeded);
    }
    let parsed = ParsedFile::new(content, Some(label));
    let Some(tree) = parsed.tree() else {
        return unavailable(ModuleCoverage::ParseUnavailable);
    };
    if tree.root_node().has_error() {
        return unavailable(ModuleCoverage::SyntaxErrors);
    }
    let Some(facts) = crate::analysis::symbols::extract_symbol_facts(content, Some(label), tree)
    else {
        return unavailable(ModuleCoverage::ParseUnavailable);
    };
    let mut lexical = lexical::index_module(path, content, tree, &facts.imports);
    let (mut surface, imports) = surface_from_facts(path, facts);
    for declaration in &mut lexical.declarations {
        declaration.exported |= surface.exports.values().flatten().any(|export| {
            export.namespace == declaration.namespace
                && declaration.scope_kind == super::model::ScopeKind::Module
                && export.local_name.as_deref().unwrap_or(&export.name) == declaration.name
        });
    }
    surface.lexical_coverage = lexical.coverage;
    surface.scope_limits = std::mem::take(&mut lexical.scope_limits);
    ModuleAnalysis {
        surface,
        imports,
        lexical: Some(lexical),
    }
}

pub(super) fn surface_from_facts(
    path: &Path,
    facts: JavaScriptSymbolFacts,
) -> (ModuleSurface, Vec<ImportedSymbolFact>) {
    let mut surface = ModuleSurface::unavailable(ModuleCoverage::IndexedSurface);
    surface.forwarded_names = facts.re_exports.into_iter().collect();
    surface.wildcard_forwarding = facts.wildcard_re_export;
    for export in facts.exports {
        let symbol = ExportSymbol {
            module: path.to_path_buf(),
            name: export.name,
            local_name: export.local_name,
            namespace: Namespace::from_kind(export.kind),
            line_start: export.line_start,
            line_end: export.line_end,
        };
        surface
            .exports
            .entry(symbol.name.clone())
            .or_default()
            .push(symbol);
    }
    (surface, facts.imports)
}

pub(super) fn unavailable_surface(coverage: ModuleCoverage) -> ModuleSurface {
    ModuleSurface::unavailable(coverage)
}
