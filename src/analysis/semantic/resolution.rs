use super::model::{ModuleCoverage, ModuleSurface, Namespace, Resolution, UnresolvedReason};
use crate::analysis::symbols::ImportedSymbolFact;
use crate::graph::resolver::definitive_local_candidates;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(super) fn resolve_observed(
    root: &Path,
    modules: &BTreeMap<PathBuf, ModuleSurface>,
    importer: &Path,
    import: &ImportedSymbolFact,
) -> Resolution {
    let unresolved = |reason| Resolution::Unresolved { reason };
    if !(import.module_specifier.starts_with("./") || import.module_specifier.starts_with("../")) {
        return unresolved(UnresolvedReason::UnsupportedSpecifier);
    }
    let Some(candidates) =
        definitive_local_candidates(&import.module_specifier, &root.join(importer), root)
    else {
        return unresolved(UnresolvedReason::UnsupportedSpecifier);
    };
    let candidates = candidates
        .iter()
        .filter_map(|path| path.strip_prefix(root).ok())
        .filter(|path| modules.contains_key(*path))
        .map(Path::to_path_buf)
        .collect::<BTreeSet<_>>();
    let mut candidates = candidates.into_iter();
    let Some(target) = candidates.next() else {
        return unresolved(UnresolvedReason::ModuleNotObserved);
    };
    if candidates.len() > 0 {
        return Resolution::AmbiguousModules {
            candidates: std::iter::once(target).chain(candidates).collect(),
        };
    }
    resolve_surface(&modules[&target], import)
}

fn resolve_surface(surface: &ModuleSurface, import: &ImportedSymbolFact) -> Resolution {
    let unresolved = |reason| Resolution::Unresolved { reason };
    if surface.coverage != ModuleCoverage::IndexedSurface {
        return unresolved(UnresolvedReason::ModuleFactsUnavailable);
    }
    if surface.wildcard_forwarding || surface.forwarded_names.contains(&import.imported_name) {
        return unresolved(UnresolvedReason::ForwardedExport);
    }
    let Some(exports) = surface.exports.get(&import.imported_name) else {
        return unresolved(UnresolvedReason::ExportNotObserved);
    };
    if exports
        .iter()
        .any(|export| export.namespace != Namespace::from_kind(import.kind))
    {
        return unresolved(UnresolvedReason::NamespaceUncertain);
    }
    match exports.as_slice() {
        [export] => Resolution::UniqueObserved {
            export: export.clone(),
        },
        _ => Resolution::AmbiguousExports {
            candidates: exports.clone(),
        },
    }
}
