use super::source;
use super::types::*;
use crate::analysis::semantic::{
    Namespace, ScopeKind, SymbolChangeKind, SymbolDeclaration, SymbolDelta, SymbolIndex,
    compare_declarations,
};
use crate::review::diff::{ChangedFile, DiffTarget};
use crate::scan::types::CouplingGraph;
use std::collections::{BTreeMap, BTreeSet};

mod calls;
mod coverage;
mod related;
use std::path::{Path, PathBuf};

pub(crate) fn build_symbol_impact(
    root: &Path,
    target: DiffTarget<'_>,
    changed_files: &[ChangedFile],
    graph: Option<&CouplingGraph>,
) -> Option<SymbolImpactMap> {
    let sources = source::load_symbol_sources(root, target, changed_files, graph)?;
    let before_index = build_index(root, &sources.before)?;
    let after_index = build_index(root, &sources.after)?;
    let symbols = changed_symbol_impacts(root, changed_files, &before_index, &after_index);
    let coverage = build_coverage(sources, &before_index, &after_index);
    Some(SymbolImpactMap {
        schema_version: 1,
        coverage,
        symbols,
    })
}

fn changed_symbol_impacts(
    root: &Path,
    changed_files: &[ChangedFile],
    before_index: &SymbolIndex,
    after_index: &SymbolIndex,
) -> Vec<SymbolImpact> {
    let changed_paths = changed_module_paths(changed_files, root);
    let deltas = compare_changed_declarations(before_index, after_index, &changed_paths);
    let mut symbols = deltas.into_iter().map(to_impact).collect::<Vec<_>>();
    symbols.extend(compare_changed_exports(
        before_index,
        after_index,
        &changed_paths,
    ));
    let before_targets = calls::target_to_impact(before_index, &symbols, false);
    let after_targets = calls::target_to_impact(after_index, &symbols, true);
    let related_names = symbols
        .iter()
        .map(|symbol| related::related_names(symbol, [before_index, after_index]))
        .collect::<Vec<_>>();
    calls::attach_call_sites(
        before_index,
        &before_targets,
        &related_names,
        &mut symbols,
        false,
    );
    calls::attach_call_sites(
        after_index,
        &after_targets,
        &related_names,
        &mut symbols,
        true,
    );
    coverage::normalize_symbols(&mut symbols);
    symbols
}

type ExportKey = (PathBuf, String, Namespace);

fn compare_changed_exports(
    before: &SymbolIndex,
    after: &SymbolIndex,
    changed_paths: &BTreeSet<PathBuf>,
) -> Vec<SymbolImpact> {
    let old = export_owners(before, changed_paths);
    let new = export_owners(after, changed_paths);
    let mut changes = Vec::new();
    for (key, owner) in &old {
        match new.get(key) {
            None => changes.push(export_impact(
                SymbolChangeKind::Removed,
                &key.1,
                Some(owner.clone()),
                None,
            )),
            Some(new_owner) if owner.id != new_owner.id => changes.push(export_impact(
                SymbolChangeKind::Modified,
                &key.1,
                Some(owner.clone()),
                Some(new_owner.clone()),
            )),
            Some(_) => {}
        }
    }
    for (key, owner) in &new {
        if !old.contains_key(key) {
            changes.push(export_impact(
                SymbolChangeKind::Added,
                &key.1,
                None,
                Some(owner.clone()),
            ));
        }
    }
    changes
}

fn export_owners(
    index: &SymbolIndex,
    changed_paths: &BTreeSet<PathBuf>,
) -> BTreeMap<ExportKey, SymbolDeclaration> {
    let mut local_owners: BTreeMap<ExportKey, Option<SymbolDeclaration>> = BTreeMap::new();
    for declaration in index.declarations.iter().filter(|declaration| {
        changed_paths.contains(&declaration.module) && declaration.scope_kind == ScopeKind::Module
    }) {
        let key = (
            declaration.module.clone(),
            declaration.name.clone(),
            declaration.namespace,
        );
        let owner = local_owners
            .entry(key)
            .or_insert_with(|| Some(declaration.clone()));
        if owner
            .as_ref()
            .is_some_and(|existing| existing.id != declaration.id)
        {
            *owner = None;
        }
    }
    let mut owners = BTreeMap::new();
    for (module, surface) in &index.modules {
        if !changed_paths.contains(module) {
            continue;
        }
        for (name, exports) in &surface.exports {
            let [export] = exports.as_slice() else {
                continue;
            };
            let Some(local_name) = &export.local_name else {
                continue;
            };
            let local_key = (module.clone(), local_name.clone(), export.namespace);
            if let Some(Some(owner)) = local_owners.get(&local_key) {
                owners.insert(
                    (module.clone(), name.clone(), export.namespace),
                    owner.clone(),
                );
            }
        }
    }
    owners
}

