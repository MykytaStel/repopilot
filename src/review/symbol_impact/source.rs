use super::types::{CoverageLimitEntry, SymbolCoverageLimit};
use crate::analysis::semantic::MAX_MODULE_BYTES;
use crate::review::diff::{ChangeStatus, ChangedFile, DiffTarget};
use crate::review::paths::normalized_review_path;
use crate::review::signals::{composites, content};
use crate::scan::types::CouplingGraph;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(super) const MAX_REVIEW_SYMBOL_MODULES: usize = 64;
pub(super) const MAX_REVIEW_SYMBOL_BYTES: usize = 8 * 1024 * 1024;

pub(super) struct LoadedSymbolSources {
    pub before: Vec<(PathBuf, String)>,
    pub after: Vec<(PathBuf, String)>,
    pub considered: usize,
    pub bytes: usize,
    pub omitted: usize,
    pub limits: Vec<CoverageLimitEntry>,
}

struct ReviewPathPlan {
    before: BTreeSet<PathBuf>,
    after: BTreeSet<PathBuf>,
    priorities: BTreeMap<PathBuf, usize>,
    considered: usize,
    omitted: usize,
    limits: Vec<CoverageLimitEntry>,
}

struct LoadedSourceSides {
    before: Vec<(PathBuf, String)>,
    after: Vec<(PathBuf, String)>,
    bytes: usize,
    limits: Vec<CoverageLimitEntry>,
}

pub(super) fn load_symbol_sources(
    root: &Path,
    target: DiffTarget<'_>,
    changed_files: &[ChangedFile],
    graph: Option<&CouplingGraph>,
) -> Option<LoadedSymbolSources> {
    if changed_js_paths(changed_files, root).is_empty() {
        return None;
    }
    let importers = graph.map(|graph| composites::build_importers_by_target(graph, root));
    let mut plan = collect_review_paths(root, changed_files, importers.as_ref());
    if graph.is_none() {
        plan.limits
            .push(limit(None, SymbolCoverageLimit::CouplingGraphUnavailable));
    }
    select_review_paths(&mut plan);
    let mut loaded = load_selected_sources(root, target, changed_files, &plan);
    plan.limits.append(&mut loaded.limits);
    normalize_limits(&mut plan.limits);
    Some(LoadedSymbolSources {
        before: loaded.before,
        after: loaded.after,
        considered: plan.considered,
        bytes: loaded.bytes,
        omitted: plan.omitted,
        limits: plan.limits,
    })
}

fn collect_review_paths(
    root: &Path,
    changed_files: &[ChangedFile],
    importers: Option<&BTreeMap<PathBuf, BTreeSet<PathBuf>>>,
) -> ReviewPathPlan {
    let mut plan = ReviewPathPlan {
        before: BTreeSet::new(),
        after: BTreeSet::new(),
        priorities: BTreeMap::new(),
        considered: 0,
        omitted: 0,
        limits: Vec::new(),
    };
    for file in changed_files {
        add_changed_file_paths(root, file, importers, &mut plan);
    }
    plan
}

fn add_changed_file_paths(
    root: &Path,
    file: &ChangedFile,
    importers: Option<&BTreeMap<PathBuf, BTreeSet<PathBuf>>>,
    plan: &mut ReviewPathPlan,
) {
    let current = normalized_review_path(&file.path, root);
    let previous = file
        .previous_path
        .as_deref()
        .map(|path| normalized_review_path(path, root))
        .unwrap_or_else(|| current.clone());
    if !is_js_ts_path(&current) && !is_js_ts_path(&previous) {
        return;
    }
    if !matches!(file.status, ChangeStatus::Added | ChangeStatus::Untracked)
        && is_js_ts_path(&previous)
    {
        plan.before.insert(previous.clone());
        plan.priorities.insert(previous.clone(), 0);
    }
    if file.status != ChangeStatus::Deleted && is_js_ts_path(&current) {
        plan.after.insert(current.clone());
        plan.priorities.insert(current.clone(), 0);
    }
    if let Some(importers) = importers {
        add_importer_paths(&previous, importers, plan);
        add_importer_paths(&current, importers, plan);
    }
}

fn add_importer_paths(
    changed_path: &Path,
    importers: &BTreeMap<PathBuf, BTreeSet<PathBuf>>,
    plan: &mut ReviewPathPlan,
) {
    let Some(paths) = importers.get(changed_path) else {
        return;
    };
    for path in paths.iter().filter(|path| is_js_ts_path(path)) {
        plan.before.insert(path.clone());
        plan.after.insert(path.clone());
        plan.priorities.insert(
            path.clone(),
            if crate::audits::context::classify::helpers::is_test_file(path) {
                1
            } else {
                2
            },
        );
    }
}

