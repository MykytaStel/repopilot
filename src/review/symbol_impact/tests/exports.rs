use super::support::{
    assert_call_path, build_report, build_report_for_files, git, init_repo, write,
};

#[test]
fn ordinary_review_tracks_export_alias_changes_to_callers_and_tests() {
    let temp = tempfile::tempdir().expect("temp repo");
    let root = temp.path();
    init_repo(root);
    write(
        root,
        "src/api.ts",
        "export function localLoad() { return 1; }\nexport { localLoad as load };\n",
    );
    write(
        root,
        "src/caller.ts",
        "import { load as fetchData } from './api.ts';\nexport function caller() { return fetchData(); }\n",
    );
    write(
        root,
        "tests/api.test.ts",
        "import { load } from '../src/api.ts';\ntest('load', () => { expect(load()).toBe(1); });\n",
    );
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "base"]);
    write(
        root,
        "src/api.ts",
        "export function localLoad() { return 1; }\nexport { localLoad as fetch };\n",
    );
    write(
        root,
        "src/caller.ts",
        "import { fetch as fetchData } from './api.ts';\nexport function caller() { return fetchData(); }\n",
    );
    write(
        root,
        "tests/api.test.ts",
        "import { fetch } from '../src/api.ts';\ntest('fetch', () => { expect(fetch()).toBe(1); });\n",
    );

    let report = build_report_for_files(
        root,
        &["src/api.ts", "src/caller.ts", "tests/api.test.ts"],
        &[
            ("src/caller.ts", "src/api.ts"),
            ("tests/api.test.ts", "src/api.ts"),
        ],
    );
    let impacts = &report.symbol_impact.expect("symbol impact map").symbols;
    let removed = impacts
        .iter()
        .find(|symbol| {
            symbol.name == "load"
                && symbol.kind == crate::analysis::semantic::SymbolChangeKind::Removed
        })
        .expect("removed export alias");
    assert_eq!(removed.export_name_before.as_deref(), Some("load"));
    assert_eq!(removed.export_name_after, None);
    assert_call_path(&removed.callers_before, "src/caller.ts");
    assert_call_path(&removed.tests_before, "tests/api.test.ts");

    let added = impacts
        .iter()
        .find(|symbol| {
            symbol.name == "fetch"
                && symbol.kind == crate::analysis::semantic::SymbolChangeKind::Added
        })
        .expect("added export alias");
    assert_eq!(added.export_name_before, None);
    assert_eq!(added.export_name_after.as_deref(), Some("fetch"));
    assert_call_path(&added.callers_after, "src/caller.ts");
    assert_call_path(&added.tests_after, "tests/api.test.ts");
}

#[test]
fn ordinary_review_explains_ambiguous_export_calls_with_candidates() {
    let temp = tempfile::tempdir().expect("temp repo");
    let root = temp.path();
    init_repo(root);
    write(
        root,
        "src/api.ts",
        "function first() { return 1; }\nfunction second() { return 2; }\nexport { first as load, second as load };\n",
    );
    write(
        root,
        "tests/api.test.ts",
        "import { load as fetchData } from '../src/api.ts';\ntest('load', () => fetchData());\n",
    );
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "base"]);
    write(
        root,
        "src/api.ts",
        "function first() { return 3; }\nfunction second() { return 2; }\nexport { first as load, second as load };\n",
    );

    let report = build_report(root, "src/api.ts", &[("tests/api.test.ts", "src/api.ts")]);
    let markdown =
        crate::review::render::render(&report, crate::output::OutputFormat::Markdown, None, None)
            .expect("markdown review");
    let symbol = report
        .symbol_impact
        .expect("symbol impact map")
        .symbols
        .into_iter()
        .find(|symbol| symbol.name == "first")
        .expect("changed symbol");
    let issue = symbol
        .unresolved
        .iter()
        .find(|issue| issue.path == "tests/api.test.ts")
        .expect("ambiguous export call");
    assert!(
        issue.reason.contains("ambiguous export occurrences"),
        "{issue:?}"
    );
    assert_eq!(issue.candidates.len(), 2);
    assert!(
        issue
            .candidates
            .iter()
            .any(|candidate| candidate.ends_with("<- first"))
    );
    assert!(
        issue
            .candidates
            .iter()
            .any(|candidate| candidate.ends_with("<- second"))
    );
    assert!(markdown.contains("<- first"));
    assert!(markdown.contains("<- second"));
}
