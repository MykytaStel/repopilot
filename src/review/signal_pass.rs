//! The unified review pass: boundary, behavioral, algorithmic, and taint-lite
//! detection over one shared per-file read/parse instead of each delta type
//! re-reading and re-parsing a changed file's pre/post content independently.
//!
//! Each individual detector's matching logic is untouched — this module only
//! decides, once per changed file, whether the pre- and/or post-change
//! `ReviewSource` is needed at all, builds it at most once per side, and hands
//! the same instance to every detector that wants it. `ReviewSource::tree()`
//! then memoizes the actual tree-sitter parse, so a file inspected by all four
//! delta types is read at most twice (pre/post) and parsed at most twice,
//! instead of up to three reads and seven parses.

use super::content_signals::{ContentSignals, ContentToggles};
use crate::config::model::SecurityBoundarySection;
use crate::review::diff::{ChangedFile, DiffTarget};
use crate::review::signals::api_contract::{self, ChangedReviewSources};
use crate::review::signals::behavioral::{self, DependencyContext};
use crate::review::signals::{BoundarySignal, algorithmic, classify, integrity, taint};
use crate::scan::types::CouplingGraph;
use rayon::prelude::*;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;
mod source_loading;
use source_loading::{LoadedReviewSources, load_review_sources};

/// Runs the review detectors over `changed_files` in one pass, sharing each
/// file's pre/post `ReviewSource` (and its memoized parse) across boundary's
/// AST fallback and the three content-based detectors.
pub(super) fn detect_review_signals(
    repo_root: &Path,
    target: DiffTarget<'_>,
    changed_files: &[ChangedFile],
    boundary_config: &SecurityBoundarySection,
    toggles: ContentToggles,
    graph: Option<&CouplingGraph>,
) -> (Vec<BoundarySignal>, ContentSignals) {
    let boundary_enabled = boundary_config.enabled;
    let any_content = toggles.behavioral || toggles.algorithmic || toggles.taint;

    let mut boundary_signals: Vec<BoundarySignal> = Vec::new();
    let mut content_signals = ContentSignals::default();

    if !boundary_enabled && !any_content {
        return (boundary_signals, content_signals);
    }

    let custom = boundary_enabled
        .then(|| classify::build_custom_globset(&boundary_config.extra_patterns))
        .flatten();
    let dependencies = toggles
        .behavioral
        .then(|| DependencyContext::from_repo_root(repo_root));

    let loaded_sources = load_review_sources(
        repo_root,
        target,
        changed_files,
        boundary_enabled,
        any_content,
        custom.as_ref(),
        &toggles,
    );
    let moved_error_handlers = toggles.behavioral.then(|| {
        let changes = changed_files
            .iter()
            .zip(&loaded_sources)
            .map(|(file, sources)| behavioral::ChangedBehaviorSource {
                file,
                pre: sources.pre.as_ref(),
                post: sources.post.as_ref(),
            })
            .collect::<Vec<_>>();
        behavioral::moved_error_handler_counts(&changes)
    });
    for (file, sources) in changed_files.iter().zip(&loaded_sources) {
        let moved_handler_count = moved_error_handlers
            .as_ref()
            .and_then(|by_path| by_path.get(&file.path))
            .copied()
            .unwrap_or_default();
        detect_file_signals(
            file,
            sources,
            &toggles,
            dependencies.as_ref(),
            moved_handler_count,
            &mut boundary_signals,
            &mut content_signals,
        );
    }

    if toggles.behavioral {
        content_signals.api_contract =
            detect_api_contract(repo_root, target, changed_files, &loaded_sources, graph);
        let integrity_started = Instant::now();
        let (integrity_signals, moved) =
            detect_integrity(repo_root, target, changed_files, &loaded_sources);
        content_signals.integrity = integrity_signals;
        content_signals.behavioral.retain(|signal| {
            signal.kind != behavioral::BehavioralKind::TestDeletedOrEmptied
                || !moved.contains(&signal.path)
        });
        content_signals
            .integrity
            .extend(integrity::detect_review_suppressions(repo_root, target));
        content_signals.integrity_us =
            u64::try_from(integrity_started.elapsed().as_micros()).unwrap_or(u64::MAX);
    }

    boundary_signals.sort_by(|left, right| {
        left.category
            .cmp(&right.category)
            .then_with(|| left.path.cmp(&right.path))
    });

    (boundary_signals, content_signals)
}