fn select_review_paths(plan: &mut ReviewPathPlan) {
    let candidates = plan
        .before
        .union(&plan.after)
        .cloned()
        .collect::<BTreeSet<_>>();
    let mut ordered = candidates.into_iter().collect::<Vec<_>>();
    ordered.sort_by(|left, right| {
        plan.priorities
            .get(left)
            .copied()
            .unwrap_or(2)
            .cmp(&plan.priorities.get(right).copied().unwrap_or(2))
            .then(left.cmp(right))
    });
    plan.considered = ordered.len();
    plan.omitted = plan.considered.saturating_sub(MAX_REVIEW_SYMBOL_MODULES);
    if plan.omitted > 0 {
        plan.limits
            .push(limit(None, SymbolCoverageLimit::ModuleBudgetReached));
        ordered.truncate(MAX_REVIEW_SYMBOL_MODULES);
    }
    let selected = ordered.into_iter().collect::<BTreeSet<_>>();
    plan.before.retain(|path| selected.contains(path));
    plan.after.retain(|path| selected.contains(path));
}

fn load_selected_sources(
    root: &Path,
    target: DiffTarget<'_>,
    changed_files: &[ChangedFile],
    plan: &ReviewPathPlan,
) -> LoadedSourceSides {
    let mut before = Vec::new();
    let mut after = Vec::new();
    let mut bytes = 0usize;
    let mut limits = Vec::new();
    for path in plan.before.union(&plan.after) {
        let before_source = plan
            .before
            .contains(path)
            .then(|| content::pre_change_source_at_path(root, path, target))
            .flatten();
        let after_source = plan
            .after
            .contains(path)
            .then(|| content::post_change_source_at_path(root, path, target))
            .flatten();
        add_missing_source_limit(
            root,
            path,
            changed_files,
            plan,
            before_source.is_some(),
            after_source.is_some(),
            &mut limits,
        );
        append_source(path, before_source, &mut before, &mut bytes, &mut limits);
        append_source(path, after_source, &mut after, &mut bytes, &mut limits);
    }
    LoadedSourceSides {
        before,
        after,
        bytes,
        limits,
    }
}

fn add_missing_source_limit(
    root: &Path,
    path: &Path,
    changed_files: &[ChangedFile],
    plan: &ReviewPathPlan,
    has_before: bool,
    has_after: bool,
    limits: &mut Vec<CoverageLimitEntry>,
) {
    let expected = changed_files.iter().any(|file| {
        let current = normalized_review_path(&file.path, root);
        let previous = file
            .previous_path
            .as_deref()
            .map(|old| normalized_review_path(old, root));
        (file.status == ChangeStatus::Deleted && current.as_path() == path)
            || (matches!(file.status, ChangeStatus::Added | ChangeStatus::Untracked)
                && previous.as_deref() == Some(path))
    });
    let missing_before = plan.before.contains(path) && !has_before;
    let missing_after = plan.after.contains(path) && !has_after;
    if (missing_before || missing_after) && !expected {
        limits.push(limit(
            Some(path.to_string_lossy().into_owned()),
            SymbolCoverageLimit::SourceUnavailable,
        ));
    }
}

fn append_source(
    path: &Path,
    source: Option<content::ReviewSource>,
    output: &mut Vec<(PathBuf, String)>,
    bytes: &mut usize,
    limits: &mut Vec<CoverageLimitEntry>,
) {
    let Some(source) = source else { return };
    let size = source.content().len();
    if size > MAX_MODULE_BYTES {
        limits.push(limit(
            Some(path.to_string_lossy().into_owned()),
            SymbolCoverageLimit::ModuleParseUnavailable,
        ));
        return;
    }
    if bytes.saturating_add(size) > MAX_REVIEW_SYMBOL_BYTES {
        limits.push(limit(None, SymbolCoverageLimit::ByteBudgetReached));
        return;
    }
    *bytes += size;
    output.push((path.to_path_buf(), source.content().to_string()));
}

fn normalize_limits(limits: &mut Vec<CoverageLimitEntry>) {
    limits.sort_by(|left, right| {
        left.path
            .cmp(&right.path)
            .then(left.reason.cmp(&right.reason))
    });
    limits.dedup();
}

fn changed_js_paths(files: &[ChangedFile], root: &Path) -> BTreeSet<PathBuf> {
    files
        .iter()
        .flat_map(|file| {
            [
                Some(normalized_review_path(&file.path, root)),
                file.previous_path
                    .as_deref()
                    .map(|path| normalized_review_path(path, root)),
            ]
        })
        .flatten()
        .filter(|path| is_js_ts_path(path))
        .collect()
}

fn is_js_ts_path(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some("js" | "jsx" | "mjs" | "ts" | "tsx")
    )
}

fn limit(path: Option<String>, reason: SymbolCoverageLimit) -> CoverageLimitEntry {
    CoverageLimitEntry { path, reason }
}
