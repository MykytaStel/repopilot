use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn snapshot_module_false_positive_is_absent_and_snapshot_fixture_stays_visible() {
    let repo = tempdir().expect("repo");
    write(repo.path(), "src/main.rs", "mod commands;\n");
    write(repo.path(), "src/commands.rs", "pub mod snapshot;\n");
    write(
        repo.path(),
        "src/commands/snapshot.rs",
        "pub mod session;\n",
    );
    write(
        repo.path(),
        "src/commands/snapshot/session.rs",
        "pub struct Session { pub id: String }\n",
    );
    write(
        repo.path(),
        "src/app.ts",
        "import { helper } from './snapshots/helper';\nexport const value = helper;\n",
    );
    write(
        repo.path(),
        "src/snapshots/helper.ts",
        "export const helper = 1;\n",
    );

    for profile in ["default", "strict"] {
        let output = Command::new(env!("CARGO_BIN_EXE_repopilot"))
            .args([
                "scan",
                ".",
                "--rule",
                "architecture.test-leak",
                "--profile",
                profile,
                "--format",
                "json",
            ])
            .current_dir(repo.path())
            .output()
            .expect("scan runs");
        assert!(
            output.status.success(),
            "{profile}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let report: Value = serde_json::from_slice(&output.stdout).expect("JSON report");
        let findings = report["findings"].as_array().expect("findings");

        assert!(
            findings
                .iter()
                .all(|finding| { finding["evidence"][0]["path"] != "src/commands/snapshot.rs" }),
            "production snapshot module leaked as a fixture in {profile}: {findings:#?}"
        );
        assert!(
            findings.iter().any(|finding| {
                finding["evidence"][0]["path"] == "src/app.ts"
                    && finding["evidence"][0]["snippet"]
                        .as_str()
                        .is_some_and(|snippet| snippet.contains("src/snapshots/helper.ts"))
            }),
            "real snapshot fixture import disappeared in {profile}: {findings:#?}"
        );
    }
}

fn write(root: &Path, relative: &str, content: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("parent directory")).expect("create parent");
    fs::write(path, content).expect("write file");
}
