use super::support::{assert_call_path, build_report, git, init_repo, write};

#[test]
fn ordinary_review_maps_changed_symbol_to_direct_callers_and_test_calls() {
    let temp = tempfile::tempdir().expect("temp repo");
    let root = temp.path();
    init_repo(root);
    write(
        root,
        "src/api.ts",
        "export function localLoad() { return 1; }\nexport { localLoad as load };\nexport default localLoad;\n",
    );
    write(
        root,
        "src/caller.ts",
        "import { load as fetchData } from './api.ts';\nimport defaultLoad from './api.ts';\nexport function caller() { return fetchData() + defaultLoad(); }\n",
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
        "export function localLoad() { return 2; }\nexport { localLoad as load };\nexport default localLoad;\n",
    );

    let report = build_report(
        root,
        "src/api.ts",
        &[
            ("src/caller.ts", "src/api.ts"),
            ("tests/api.test.ts", "src/api.ts"),
        ],
    );

    let impact = report
        .symbol_impact
        .as_ref()
        .expect("symbol impact map")
        .symbols
        .iter()
        .find(|symbol| symbol.name == "localLoad")
        .expect("changed local export owner");
    assert_call_path(&impact.callers_before, "src/caller.ts");
    assert_call_path(&impact.callers_after, "src/caller.ts");
    assert_call_path(&impact.tests_before, "tests/api.test.ts");
    assert_call_path(&impact.tests_after, "tests/api.test.ts");
    assert!(
        impact
            .callers_before
            .iter()
            .any(|site| site.callee == "fetchData")
    );
    assert!(
        impact
            .callers_before
            .iter()
            .any(|site| site.callee == "defaultLoad")
    );
    assert!(
        report
            .symbol_impact
            .as_ref()
            .unwrap()
            .coverage
            .limits
            .iter()
            .any(|limit| limit.reason
                == crate::review::symbol_impact::SymbolCoverageLimit::UnsupportedCallShape)
    );
    let markdown =
        crate::review::render::render(&report, crate::output::OutputFormat::Markdown, None, None)
            .expect("markdown review");
    assert!(markdown.contains("Symbol Impact"));
    assert!(markdown.contains("tests/api.test.ts"));
    let json =
        crate::review::render::render(&report, crate::output::OutputFormat::Json, None, None)
            .expect("JSON review");
    assert!(json.contains("\"symbol_impact\""));
}

#[test]
fn ordinary_review_keeps_reason_for_unresolved_imported_alias_calls() {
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
        "tests/api.unresolved.test.ts",
        "import { load as fetchData } from '../src/api';\ntest('load', () => fetchData());\n",
    );
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "base"]);
    write(
        root,
        "src/api.ts",
        "export function localLoad() { return 2; }\nexport { localLoad as load };\n",
    );

    let report = build_report(
        root,
        "src/api.ts",
        &[("tests/api.unresolved.test.ts", "src/api.ts")],
    );
    let symbol = report
        .symbol_impact
        .expect("symbol impact map")
        .symbols
        .into_iter()
        .find(|symbol| symbol.name == "localLoad")
        .expect("changed symbol");
    let issue = symbol
        .unresolved
        .iter()
        .find(|issue| issue.path == "tests/api.unresolved.test.ts")
        .expect("unresolved alias call");
    assert!(issue.is_test);
    assert!(issue.reason.contains("UnsupportedSpecifier"), "{issue:?}");
}