#[allow(clippy::too_many_arguments)]
fn detect_file_signals(
    file: &ChangedFile,
    sources: &LoadedReviewSources,
    toggles: &ContentToggles,
    dependencies: Option<&DependencyContext>,
    moved_error_handlers: usize,
    boundary_signals: &mut Vec<BoundarySignal>,
    content_signals: &mut ContentSignals,
) {
    let mut boundary_category = sources.boundary_category;
    if sources.needs_ast_fallback
        && let Some(post) = &sources.post
    {
        boundary_category = classify::classify_boundary_ast_from_source(post);
    }
    if let Some(category) = boundary_category {
        boundary_signals.push(BoundarySignal {
            category,
            path: file.path_string(),
            status: file.status,
            blast_radius: 0,
        });
    }
    if toggles.behavioral {
        if let (Some(post), Some(deps)) = (&sources.post, dependencies) {
            content_signals
                .behavioral
                .extend(behavioral::detect_behavioral_added(file, post, deps));
        }
        content_signals.behavioral.extend(
            behavioral::detect_behavioral_removed_with_moved_handlers(
                file,
                sources.pre.as_ref(),
                sources.post.as_ref(),
                moved_error_handlers,
            ),
        );
    }
    if toggles.algorithmic {
        content_signals
            .algorithmic
            .extend(algorithmic::detect_algorithmic(
                file,
                sources.pre.as_ref(),
                sources.post.as_ref(),
            ));
    }
    if toggles.taint {
        content_signals.taint.extend(taint::detect_taint_delta(
            file,
            sources.pre.as_ref(),
            sources.post.as_ref(),
        ));
    }
}

/// Integrity evidence is compared across the whole change, so a test moved
/// from one changed file to another is not reported as skipped or removed.
/// Also returns the deleted or emptied test files whose tests all moved.
/// Files are scanned in parallel; the evidence keeps the changed-file order.
fn detect_integrity(
    repo_root: &Path,
    target: DiffTarget<'_>,
    changed_files: &[ChangedFile],
    loaded_sources: &[LoadedReviewSources],
) -> (Vec<integrity::IntegritySignal>, BTreeSet<String>) {
    let markers = changed_files
        .par_iter()
        .zip(loaded_sources.par_iter())
        .filter_map(|(file, sources)| {
            integrity::collect_file_evidence(file, sources.pre.as_ref(), sources.post.as_ref())
        })
        .collect::<Vec<_>>();
    let moved = integrity::moved_test_files(&markers);
    let mut signals = integrity::detect_integrity(&markers);
    let changed_sources = changed_files
        .iter()
        .zip(loaded_sources)
        .map(|(file, sources)| integrity::ChangedIntegritySource {
            file,
            pre: sources.pre.as_ref(),
            post: sources.post.as_ref(),
        })
        .collect::<Vec<_>>();
    signals.extend(integrity::detect_cross_file_helper_changes(
        repo_root,
        target,
        &changed_sources,
        &markers,
    ));
    for (file, sources) in changed_files.iter().zip(loaded_sources) {
        signals.extend(integrity::detect_gate_relaxation(
            file,
            sources.pre.as_ref(),
            sources.post.as_ref(),
        ));
    }
    signals.extend(integrity::detect_dependency_lock_mismatch(
        repo_root,
        target,
        &changed_sources,
    ));
    (signals, moved)
}

