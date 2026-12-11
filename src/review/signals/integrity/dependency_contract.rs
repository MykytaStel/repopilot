//! npm manifest and v2/v3 lockfile root-dependency consistency.

use super::{ChangedIntegritySource, IntegrityKind, IntegritySignal};
use crate::review::diff::DiffTarget;
use crate::review::signals::content::post_change_source_at_path;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const SECTIONS: &[&str] = &[
    "dependencies",
    "devDependencies",
    "optionalDependencies",
    "peerDependencies",
];

/// Reports a newly introduced mismatch between npm's direct dependency
/// declarations and the root metadata in a v2/v3 `package-lock.json`.
/// Unsupported, malformed, and already-inconsistent pairs are ignored.
pub(crate) fn detect_dependency_lock_mismatch(
    repo_root: &Path,
    target: DiffTarget<'_>,
    changed_sources: &[ChangedIntegritySource<'_>],
) -> Vec<IntegritySignal> {
    let directories = changed_sources
        .iter()
        .filter(|source| is_npm_contract_file(&source.file.path))
        .filter_map(|source| source.file.path.parent().map(Path::to_path_buf))
        .collect::<BTreeSet<_>>();
    directories
        .into_iter()
        .filter_map(|directory| {
            detect_directory_mismatch(repo_root, target, &directory, changed_sources)
        })
        .collect()
}

fn detect_directory_mismatch(
    repo_root: &Path,
    target: DiffTarget<'_>,
    directory: &Path,
    changed_sources: &[ChangedIntegritySource<'_>],
) -> Option<IntegritySignal> {
    let manifest = directory.join("package.json");
    let lockfile = directory.join("package-lock.json");
    let manifest_sides = file_sides(repo_root, target, &manifest, changed_sources)?;
    let lockfile_sides = file_sides(repo_root, target, &lockfile, changed_sources)?;
    let before = PairState::parse(&manifest_sides.0, &lockfile_sides.0)?;
    let after = PairState::parse(&manifest_sides.1, &lockfile_sides.1)?;
    if before.first_mismatched_section().is_some() {
        return None;
    }
    let section = after.first_mismatched_section()?;
    let changed = changed_sources
        .iter()
        .find(|source| source.file.path == manifest)
        .or_else(|| {
            changed_sources
                .iter()
                .find(|source| source.file.path == lockfile)
        })?;
    Some(IntegritySignal {
        kind: IntegrityKind::DependencyLockMismatch,
        path: changed.file.path.to_string_lossy().into_owned(),
        line: changed
            .file
            .ranges
            .first()
            .map_or(1, |range| range.start.max(1)),
        detail: format!(
            "direct dependency declarations in `package.json` and the root of `package-lock.json` differ in `{section}`; `npm ci` may reject this pair"
        ),
    })
}

fn is_npm_contract_file(path: &Path) -> bool {
    matches!(
        path.file_name().and_then(|name| name.to_str()),
        Some("package.json" | "package-lock.json")
    )
}

fn file_sides(
    repo_root: &Path,
    target: DiffTarget<'_>,
    path: &Path,
    changed_sources: &[ChangedIntegritySource<'_>],
) -> Option<(String, String)> {
    if let Some(source) = changed_sources
        .iter()
        .find(|source| source.file.path == path)
    {
        return Some((
            source.pre?.content().to_owned(),
            source.post?.content().to_owned(),
        ));
    }
    let content = post_change_source_at_path(repo_root, path, target)?
        .content()
        .to_owned();
    Some((content.clone(), content))
}

struct PairState {
    manifest: Value,
    lock_root: Value,
}

impl PairState {
    fn parse(manifest: &str, lockfile: &str) -> Option<Self> {
        let manifest: Value = serde_json::from_str(manifest).ok()?;
        let lockfile: Value = serde_json::from_str(lockfile).ok()?;
        if !matches!(
            lockfile.get("lockfileVersion").and_then(Value::as_u64),
            Some(2 | 3)
        ) {
            return None;
        }
        let lock_root = lockfile.get("packages")?.get("")?.clone();
        for section in SECTIONS {
            dependency_map(&manifest, section)?;
            dependency_map(&lock_root, section)?;
        }
        Some(Self {
            manifest,
            lock_root,
        })
    }

    fn first_mismatched_section(&self) -> Option<&'static str> {
        SECTIONS.iter().copied().find(|section| {
            dependency_map(&self.manifest, section) != dependency_map(&self.lock_root, section)
        })
    }
}

fn dependency_map(value: &Value, section: &str) -> Option<BTreeMap<String, String>> {
    let Some(entries) = value.get(section) else {
        return Some(BTreeMap::new());
    };
    entries
        .as_object()?
        .iter()
        .map(|(name, spec)| Some((name.clone(), spec.as_str()?.to_owned())))
        .collect()
}
