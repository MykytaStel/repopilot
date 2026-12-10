use super::model::{SymbolDeclaration, SymbolKind};
use crate::scan::cache::stable_hash_hex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SymbolChangeKind {
    Added,
    Removed,
    Modified,
    Renamed,
    Ambiguous,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SymbolMatchReason {
    MultipleSameShapeCandidates,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SymbolDelta {
    pub kind: SymbolChangeKind,
    pub before: Option<SymbolDeclaration>,
    pub after: Option<SymbolDeclaration>,
    pub before_candidates: Vec<SymbolDeclaration>,
    pub after_candidates: Vec<SymbolDeclaration>,
    pub reason: Option<SymbolMatchReason>,
}

type ShapeKey = (PathBuf, String, SymbolKind, String);

pub fn compare_declarations(
    before: &[SymbolDeclaration],
    after: &[SymbolDeclaration],
) -> Vec<SymbolDelta> {
    let (matched_before, matched_after, mut changes) = exact_matches(before, after);
    let old_pending = unmatched(before, &matched_before);
    let new_pending = unmatched(after, &matched_after);
    let (consumed_old, consumed_new, shape_changes) =
        match_pending_shapes(&old_pending, &new_pending);
    changes.extend(shape_changes);
    changes.extend(unmatched_changes(
        &old_pending,
        &new_pending,
        &consumed_old,
        &consumed_new,
    ));
    changes.sort_by_key(delta_sort_key);
    changes
}

fn exact_matches(
    before: &[SymbolDeclaration],
    after: &[SymbolDeclaration],
) -> (BTreeSet<String>, BTreeSet<String>, Vec<SymbolDelta>) {
    let before_by_id = before
        .iter()
        .map(|symbol| (symbol.id.as_str(), symbol))
        .collect::<BTreeMap<_, _>>();
    let after_by_id = after
        .iter()
        .map(|symbol| (symbol.id.as_str(), symbol))
        .collect::<BTreeMap<_, _>>();
    let mut matched_before = BTreeSet::new();
    let mut matched_after = BTreeSet::new();
    let mut changes = Vec::new();

    for (id, old) in &before_by_id {
        let Some(new) = after_by_id.get(id) else {
            continue;
        };
        matched_before.insert((*id).to_string());
        matched_after.insert((*id).to_string());
        if old.content_hash != new.content_hash {
            changes.push(delta(SymbolChangeKind::Modified, Some(*old), Some(*new)));
        }
    }

    (matched_before, matched_after, changes)
}

fn unmatched<'a>(
    symbols: &'a [SymbolDeclaration],
    matched: &BTreeSet<String>,
) -> Vec<&'a SymbolDeclaration> {
    symbols
        .iter()
        .filter(|symbol| !matched.contains(&symbol.id))
        .collect()
}

fn match_pending_shapes(
    old_pending: &[&SymbolDeclaration],
    new_pending: &[&SymbolDeclaration],
) -> (BTreeSet<String>, BTreeSet<String>, Vec<SymbolDelta>) {
    let old_groups = group_by_shape(old_pending);
    let new_groups = group_by_shape(new_pending);
    let mut consumed_old = BTreeSet::new();
    let mut consumed_new = BTreeSet::new();
    let mut changes = Vec::new();

    for (key, old_group) in &old_groups {
        let Some(new_group) = new_groups.get(key) else {
            continue;
        };
        match (old_group.as_slice(), new_group.as_slice()) {
            ([old], [new]) => {
                let kind = if old.name == new.name {
                    SymbolChangeKind::Modified
                } else {
                    SymbolChangeKind::Renamed
                };
                changes.push(delta(kind, Some(*old), Some(*new)));
                consumed_old.insert(old.id.clone());
                consumed_new.insert(new.id.clone());
            }
            _ => {
                changes.push(SymbolDelta {
                    kind: SymbolChangeKind::Ambiguous,
                    before: None,
                    after: None,
                    before_candidates: old_group.iter().map(|item| (*item).clone()).collect(),
                    after_candidates: new_group.iter().map(|item| (*item).clone()).collect(),
                    reason: Some(SymbolMatchReason::MultipleSameShapeCandidates),
                });
                consumed_old.extend(old_group.iter().map(|symbol| symbol.id.clone()));
                consumed_new.extend(new_group.iter().map(|symbol| symbol.id.clone()));
            }
        }
    }

    (consumed_old, consumed_new, changes)
}

fn unmatched_changes(
    old_pending: &[&SymbolDeclaration],
    new_pending: &[&SymbolDeclaration],
    consumed_old: &BTreeSet<String>,
    consumed_new: &BTreeSet<String>,
) -> Vec<SymbolDelta> {
    let mut changes = Vec::new();
    for symbol in old_pending {
        if !consumed_old.contains(&symbol.id) {
            changes.push(delta(SymbolChangeKind::Removed, Some(symbol), None));
        }
    }
    for symbol in new_pending {
        if !consumed_new.contains(&symbol.id) {
            changes.push(delta(SymbolChangeKind::Added, None, Some(symbol)));
        }
    }
    changes
}

pub fn export_identity(
    path: &std::path::Path,
    name: &str,
    namespace: super::model::Namespace,
    ordinal: usize,
) -> String {
    let key = format!(
        "export\0{}\0{name}\0{namespace:?}\0{ordinal}",
        path.display()
    );
    stable_hash_hex(key.as_bytes())[..20].to_string()
}

fn group_by_shape<'a>(
    symbols: &[&'a SymbolDeclaration],
) -> BTreeMap<ShapeKey, Vec<&'a SymbolDeclaration>> {
    let mut groups = BTreeMap::new();
    for &symbol in symbols {
        groups
            .entry((
                symbol.module.clone(),
                symbol.scope_id.clone(),
                symbol.kind,
                symbol.shape.clone(),
            ))
            .or_insert_with(Vec::new)
            .push(symbol);
    }
    groups
}

fn delta(
    kind: SymbolChangeKind,
    before: Option<&SymbolDeclaration>,
    after: Option<&SymbolDeclaration>,
) -> SymbolDelta {
    SymbolDelta {
        kind,
        before: before.cloned(),
        after: after.cloned(),
        before_candidates: Vec::new(),
        after_candidates: Vec::new(),
        reason: None,
    }
}

fn delta_sort_key(delta: &SymbolDelta) -> (PathBuf, usize, String, SymbolChangeKind) {
    let symbol = delta.after.as_ref().or(delta.before.as_ref());
    (
        symbol.map_or_else(PathBuf::new, |symbol| symbol.module.clone()),
        symbol.map_or(0, |symbol| symbol.line_start),
        symbol.map_or_else(String::new, |symbol| symbol.name.clone()),
        delta.kind,
    )
}