fn detect_api_contract(
    repo_root: &Path,
    target: DiffTarget<'_>,
    changed_files: &[ChangedFile],
    loaded_sources: &[LoadedReviewSources],
    graph: Option<&CouplingGraph>,
) -> Vec<api_contract::RemovedExportSignal> {
    let changed_sources = changed_files
        .iter()
        .zip(loaded_sources)
        .map(|(file, sources)| ChangedReviewSources {
            file,
            pre: sources.pre.as_ref(),
            post: sources.post.as_ref(),
        })
        .collect::<Vec<_>>();
    api_contract::detect_removed_export_imports(repo_root, target, &changed_sources, graph)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::model::SecurityBoundarySection;
    use crate::review::diff::{ChangeStatus, ChangedRange, DiffHunk, DiffTarget};
    use crate::scan::types::CouplingGraph;
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;
    use tempfile::TempDir;

    #[test]
    fn behavioral_toggle_controls_removed_export_detection() {
        // Catches API-contract detection bypassing the behavioral toggle or
        // being omitted from the shared source-loading pass.
        let temp = TempDir::new().expect("temp dir");
        let root = temp.path();
        git(root, &["init"]);
        git(root, &["config", "user.email", "repopilot@example.invalid"]);
        git(root, &["config", "user.name", "RepoPilot Test"]);
        write(root, "src/api.ts", "export function loadUser() {}\n");
        write(
            root,
            "src/caller.ts",
            "import { loadUser } from \"./api.ts\";\n",
        );
        git(root, &["add", "."]);
        git(root, &["commit", "-m", "before"]);
        write(root, "src/api.ts", "export function saveUser() {}\n");

        let changed_files = vec![ChangedFile {
            path: PathBuf::from("src/api.ts"),
            status: ChangeStatus::Modified,
            ranges: Vec::new(),
            previous_path: None,
            hunks: Vec::new(),
        }];
        let mut graph = CouplingGraph::default();
        graph.nodes.insert(PathBuf::from("src/api.ts"));
        graph.nodes.insert(PathBuf::from("src/caller.ts"));
        graph
            .edges
            .entry(PathBuf::from("src/caller.ts"))
            .or_default()
            .insert(PathBuf::from("src/api.ts"));

        let (_, enabled) = detect_review_signals(
            root,
            DiffTarget::WorkingTree,
            &changed_files,
            &SecurityBoundarySection {
                enabled: false,
                extra_patterns: Vec::new(),
            },
            ContentToggles {
                behavioral: true,
                algorithmic: false,
                taint: false,
            },
            Some(&graph),
        );
        assert_eq!(enabled.api_contract.len(), 1);
        assert_eq!(enabled.api_contract[0].exported_name, "loadUser");

        let (_, disabled) = detect_review_signals(
            root,
            DiffTarget::WorkingTree,
            &changed_files,
            &SecurityBoundarySection {
                enabled: false,
                extra_patterns: Vec::new(),
            },
            ContentToggles {
                behavioral: false,
                algorithmic: false,
                taint: false,
            },
            Some(&graph),
        );
        assert!(disabled.api_contract.is_empty());
    }

    #[test]
    fn integrity_tracks_matcher_changes_in_an_imported_helper_for_unchanged_tests() {
        let temp = TempDir::new().expect("temp dir");
        let root = temp.path();
        git(root, &["init"]);
        git(root, &["config", "user.email", "repopilot@example.invalid"]);
        git(root, &["config", "user.name", "RepoPilot Test"]);
        write(
            root,
            "src/test-helpers.ts",
            "export function expectInvoice(invoice: unknown) {\n  expect(invoice).toEqual({ id: 1, total: 20 });\n}\nexport function expectTax(tax: unknown) {\n  expect(tax).toEqual({ value: 2 });\n}\n",
        );
        write(
            root,
            "tests/cart.test.ts",
            "import { expectInvoice as checkInvoice, expectTax as checkTax } from \"../src/test-helpers\";\ndescribe(\"cart\", () => {\n  it(\"returns an invoice\", () => {\n    checkInvoice(invoice());\n    checkTax(tax());\n  });\n});\n",
        );
        write(
            root,
            "src/other-helpers.ts",
            "export function expectInvoice(invoice: unknown) {\n  expect(invoice).toEqual({ id: 1, total: 20 });\n}\n",
        );
        write(
            root,
            "tests/decoy.test.ts",
            "import { expectInvoice as checkInvoice } from \"../src/other-helpers\";\nit(\"returns another invoice\", () => {\n  checkInvoice(invoice());\n});\n",
        );
        write(
            root,
            "tests/unused.test.ts",
            "import { expectInvoice as checkInvoice } from \"../src/test-helpers\";\nit(\"does not call the imported helper\", () => {\n  expect(true).toBe(true);\n});\n",
        );
        write(
            root,
            "tests/fixtures/example.test.ts",
            "import { expectInvoice as checkInvoice } from \"../../src/test-helpers\";\nit(\"fixture example\", () => {\n  checkInvoice(invoice());\n});\n",
        );
        write(
            root,
            "src/cart-view.ts",
            "import { expectInvoice as checkInvoice } from \"./test-helpers\";\nexport function renderCart() { checkInvoice(invoice()); }\n",
        );
        git(root, &["add", "."]);
        git(root, &["commit", "-m", "before"]);
        write(
            root,
            "src/test-helpers.ts",
            "export function expectInvoice(invoice: unknown) {\n  expect(invoice).toMatchObject({ id: 1 });\n}\nexport function expectTax(tax: unknown) {\n  expect(tax).toMatchObject({ value: 2 });\n}\n",
        );

        let changed_files = vec![ChangedFile {
            path: PathBuf::from("src/test-helpers.ts"),
            status: ChangeStatus::Modified,
            ranges: vec![ChangedRange { start: 2, end: 2 }],
            previous_path: None,
            hunks: Vec::new(),
        }];
        let (_, signals) = detect_review_signals(
            root,
            DiffTarget::WorkingTree,
            &changed_files,
            &SecurityBoundarySection {
                enabled: false,
                extra_patterns: Vec::new(),
            },
            ContentToggles {
                behavioral: true,
                algorithmic: false,
                taint: false,
            },
            None,
        );

        assert_eq!(signals.integrity.len(), 1, "{:?}", signals.integrity);
        assert_eq!(
            signals.integrity[0].kind,
            integrity::IntegrityKind::AssertionsWeakened
        );
        assert_eq!(signals.integrity[0].path, "tests/cart.test.ts");
        assert!(signals.integrity[0].detail.contains("returns an invoice"));
        assert!(signals.integrity[0].detail.contains("expectInvoice"));
        assert!(signals.integrity[0].detail.contains("expectTax"));
    }

    #[test]
    fn moved_error_handler_between_changed_files_is_not_reported_as_removed() {
        let temp = TempDir::new().expect("temp dir");
        let root = temp.path();
        git(root, &["init"]);
        git(root, &["config", "user.email", "repopilot@example.invalid"]);
        git(root, &["config", "user.name", "RepoPilot Test"]);
        let before = "export async function publish() {\n  try {\n    await send();\n  } catch (error) {\n    return fallback(error);\n  }\n}\n\nexport function status() { return true; }\n";
        write(root, "src/mcp.ts", before);
        git(root, &["add", "."]);
        git(root, &["commit", "-m", "before"]);

        write(
            root,
            "src/mcp.ts",
            "export function status() { return true; }\n",
        );
        write(
            root,
            "src/transport/publish.ts",
            "export async function publish() {\n    try {\n        await send();\n    } catch (error) {\n        return fallback(error);\n    }\n}\n",
        );

        let changed_files = vec![
            ChangedFile {
                path: PathBuf::from("src/mcp.ts"),
                status: ChangeStatus::Modified,
                ranges: Vec::new(),
                previous_path: None,
                hunks: vec![DiffHunk {
                    header: None,
                    new_range: None,
                    old_range: Some(ChangedRange { start: 1, end: 7 }),
                    added_lines: Vec::new(),
                    removed_lines: before.lines().take(7).map(str::to_string).collect(),
                }],
            },
            ChangedFile {
                path: PathBuf::from("src/transport/publish.ts"),
                status: ChangeStatus::Added,
                ranges: vec![ChangedRange { start: 1, end: 7 }],
                previous_path: None,
                hunks: vec![DiffHunk {
                    header: None,
                    new_range: Some(ChangedRange { start: 1, end: 7 }),
                    old_range: None,
                    added_lines: Vec::new(),
                    removed_lines: Vec::new(),
                }],
            },
        ];

        let (_, signals) = detect_review_signals(
            root,
            DiffTarget::WorkingTree,
            &changed_files,
            &SecurityBoundarySection {
                enabled: false,
                extra_patterns: Vec::new(),
            },
            ContentToggles {
                behavioral: true,
                algorithmic: false,
                taint: false,
            },
            None,
        );

        assert!(
            signals
                .behavioral
                .iter()
                .all(|signal| signal.kind != behavioral::BehavioralKind::ErrorHandlingRemoved),
            "a relocated handler should not be reported as removed: {:?}",
            signals.behavioral
        );
    }

    fn write(root: &Path, relative: &str, content: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent directory")).expect("create parent");
        fs::write(path, content).expect("write source");
    }

    fn git(root: &Path, args: &[&str]) {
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
}
