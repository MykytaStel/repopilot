use super::super::*;
use std::path::Path;

#[test]
fn modified_body_keeps_identity_and_reports_change() {
    let root = tempfile::tempdir().unwrap();
    let before = SymbolIndex::from_sources(
        root.path(),
        [SourceModule {
            path: Path::new("src/api.ts"),
            content: "function load() { return 1; }",
        }],
    )
    .unwrap();
    let after = SymbolIndex::from_sources(
        root.path(),
        [SourceModule {
            path: Path::new("src/api.ts"),
            content: "function load() { return 2; }",
        }],
    )
    .unwrap();

    let changes = compare_declarations(&before.declarations, &after.declarations);
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].kind, SymbolChangeKind::Modified);
    assert_eq!(
        changes[0].before.as_ref().unwrap().id,
        changes[0].after.as_ref().unwrap().id
    );
}
