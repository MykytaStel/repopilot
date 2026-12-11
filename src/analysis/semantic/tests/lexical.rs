use super::super::*;
use std::path::Path;

fn build(sources: &[(&str, &str)]) -> SymbolIndex {
    let root = tempfile::tempdir().unwrap();
    SymbolIndex::from_sources(
        root.path(),
        sources.iter().map(|(path, content)| SourceModule {
            path: Path::new(path),
            content,
        }),
    )
    .unwrap()
}

#[test]
fn lexical_scope_shadowing_resolves_calls_to_the_nearest_binding() {
    let index = build(&[(
        "src/app.ts",
        "const run = () => {};\nfunction outer() {\n  const run = () => {};\n  run();\n}\nrun();\n",
    )]);
    let declarations = index
        .declarations
        .iter()
        .filter(|symbol| symbol.name == "run")
        .collect::<Vec<_>>();
    assert_eq!(declarations.len(), 2);
    assert_ne!(declarations[0].scope_id, declarations[1].scope_id);

    let calls = index
        .calls
        .iter()
        .filter(|call| call.callee == "run")
        .collect::<Vec<_>>();
    assert_eq!(calls.len(), 2);
    for call in calls {
        let LocalResolution::Unique { declaration_id } = &call.resolution else {
            panic!("expected lexical resolution: {call:?}");
        };
        let target = declarations
            .iter()
            .find(|symbol| symbol.id == *declaration_id)
            .expect("resolved declaration");
        assert_eq!(target.scope_id == "module", call.line == 6);
    }
}

#[test]
fn direct_imported_calls_keep_import_binding_and_test_location() {
    let index = build(&[
        ("src/api.ts", "export function load() {}"),
        (
            "src/api.test.ts",
            "import { load as fetchData } from './api.ts';\nfetchData();\n",
        ),
    ]);
    let call = index
        .calls
        .iter()
        .find(|call| call.callee == "fetchData")
        .expect("direct test call");
    assert!(call.is_test_file);
    assert!(matches!(call.resolution, LocalResolution::Unique { .. }));
    assert!(matches!(
        index
            .references
            .iter()
            .find(|reference| reference.local_name == "fetchData")
            .unwrap()
            .resolution,
        Resolution::UniqueObserved { .. }
    ));
}

#[test]
fn member_calls_report_unsupported_call_shape() {
    let index = build(&[("src/app.ts", "client.load();")]);
    assert_eq!(index.calls.len(), 1);
    assert_eq!(
        index.calls[0].resolution,
        LocalResolution::Unresolved {
            reason: LocalUnresolvedReason::UnsupportedCallShape,
        }
    );
}

#[test]
fn declaration_identity_survives_line_movement() {
    let before = build(&[("src/api.ts", "export function load() { return 1; }\n")]);
    let after = build(&[(
        "src/api.ts",
        "// inserted comment\n\nexport function load() { return 1; }\n",
    )]);
    assert!(compare_declarations(&before.declarations, &after.declarations).is_empty());
}

#[test]
fn declaration_matching_labels_unique_rename_and_ambiguous_shapes() {
    let before = build(&[("src/api.ts", "function load() { return 1; }\n")]);
    let after = build(&[("src/api.ts", "function fetch() { return 1; }\n")]);
    let changes = compare_declarations(&before.declarations, &after.declarations);
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].kind, SymbolChangeKind::Renamed);

    let before = build(&[("src/api.ts", "function load() {}\nfunction save() {}\n")]);
    let after = build(&[("src/api.ts", "function fetch() {}\nfunction send() {}\n")]);
    let changes = compare_declarations(&before.declarations, &after.declarations);
    assert!(
        changes
            .iter()
            .any(|change| change.kind == SymbolChangeKind::Ambiguous)
    );
}

#[test]
fn duplicate_bindings_in_one_scope_are_ambiguous() {
    let index = build(&[("src/app.ts", "function run() {}\nfunction run() {}\nrun();")]);
    let call = index
        .calls
        .iter()
        .find(|call| call.callee == "run")
        .unwrap();
    assert!(matches!(
        call.resolution,
        LocalResolution::Ambiguous {
            reason: LocalAmbiguityReason::DuplicateBindingsInScope,
            ..
        }
    ));
}

#[test]
fn class_methods_are_callers_but_not_lexical_bindings() {
    let index = build(&[(
        "src/app.ts",
        "export function load() {}\nexport class Worker { load() { load(); } }\n",
    )]);
    let method = index
        .declarations
        .iter()
        .find(|symbol| symbol.kind == SymbolKind::Method)
        .expect("method declaration");
    assert_eq!(method.name, "load");
    assert!(!method.exported);

    let function = index
        .declarations
        .iter()
        .find(|symbol| symbol.kind == SymbolKind::Function)
        .expect("module function");
    let call = index
        .calls
        .iter()
        .find(|call| call.callee == "load")
        .unwrap();
    assert_eq!(
        call.resolution,
        LocalResolution::Unique {
            declaration_id: function.id.clone()
        }
    );
    assert_eq!(call.caller_symbol.as_deref(), Some(method.id.as_str()));
}