fn export_impact(
    kind: SymbolChangeKind,
    name: &str,
    before: Option<SymbolDeclaration>,
    after: Option<SymbolDeclaration>,
) -> SymbolImpact {
    SymbolImpact {
        kind,
        name: name.to_string(),
        export_name_before: before.as_ref().map(|_| name.to_string()),
        export_name_after: after.as_ref().map(|_| name.to_string()),
        before,
        after,
        before_candidates: Vec::new(),
        after_candidates: Vec::new(),
        callers_before: Vec::new(),
        callers_after: Vec::new(),
        tests_before: Vec::new(),
        tests_after: Vec::new(),
        unresolved: Vec::new(),
    }
}

fn build_coverage(
    sources: source::LoadedSymbolSources,
    before_index: &SymbolIndex,
    after_index: &SymbolIndex,
) -> SymbolImpactCoverage {
    let mut limits = sources.limits;
    limits.extend(coverage::index_limits(before_index));
    limits.extend(coverage::index_limits(after_index));
    limits.sort_by(|left, right| {
        left.path
            .cmp(&right.path)
            .then(left.reason.cmp(&right.reason))
    });
    limits.dedup();
    let modules_indexed = coverage::indexed_module_paths(before_index, after_index).len();
    SymbolImpactCoverage {
        status: if limits.is_empty() {
            SymbolImpactStatus::CompleteForObservedInventory
        } else {
            SymbolImpactStatus::Partial
        },
        modules_considered: sources.considered,
        modules_indexed,
        omitted_modules: sources.omitted,
        source_bytes_indexed: sources.bytes,
        limits,
    }
}

fn build_index(root: &Path, sources: &[(PathBuf, String)]) -> Option<SymbolIndex> {
    SymbolIndex::from_sources(
        root,
        sources
            .iter()
            .map(|(path, content)| crate::analysis::semantic::SourceModule { path, content }),
    )
    .ok()
}

fn compare_changed_declarations(
    before: &SymbolIndex,
    after: &SymbolIndex,
    changed_paths: &BTreeSet<PathBuf>,
) -> Vec<SymbolDelta> {
    let old = before
        .declarations
        .iter()
        .filter(|symbol| symbol.kind != crate::analysis::semantic::SymbolKind::Import)
        .cloned()
        .collect::<Vec<_>>();
    let new = after
        .declarations
        .iter()
        .filter(|symbol| symbol.kind != crate::analysis::semantic::SymbolKind::Import)
        .cloned()
        .collect::<Vec<_>>();
    compare_declarations(&old, &new)
        .into_iter()
        .filter(|delta| delta_path_is_changed(delta, changed_paths))
        .collect()
}

fn delta_path_is_changed(delta: &SymbolDelta, changed: &BTreeSet<PathBuf>) -> bool {
    delta
        .before
        .iter()
        .chain(delta.after.iter())
        .chain(delta.before_candidates.iter())
        .chain(delta.after_candidates.iter())
        .any(|symbol| changed.contains(&symbol.module))
}

fn changed_module_paths(files: &[ChangedFile], root: &Path) -> BTreeSet<PathBuf> {
    files
        .iter()
        .flat_map(|file| {
            [
                Some(crate::review::paths::normalized_review_path(
                    &file.path, root,
                )),
                file.previous_path
                    .as_deref()
                    .map(|path| crate::review::paths::normalized_review_path(path, root)),
            ]
        })
        .flatten()
        .collect()
}

fn to_impact(delta: SymbolDelta) -> SymbolImpact {
    let name = delta
        .after
        .as_ref()
        .or(delta.before.as_ref())
        .map(|symbol| symbol.name.clone())
        .or_else(|| {
            delta
                .after_candidates
                .first()
                .or(delta.before_candidates.first())
                .map(|symbol| symbol.name.clone())
        })
        .unwrap_or_else(|| "<unidentified>".to_string());
    SymbolImpact {
        kind: delta.kind,
        name,
        export_name_before: None,
        export_name_after: None,
        before: delta.before,
        after: delta.after,
        before_candidates: delta.before_candidates,
        after_candidates: delta.after_candidates,
        callers_before: Vec::new(),
        callers_after: Vec::new(),
        tests_before: Vec::new(),
        tests_after: Vec::new(),
        unresolved: Vec::new(),
    }
}
