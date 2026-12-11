use super::lexical::LexicalModule;
use super::model::{
    DirectCallSite, ImportReference, IndexError, LexicalReference, ModuleCoverage, ModuleSurface,
    SymbolDeclaration,
};
use super::{resolution, surface};
use crate::analysis::symbols::ImportedSymbolFact;
use crate::graph::resolver::normalize_path;
use crate::scan::facts::{FileFacts, ScanFacts};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Bounded per-module source budget for the opt-in pilot.
pub const MAX_MODULE_BYTES: usize = 1024 * 1024;

/// Source already acquired by the caller. Paths must be repository-relative.
pub struct SourceModule<'a> {
    pub path: &'a Path,
    pub content: &'a str,
}

/// Deterministic in-memory output. It does not change scan findings or gates.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SymbolIndex {
    pub schema_version: u32,
    pub modules: BTreeMap<PathBuf, ModuleSurface>,
    /// Module import references with their observed export resolution.
    pub references: Vec<ImportReference>,
    pub declarations: Vec<SymbolDeclaration>,
    pub lexical_references: Vec<LexicalReference>,
    pub calls: Vec<DirectCallSite>,
}

impl SymbolIndex {
    pub fn from_sources<'a>(
        root: &Path,
        sources: impl IntoIterator<Item = SourceModule<'a>>,
    ) -> Result<Self, IndexError> {
        validate_root(root)?;
        let mut modules = BTreeMap::new();
        let mut imports = BTreeMap::new();
        let mut lexical = BTreeMap::new();
        for source in sources {
            let path = surface::checked_path(source.path)?;
            if modules.contains_key(&path) {
                return Err(IndexError::DuplicatePath(path));
            }
            let analysis = surface::analyze_source(&path, source.content, MAX_MODULE_BYTES);
            modules.insert(path.clone(), analysis.surface);
            imports.insert(path.clone(), analysis.imports);
            lexical.insert(path, analysis.lexical);
        }
        Ok(Self::from_parts(root, modules, imports, lexical))
    }

    /// Reuses parsed scan facts without rereading source. Lexical declarations
    /// and calls stay unavailable because the cached facts do not contain them.
    pub fn from_scan_facts(facts: &ScanFacts) -> Result<Self, IndexError> {
        let root = &facts.root_path;
        validate_root(root)?;
        let mut modules = BTreeMap::new();
        let mut imports = BTreeMap::new();
        for file in &facts.files {
            let relative = if file.path.is_absolute() {
                file.path
                    .strip_prefix(root)
                    .map_err(|_| IndexError::InvalidPath(file.path.clone()))?
            } else {
                file.path.as_path()
            };
            let path = surface::checked_path(relative)?;
            if modules.contains_key(&path) {
                return Err(IndexError::DuplicatePath(path));
            }
            let (module_surface, module_imports) = scan_module_facts(facts, file, &path);
            imports.insert(path.clone(), module_imports);
            modules.insert(path, module_surface);
        }
        Ok(Self::from_parts(root, modules, imports, BTreeMap::new()))
    }

    fn from_parts(
        root: &Path,
        modules: BTreeMap<PathBuf, ModuleSurface>,
        imports: BTreeMap<PathBuf, Vec<ImportedSymbolFact>>,
        lexical: BTreeMap<PathBuf, Option<LexicalModule>>,
    ) -> Self {
        let mut references = Vec::new();
        for (module, imports) in imports {
            for import in imports {
                let resolved = resolution::resolve_observed(root, &modules, &module, &import);
                references.push(ImportReference {
                    resolution: resolved,
                    module: module.clone(),
                    module_specifier: import.module_specifier,
                    imported_name: import.imported_name,
                    local_name: import.local_name,
                    namespace: super::model::Namespace::from_kind(import.kind),
                    line_start: import.line_start,
                    line_end: import.line_end,
                    byte_start: import.byte_start,
                    byte_end: import.byte_end,
                });
            }
        }
        let (declarations, lexical_references, calls) = collect_lexical(lexical);
        Self {
            schema_version: 2,
            modules,
            references,
            declarations,
            lexical_references,
            calls,
        }
    }
}

fn scan_module_facts(
    facts: &ScanFacts,
    file: &FileFacts,
    path: &Path,
) -> (ModuleSurface, Vec<ImportedSymbolFact>) {
    let unavailable = |coverage| {
        (
            surface::unavailable_surface(coverage),
            Vec::<ImportedSymbolFact>::new(),
        )
    };
    let Some(language) = surface::language(path) else {
        return unavailable(ModuleCoverage::UnsupportedLanguage);
    };
    let Some(artifact) = facts.artifact(&file.path) else {
        return unavailable(ModuleCoverage::FactsUnavailable);
    };
    if !artifact.has_complete_parsed_facts() {
        return unavailable(ModuleCoverage::FactsUnavailable);
    }
    if !artifact.syntax.parsed {
        return unavailable(ModuleCoverage::ParseUnavailable);
    }
    if artifact.syntax.has_errors {
        return unavailable(ModuleCoverage::SyntaxErrors);
    }
    if artifact.language.as_deref() != Some(language) {
        return unavailable(ModuleCoverage::FactsUnavailable);
    }
    artifact
        .javascript_symbols
        .as_ref()
        .map(|symbols| surface::surface_from_facts(path, symbols.clone()))
        .unwrap_or_else(|| unavailable(ModuleCoverage::FactsUnavailable))
}

fn collect_lexical(
    modules: BTreeMap<PathBuf, Option<LexicalModule>>,
) -> (
    Vec<SymbolDeclaration>,
    Vec<LexicalReference>,
    Vec<DirectCallSite>,
) {
    let mut declarations = Vec::new();
    let mut references = Vec::new();
    let mut calls = Vec::new();
    for (_, module) in modules {
        let Some(module) = module else { continue };
        declarations.extend(module.declarations);
        references.extend(module.references);
        calls.extend(module.calls);
    }
    (declarations, references, calls)
}

fn validate_root(root: &Path) -> Result<(), IndexError> {
    if !root.is_absolute() || normalize_path(root) != root {
        return Err(IndexError::InvalidRoot);
    }
    Ok(())
}
