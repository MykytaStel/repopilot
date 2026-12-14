use super::super::resolve::{self, CallTarget};
use super::super::types::*;
use super::related::call_may_target_names;
use crate::analysis::semantic::{SymbolChangeKind, SymbolIndex, export_identity};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn target_to_impact(
    index: &SymbolIndex,
    symbols: &[SymbolImpact],
    after: bool,
) -> BTreeMap<String, BTreeSet<usize>> {
    let mut targets: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for (impact_index, impact) in symbols.iter().enumerate() {
        for target in target_ids_for_impact(index, impact, after) {
            targets.entry(target).or_default().insert(impact_index);
        }
    }
    targets
}

fn target_ids_for_impact(index: &SymbolIndex, impact: &SymbolImpact, after: bool) -> Vec<String> {
    let declarations = if impact.kind == SymbolChangeKind::Ambiguous {
        if after {
            &impact.after_candidates
        } else {
            &impact.before_candidates
        }
    } else {
        match if after { &impact.after } else { &impact.before } {
            Some(declaration) => std::slice::from_ref(declaration),
            None => return Vec::new(),
        }
    };
    declarations
        .iter()
        .flat_map(|declaration| {
            let export_name = if after {
                impact.export_name_after.as_deref()
            } else {
                impact.export_name_before.as_deref()
            };
            target_ids(index, declaration, export_name)
        })
        .collect()
}

fn target_ids(
    index: &SymbolIndex,
    declaration: &crate::analysis::semantic::SymbolDeclaration,
    export_name: Option<&str>,
) -> Vec<String> {
    let mut targets = if export_name.is_none() {
        vec![declaration.id.clone()]
    } else {
        Vec::new()
    };
    if !declaration.exported {
        return targets;
    }
    let Some(surface) = index.modules.get(&declaration.module) else {
        return targets;
    };
    for export in surface
        .exports
        .iter()
        .filter(|(name, _)| export_name.is_none_or(|selected| *name == selected))
        .flat_map(|(_, exports)| exports)
        .filter(|export| {
            export.namespace == declaration.namespace
                && export.local_name.as_deref().unwrap_or(&export.name) == declaration.name
        })
    {
        let ordinal = surface
            .exports
            .get(&export.name)
            .into_iter()
            .flatten()
            .filter(|candidate| candidate.namespace == export.namespace)
            .position(|candidate| candidate == export)
            .unwrap_or_default();
        targets.push(export_identity(
            &export.module,
            &export.name,
            export.namespace,
            ordinal,
        ));
    }
    targets
}

pub(super) fn attach_call_sites(
    index: &SymbolIndex,
    targets: &BTreeMap<String, BTreeSet<usize>>,
    related_names: &[BTreeSet<String>],
    symbols: &mut [SymbolImpact],
    after: bool,
) {
    for call in &index.calls {
        match resolve::resolve_call(index, call) {
            CallTarget::Resolved(target) => {
                let Some(symbol_indices) = targets.get(&target) else {
                    continue;
                };
                let site = call_site(index, call);
                for &symbol_index in symbol_indices {
                    let impact = &mut symbols[symbol_index];
                    let sites = match (call.is_test_file, after) {
                        (true, true) => &mut impact.tests_after,
                        (true, false) => &mut impact.tests_before,
                        (false, true) => &mut impact.callers_after,
                        (false, false) => &mut impact.callers_before,
                    };
                    sites.push(site.clone());
                }
            }
            CallTarget::Unresolved(issue) => {
                for (symbol_index, names) in related_names.iter().enumerate() {
                    if call_may_target_names(index, call, names) {
                        symbols[symbol_index].unresolved.push(issue.clone());
                    }
                }
            }
        }
    }
}

fn call_site(
    index: &SymbolIndex,
    call: &crate::analysis::semantic::DirectCallSite,
) -> SymbolCallSite {
    SymbolCallSite {
        path: call.module.to_string_lossy().into_owned(),
        line: call.line,
        callee: call.callee.clone(),
        caller: call.caller_symbol.as_ref().and_then(|id| {
            index
                .declarations
                .iter()
                .find(|declaration| declaration.id == *id)
                .map(|declaration| declaration.name.clone())
        }),
    }
}
