use super::ArchitectureClassifier;
use crate::analysis::FileRole;
use crate::scan::facts::FileFacts;
use std::collections::BTreeMap;
use std::path::PathBuf;

fn classify(path: &str) -> FileRole {
    let file = FileFacts {
        path: PathBuf::from(path),
        language: Some("Rust".to_string()),
        ..FileFacts::default()
    };
    ArchitectureClassifier::new(&BTreeMap::new())
        .classify(&file)
        .file_role
}

#[test]
fn production_modules_in_a_snapshot_named_rust_module_stay_production() {
    for path in [
        "src/commands/snapshot/session.rs",
        "src/commands/snapshot/baseline.rs",
    ] {
        assert_eq!(classify(path), FileRole::Production, "{path}");
    }
}

#[test]
fn conventional_snapshot_asset_directories_remain_fixtures() {
    for path in [
        "src/components/snapshots/Button.tsx",
        "src/components/__snapshots__/Button.test.tsx",
    ] {
        assert_eq!(classify(path), FileRole::Fixture, "{path}");
    }
}
