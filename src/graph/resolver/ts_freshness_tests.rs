use super::*;
use std::fs;

fn config(root: &Path, name: &str, target: &str) {
    fs::write(
        root.join(name),
        format!(r#"{{"compilerOptions":{{"paths":{{"@api":["{target}"]}}}}}}"#),
    )
    .unwrap();
}

#[test]
fn effective_alias_inputs_are_fresh_in_one_process() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let files = [root.join("one.ts"), root.join("two.ts")]
        .into_iter()
        .collect();
    let resolve = || resolve_ts("@api", &root.join("consumer.ts"), root, &files);
    assert_eq!(resolve(), None);
    config(root, "jsconfig.json", "one");
    assert_eq!(resolve(), Some(root.join("one.ts")));
    config(root, "tsconfig.json", "two");
    assert_eq!(resolve(), Some(root.join("two.ts")));
    config(root, "jsconfig.json", "two");
    assert_eq!(resolve(), Some(root.join("two.ts")));
    config(root, "tsconfig.json", "one");
    assert_eq!(resolve(), Some(root.join("one.ts")));
    fs::remove_file(root.join("tsconfig.json")).unwrap();
    assert_eq!(resolve(), Some(root.join("two.ts")));
    fs::remove_file(root.join("jsconfig.json")).unwrap();
    assert_eq!(resolve(), None);
}

#[test]
fn alias_resolution_in_fresh_process() {
    let Ok(root) = std::env::var("REPOPILOT_ALIAS_TEST_ROOT") else {
        return;
    };
    let root = Path::new(&root);
    let files = [root.join("one.ts"), root.join("two.ts")]
        .into_iter()
        .collect();
    assert_eq!(
        resolve_ts("@api", &root.join("consumer.ts"), root, &files),
        Some(root.join("two.ts"))
    );
}

#[test]
fn unchanged_effective_input_matches_fresh_process() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    config(root, "tsconfig.json", "two");
    let first = tsconfig_paths(root);
    let second = tsconfig_paths(root);
    assert_eq!(first[0].roots, second[0].roots);
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "graph::resolver::ts::freshness_tests::alias_resolution_in_fresh_process",
        ])
        .env("REPOPILOT_ALIAS_TEST_ROOT", root)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn readable_invalid_tsconfig_still_wins_over_jsconfig() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    config(root, "jsconfig.json", "one");
    fs::write(root.join("tsconfig.json"), "invalid").unwrap();
    assert!(tsconfig_paths(root).is_empty());
    fs::remove_file(root.join("tsconfig.json")).unwrap();
    assert_eq!(tsconfig_paths(root)[0].roots, vec![root.join("one")]);
}

#[test]
fn base_url_resolves_bare_imports_when_no_paths_entry_matches() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::write(
        root.join("tsconfig.json"),
        r#"{"compilerOptions":{"baseUrl":".","paths":{"@/*":["src/*"]}}}"#,
    )
    .unwrap();
    let local = root.join("services/mail.ts");
    let files = [local.clone()].into_iter().collect();

    assert_eq!(
        resolve_ts("services/mail", &root.join("consumer.ts"), root, &files),
        Some(local)
    );
    assert!(!has_alias_candidates("services/mail", root));
    assert!(
        definitive_local_candidates("services/mail", &root.join("consumer.ts"), root).is_none(),
        "baseUrl-only matches are ambiguous with ordinary package imports"
    );
    assert!(has_alias_candidates("@/missing", root));
}

#[test]
fn matching_path_mapping_precedes_a_second_base_url_candidate() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::write(
        root.join("tsconfig.json"),
        r#"{"compilerOptions":{"baseUrl":".","paths":{"*":["src/*"]}}}"#,
    )
    .unwrap();
    let mapped = root.join("src/services/mail.ts");
    let base_url_candidate = root.join("services/mail.ts");
    let files = [mapped.clone(), base_url_candidate].into_iter().collect();

    assert_eq!(
        resolve_ts("services/mail", &root.join("consumer.ts"), root, &files),
        Some(mapped),
        "the explicit paths mapping wins when both local files exist"
    );
}

#[test]
fn catch_all_path_mapping_resolves_local_files_without_claiming_missing_packages() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::write(
        root.join("tsconfig.json"),
        r#"{"compilerOptions":{"baseUrl":".","paths":{"*":["src/*"]}}}"#,
    )
    .unwrap();
    let local = root.join("src/local-module.ts");
    let files = [local.clone()].into_iter().collect();

    assert_eq!(
        resolve_ts("local-module", &root.join("consumer.ts"), root, &files),
        Some(local)
    );
    assert!(!has_alias_candidates("react", root));
    assert!(
        definitive_local_candidates("react", &root.join("consumer.ts"), root).is_none(),
        "a catch-all mapping must not turn arbitrary package imports into missing local targets"
    );
}
