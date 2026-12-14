use super::types::SymbolResolutionIssue;
use crate::analysis::semantic::{
    DirectCallSite, ImportBinding, ImportReference, LocalResolution, Resolution, SymbolDeclaration,
    SymbolIndex, export_identity,
};
use std::collections::BTreeMap;
use std::path::Path;

type ModuleImports<'a> = BTreeMap<&'a str, Vec<&'a ImportReference>>;

/// Borrowed lookup tables shared by every call in one revision.
pub(super) struct CallLookup<'a> {
    declarations: BTreeMap<&'a str, &'a SymbolDeclaration>,
    imports: BTreeMap<&'a Path, ModuleImports<'a>>,
}

impl<'a> CallLookup<'a> {
    pub(super) fn new(index: &'a SymbolIndex) -> Self {
        let mut declarations = BTreeMap::new();
        for declaration in &index.declarations {
            declarations
                .entry(declaration.id.as_str())
                .or_insert(declaration);
        }
        let mut imports: BTreeMap<&Path, ModuleImports<'_>> = BTreeMap::new();
        for reference in &index.references {
            imports
                .entry(reference.module.as_path())
                .or_default()
                .entry(reference.local_name.as_str())
                .or_default()
                .push(reference);
        }
        Self {
            declarations,
            imports,
        }
    }

    pub(super) fn declaration(&self, id: &str) -> Option<&'a SymbolDeclaration> {
        self.declarations.get(id).copied()
    }

    pub(super) fn references(&self, module: &Path, name: &str) -> &[&'a ImportReference] {
        self.imports
            .get(module)
            .and_then(|imports| imports.get(name))
            .map_or(&[], Vec::as_slice)
    }
}

pub(super) enum CallTarget {
    Resolved(String),
    Unresolved(SymbolResolutionIssue),
}

pub(super) fn resolve_call(
    index: &SymbolIndex,
    lookup: &CallLookup<'_>,
    call: &DirectCallSite,
) -> CallTarget {
    let LocalResolution::Unique { declaration_id } = &call.resolution else {
        return CallTarget::Unresolved(SymbolResolutionIssue {
            path: call.module.to_string_lossy().into_owned(),
            line: call.line,
            callee: call.callee.clone(),
            reason: format!("{:?}", call.resolution),
            candidates: local_candidates(lookup, &call.resolution),
            is_test: call.is_test_file,
        });
    };
    let Some(declaration) = lookup.declaration(declaration_id) else {
        return unresolved(call, "declaration facts are unavailable", Vec::new());
    };
    let Some(binding) = &declaration.import else {
        return CallTarget::Resolved(declaration.id.clone());
    };
    resolve_import(
        index,
        lookup,
        call,
        declaration.module.as_path(),
        &declaration.name,
        binding,
    )
}

fn resolve_import(
    index: &SymbolIndex,
    lookup: &CallLookup<'_>,
    call: &DirectCallSite,
    module: &std::path::Path,
    local_name: &str,
    binding: &ImportBinding,
) -> CallTarget {
    let references = matching_import_references(lookup, module, local_name, binding);
    if references.len() != 1 {
        return unresolved(
            call,
            "import binding has no unique observed reference",
            references
                .iter()
                .map(|reference| reference.module_specifier.clone())
                .collect(),
        );
    }
    resolve_import_reference(index, call, references[0])
}

fn matching_import_references<'a>(
    lookup: &CallLookup<'a>,
    module: &Path,
    local_name: &str,
    binding: &ImportBinding,
) -> Vec<&'a ImportReference> {
    lookup
        .references(module, local_name)
        .iter()
        .copied()
        .filter(|reference| {
            reference.module_specifier == binding.module_specifier
                && reference.imported_name == binding.imported_name
        })
        .collect()
}

fn resolve_import_reference(
    index: &SymbolIndex,
    call: &DirectCallSite,
    reference: &ImportReference,
) -> CallTarget {
    match &reference.resolution {
        Resolution::UniqueObserved { export } => CallTarget::Resolved(export_id(index, export)),
        Resolution::AmbiguousModules { candidates } => unresolved(
            call,
            "ambiguous module candidates",
            candidates
                .iter()
                .map(|path| path.to_string_lossy().into_owned())
                .collect(),
        ),
        Resolution::AmbiguousExports { candidates } => unresolved(
            call,
            "ambiguous export occurrences",
            candidates
                .iter()
                .map(|candidate| {
                    format!(
                        "{}:{} <- {}",
                        candidate.module.display(),
                        candidate.name,
                        candidate.local_name.as_deref().unwrap_or(&candidate.name)
                    )
                })
                .collect(),
        ),
        Resolution::Unresolved { reason } => {
            unresolved(call, &format!("unresolved import: {reason:?}"), Vec::new())
        }
    }
}

fn export_id(index: &SymbolIndex, export: &crate::analysis::semantic::ExportSymbol) -> String {
    let ordinal = index
        .modules
        .get(&export.module)
        .into_iter()
        .flat_map(|surface| surface.exports.get(&export.name))
        .flatten()
        .filter(|candidate| candidate.namespace == export.namespace)
        .position(|candidate| candidate == export)
        .unwrap_or_default();
    export_identity(&export.module, &export.name, export.namespace, ordinal)
}

fn local_candidates(lookup: &CallLookup<'_>, resolution: &LocalResolution) -> Vec<String> {
    match resolution {
        LocalResolution::Ambiguous { candidates, .. } => candidates
            .iter()
            .filter_map(|id| {
                lookup.declaration(id).map(|declaration| {
                    format!(
                        "{}:{}@{}",
                        declaration.module.display(),
                        declaration.name,
                        declaration.line_start
                    )
                })
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn unresolved(call: &DirectCallSite, reason: &str, candidates: Vec<String>) -> CallTarget {
    CallTarget::Unresolved(SymbolResolutionIssue {
        path: call.module.to_string_lossy().into_owned(),
        line: call.line,
        callee: call.callee.clone(),
        reason: reason.to_string(),
        candidates,
        is_test: call.is_test_file,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::semantic::SourceModule;

    #[test]
    fn call_lookup_is_scoped_to_module_and_preserves_reference_order() {
        let root = tempfile::tempdir().unwrap();
        let paths = (0..128)
            .map(|i| std::path::PathBuf::from(format!("src/module_{i}.ts")))
            .collect::<Vec<_>>();
        let index = SymbolIndex::from_sources(
            root.path(),
            paths.iter().map(|path| SourceModule {
                path,
                content: "import { load as fetchData } from './api.ts'; fetchData();",
            }),
        )
        .unwrap();
        let lookup = CallLookup::new(&index);
        assert_eq!(index.references.len(), paths.len());
        for path in &paths {
            let expected = index
                .references
                .iter()
                .filter(|reference| {
                    reference.module == *path && reference.local_name == "fetchData"
                })
                .collect::<Vec<_>>();
            assert_eq!(expected.len(), 1);
            assert_eq!(lookup.references(path, "fetchData"), expected.as_slice());
            assert!(lookup.references(path, "missing").is_empty());
        }
        for declaration in &index.declarations {
            assert_eq!(lookup.declaration(&declaration.id), Some(declaration));
        }
    }
}
