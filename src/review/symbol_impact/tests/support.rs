use crate::config::model::RepoPilotConfig;
use crate::review::diff::{ChangeStatus, ChangedFile, OwnedDiffTarget};
use crate::review::model::ReviewReport;
use crate::review::report::{ReviewInput, build_review_report_from_input};
use crate::scan::types::{CouplingGraph, ScanSummary};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(super) fn assert_call_path(sites: &[crate::review::symbol_impact::SymbolCallSite], path: &str) {
    assert!(sites.iter().any(|site| site.path == path), "{sites:?}");
}

pub(super) fn build_report(root: &Path, changed: &str, edges: &[(&str, &str)]) -> ReviewReport {
    build_report_for_files(root, &[changed], edges)
}

pub(super) fn build_report_for_files(
    root: &Path,
    changed: &[&str],
    edges: &[(&str, &str)],
) -> ReviewReport {
    let mut summary = ScanSummary::default();
    summary.metadata.root_path = root.to_path_buf();
    summary.artifacts.coupling_graph = Some(coupling_graph(edges));
    build_review_report_from_input(
        summary,
        ReviewInput {
            repo_root: root.to_path_buf(),
            target: OwnedDiffTarget::WorkingTree,
            changed_files: changed
                .iter()
                .map(|path| ChangedFile {
                    path: PathBuf::from(path),
                    status: ChangeStatus::Modified,
                    ranges: Vec::new(),
                    previous_path: None,
                    hunks: Vec::new(),
                })
                .collect(),
        },
        None,
        &RepoPilotConfig::default(),
    )
    .expect("review report")
}

fn coupling_graph(edges: &[(&str, &str)]) -> CouplingGraph {
    let mut edge_map: BTreeMap<PathBuf, BTreeSet<PathBuf>> = BTreeMap::new();
    let mut nodes: BTreeSet<PathBuf> = BTreeSet::new();
    for (source, target) in edges {
        let source = PathBuf::from(source);
        let target = PathBuf::from(target);
        nodes.insert(source.clone());
        nodes.insert(target.clone());
        edge_map.entry(source).or_default().insert(target);
    }
    CouplingGraph {
        deferred_edges: Default::default(),
        edges: edge_map,
        nodes,
    }
}

pub(super) fn init_repo(root: &Path) {
    git(root, &["init", "-q"]);
    git(root, &["config", "user.name", "RepoPilot test"]);
    git(root, &["config", "user.email", "test@example.invalid"]);
}

pub(super) fn write(root: &Path, relative: &str, content: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
    fs::write(path, content).expect("write source");
}

pub(super) fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
