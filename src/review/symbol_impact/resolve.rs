use super::types::SymbolResolutionIssue;
use crate::analysis::semantic::{
    DirectCallSite, ImportBinding, ImportReference, LocalResolution, Resolution, SymbolIndex,
    export_identity,
};

pub(super) enum CallTarget {
    Resolved(String),
    Unresolved(SymbolResolutionIssue),
}

pub(super) fn resolve_call(index: &SymbolIndex, call: &DirectCallSite) -> CallTarget {
    let LocalResolution::Unique { declaration_id } = &call.resolution else {
        return CallTarget::Unresolved(SymbolResolutionIssue {
            path: call.module.to_string_lossy().into_owned(),
            line: call.line,
            callee: call.callee.clone(),
            reason: format!("{:?}", call.resolution),
            candidates: local_candidates(index, &call.resolution),
            is_test: call.is_test_file,
        });
    };
    let Some(declaration) = index
        .declarations
        .iter()
        .find(|declaration| declaration.id == *declaration_id)
    else {
        return unresolved(call, "declaration facts are unavailable", Vec::new());
    };
    let Some(binding) = &declaration.import else {
        return CallTarget::Resolved(declaration.id.clone());
    };
    resolve_import(
        index,
        call,
        declaration.module.as_path(),
        &declaration.name,
        binding,
    )
}

fn resolve_import(
    index: &SymbolIndex,
    call: &DirectCallSite,
    module: &std::path::Path,
    local_name: &str,
    binding: &ImportBinding,
) -> CallTarget {
    let references = matching_import_references(index, module, local_name, binding);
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
    index: &'a SymbolIndex,
    module: &std::path::Path,
    local_name: &str,
    binding: &ImportBinding,
) -> Vec<&'a ImportReference> {
    index
        .references
        .iter()
        .filter(|reference| {
            reference.module == module
                && reference.local_name == local_name
                && reference.module_specifier == binding.module_specifier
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

fn local_candidates(index: &SymbolIndex, resolution: &LocalResolution) -> Vec<String> {
    match resolution {
        LocalResolution::Ambiguous { candidates, .. } => candidates
            .iter()
            .filter_map(|id| {
                index
                    .declarations
                    .iter()
                    .find(|declaration| declaration.id == *id)
                    .map(|declaration| {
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
