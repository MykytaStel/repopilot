use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn repopilot_bin() -> &'static str {
    env!("CARGO_BIN_EXE_repopilot")
}

fn run(args: &[&str], cwd: &Path) -> Output {
    Command::new(repopilot_bin())
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("failed to run repopilot")
}

fn run_ok(args: &[&str], cwd: &Path) -> Output {
    let output = run(args, cwd);
    assert!(
        output.status.success(),
        "command failed\nargs: {:?}\nstatus: {:?}\nstdout:\n{}\nstderr:\n{}",
        args,
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn create_project() -> tempfile::TempDir {
    let temp = tempfile::tempdir().expect("temp dir");
    fs::create_dir_all(temp.path().join("src")).expect("src dir");
    fs::create_dir_all(temp.path().join("tests")).expect("tests dir");
    fs::write(
        temp.path().join("src/lib.rs"),
        "// TODO: tracked by CLI stabilization test\npub fn token() -> &'static str { \"sk_live_fake_repopilot_test_token_123456\" }\n",
    )
    .expect("source file");
    fs::write(
        temp.path().join("tests/lib_test.rs"),
        "#[test]\nfn token_exists() { assert!(demo::token().contains(\"sk_live\")); }\n",
    )
    .expect("test file");
    temp
}

#[test]
fn top_level_help_shows_stable_command_surface() {
    let temp = tempfile::tempdir().expect("temp dir");
    let output = run_ok(&["--help"], temp.path());
    let help = stdout(&output);
    let review_position = help.find("review").expect("review command");
    let scan_position = help.find("scan").expect("scan command");
    assert!(
        review_position < scan_position,
        "review must be presented before scan\n{help}"
    );

    for command in [
        "baseline", "scan", "review", "snapshot", "ai", "init", "mcp",
    ] {
        assert!(help.contains(command), "help should show {command}\n{help}");
    }

    for workflow in [
        "Choose by intent:",
        "review      inspect the change you are about to merge",
        "scan        audit the whole repository",
        "mcp         expose local analysis tools; selected checks need client approval",
        "COMMON WORKFLOWS:",
        "repopilot review . --detail full",
        "repopilot mcp --root .",
    ] {
        assert!(
            help.contains(workflow),
            "top-level help should guide workflow {workflow:?}\n{help}"
        );
    }

    for removed in [
        "vibe",
        "harden",
        "prompt",
        "explain",
        "knowledge",
        "compare",
        "doctor",
        "inspect",
    ] {
        assert!(
            !help.contains(&format!("  {removed}  ")),
            "top-level help should not list removed command {removed} as a subcommand\n{help}"
        );
    }
}

#[test]
fn init_generates_opt_in_bootstraps_and_preserves_owned_files() {
    let temp = tempfile::tempdir().expect("temp dir");
    run_ok(&["init", "--all"], temp.path());

    let config = temp.path().join("repopilot.toml");
    let action = temp.path().join(".github/workflows/repopilot-review.yml");
    let mcp = temp.path().join(".repopilot/bootstrap/generic.json");
    assert!(config.is_file());
    assert!(action.is_file());
    assert!(mcp.is_file());
    assert!(
        fs::read_to_string(&action)
            .expect("generated action")
            .contains(&format!("@v{}", env!("CARGO_PKG_VERSION")))
    );

    fs::write(&action, "custom workflow\n").expect("customize action");
    run_ok(&["init", "--all"], temp.path());
    assert_eq!(
        fs::read_to_string(action).expect("preserved action"),
        "custom workflow\n"
    );
}

#[test]
fn init_from_a_nested_git_directory_owns_default_files_at_the_repository_root() {
    let temp = tempfile::tempdir().expect("temp dir");
    let git = Command::new("git")
        .args(["init", "-q"])
        .current_dir(temp.path())
        .output()
        .expect("initialize git repository");
    assert!(git.status.success());
    let nested = temp.path().join("crates/demo");
    fs::create_dir_all(&nested).expect("nested directory");

    run_ok(&["init", "--all"], &nested);

    assert!(temp.path().join("repopilot.toml").is_file());
    assert!(
        temp.path()
            .join(".github/workflows/repopilot-review.yml")
            .is_file()
    );
    assert!(
        temp.path()
            .join(".repopilot/bootstrap/generic.json")
            .is_file()
    );
    assert!(!nested.join("repopilot.toml").exists());
    assert!(!nested.join(".github").exists());
    assert!(!nested.join(".repopilot").exists());
}

#[test]
fn init_keeps_an_explicit_relative_config_path_at_the_invocation_directory() {
    let temp = tempfile::tempdir().expect("temp dir");
    let git = Command::new("git")
        .args(["init", "-q"])
        .current_dir(temp.path())
        .output()
        .expect("initialize git repository");
    assert!(git.status.success());
    let nested = temp.path().join("crates/demo");
    fs::create_dir_all(&nested).expect("nested directory");

    run_ok(&["init", "--path", "local/repopilot.toml"], &nested);

    assert!(nested.join("local/repopilot.toml").is_file());
    assert!(!temp.path().join("local/repopilot.toml").exists());
}

#[test]
fn init_uses_an_explicit_absolute_config_path_as_is() {
    let repository = tempfile::tempdir().expect("repository dir");
    let destination = tempfile::tempdir().expect("destination dir");
    let config = destination.path().join("custom-repopilot.toml");
    let git = Command::new("git")
        .args(["init", "-q"])
        .current_dir(repository.path())
        .output()
        .expect("initialize git repository");
    assert!(git.status.success());

    run_ok(
        &["init", "--path", config.to_str().expect("UTF-8 path")],
        repository.path(),
    );

    assert!(config.is_file());
    assert!(!repository.path().join("custom-repopilot.toml").exists());
}

#[test]
fn init_custom_config_path_is_used_in_suggested_review() {
    let temp = tempfile::tempdir().expect("temp dir");
    let config = temp.path().join("custom/repopilot.toml");
    let output = run_ok(
        &["init", "--path", config.to_str().expect("UTF-8 path")],
        temp.path(),
    );
    let guidance = stdout(&output);
    assert!(
        guidance.contains(&format!(
            "Review current changes:\n  repopilot review . --config {}\nAudit the full repository:",
            config.display()
        )),
        "custom config should be carried into the current-change review and the two routes labeled\n{guidance}"
    );

    let default = tempfile::tempdir().expect("default config dir");
    let output = run_ok(&["init"], default.path());
    let guidance = stdout(&output);
    assert!(
        guidance
            .contains("Review current changes:\n  repopilot review .\nAudit the full repository:"),
        "default root config should not add --config\n{guidance}"
    );
}

#[test]
fn init_suggestions_omit_already_configured_check_ids() {
    let temp = tempfile::tempdir().expect("temp dir");
    fs::write(
        temp.path().join("package.json"),
        r#"{"scripts":{"test":"vitest","build":"vite build"}}"#,
    )
    .expect("package");
    fs::write(
        temp.path().join("repopilot.toml"),
        "[[verification.checks]]\nid = \"node.test\"\nrole = \"test\"\nprogram = \"npm\"\nargs = [\"test\"]\n",
    )
    .expect("config");

    let output = run_ok(
        &[
            "init",
            "--path",
            "repopilot.toml",
            "--suggestions-output",
            ".repopilot/init-suggestions.toml",
        ],
        temp.path(),
    );
    let guidance = stdout(&output);
    assert!(
        guidance.contains("Already configured verification checks: node.test"),
        "configured ID should be explained in init output\n{guidance}"
    );
    let suggestions = fs::read_to_string(temp.path().join(".repopilot/init-suggestions.toml"))
        .expect("suggestions");
    assert!(!suggestions.contains("id = \"node.test\""), "{suggestions}");
    assert!(suggestions.contains("id = \"node.build\""), "{suggestions}");
}

#[test]
fn init_keeps_suggestions_when_config_is_invalid() {
    let temp = tempfile::tempdir().expect("temp dir");
    fs::write(
        temp.path().join("package.json"),
        r#"{"scripts":{"test":"vitest"}}"#,
    )
    .expect("package");
    fs::write(
        temp.path().join("repopilot.toml"),
        "[[verification.checks]\nid = \"node.test\"\n",
    )
    .expect("invalid config");

    let output = run_ok(
        &[
            "init",
            "--path",
            "repopilot.toml",
            "--suggestions-output",
            ".repopilot/init-suggestions.toml",
        ],
        temp.path(),
    );
    let guidance = stdout(&output);
    assert!(
        guidance.contains("comparison unavailable"),
        "init should disclose that configured IDs could not be checked\n{guidance}"
    );
    let suggestions = fs::read_to_string(temp.path().join(".repopilot/init-suggestions.toml"))
        .expect("suggestions");
    assert!(suggestions.contains("id = \"node.test\""), "{suggestions}");
}

#[test]
fn scan_and_review_help_have_flag_descriptions() {
    let temp = tempfile::tempdir().expect("temp dir");
    let scan_help = stdout(&run_ok(&["scan", "--help"], temp.path()));
    let review_help = stdout(&run_ok(&["review", "--help"], temp.path()));

    assert!(scan_help.contains("Path to project, folder, or file to scan"));
    assert!(scan_help.contains("Write report to a file instead of stdout"));
    assert!(scan_help.contains("Scan each detected workspace package separately"));
    assert!(scan_help.contains("Disable progress indicators"));
    assert!(scan_help.contains("Suppress progress indicators and next-step hints"));
    assert!(scan_help.contains("Limit rendered human-format finding details"));
    assert!(scan_help.contains("summary"));

    assert!(review_help.contains("Path to project, folder, or file to review"));
    assert!(review_help.contains("Base Git ref for branch/CI review"));
    assert!(review_help.contains("Review commits and uncommitted edits since a session snapshot"));
    assert!(
        review_help.contains("Select one session record when several sessions share a worktree")
    );
    assert!(review_help.contains("Finding gate: exit 1 when in-diff findings"));
    assert!(review_help.contains("Review-signal gate"));
    assert!(review_help.contains("Path to a bounded repository-rooted intent contract"));
    assert!(review_help.contains("Disable progress indicators"));
}

#[test]
fn grouped_ai_commands_work() {
    let project = create_project();

    let context = run_ok(
        &[
            "ai", "context", ".", "--focus", "security", "--budget", "2k",
        ],
        project.path(),
    );
    let context_out = stdout(&context);
    assert!(context_out.contains("RepoPilot AI Context"));

    // The standalone `ai plan`/`ai prompt` were folded into `ai context`.
    for removed in [["ai", "plan", "."], ["ai", "prompt", "."]] {
        let output = run(&removed, project.path());
        assert!(
            !output.status.success(),
            "removed AI subcommand {removed:?} should no longer be accepted"
        );
    }
}

#[test]
fn legacy_commands_are_removed_from_executable_surface() {
    let project = create_project();

    for command in [
        "vibe",
        "harden",
        "prompt",
        "explain",
        "knowledge",
        "compare",
        "doctor",
        "inspect",
    ] {
        let output = run(&[command, "."], project.path());
        assert_eq!(
            output.status.code(),
            Some(2),
            "legacy command {command} should be rejected\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn overflowing_max_file_size_is_a_usage_error_before_scanning() {
    let project = create_project();
    let report = project.path().join("report.json");
    for size in ["17179869184gb", "17592186044416mb", "18014398509481984kb"] {
        let output = run(
            &[
                "scan",
                ".",
                "--max-file-size",
                size,
                "--output",
                "report.json",
            ],
            project.path(),
        );
        assert_eq!(output.status.code(), Some(2), "{size}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("supported maximum"));
        assert!(output.stdout.is_empty());
        assert!(!report.exists());
    }
}

#[test]
fn exit_codes_distinguish_findings_usage_and_runtime_errors() {
    let project = create_project();

    let threshold = run(
        &[
            "scan",
            ".",
            "--fail-on",
            "low",
            "--format",
            "json",
            "--profile",
            "strict",
        ],
        project.path(),
    );
    assert_eq!(threshold.status.code(), Some(1));

    let usage = run(&["review", ".", "--head", "HEAD"], project.path());
    assert_eq!(usage.status.code(), Some(2));

    let runtime = run(&["scan", "missing-path"], project.path());
    assert_eq!(runtime.status.code(), Some(3));
}

#[test]
fn self_audit_stays_clean_at_high_severity() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = run_ok(&["scan", ".", "--format", "json"], repo);
    let json: Value = serde_json::from_slice(&output.stdout).expect("json output from self-audit");
    let high_or_higher = json["findings"]
        .as_array()
        .map(|findings| {
            findings
                .iter()
                .filter(|finding| matches!(finding["severity"].as_str(), Some("HIGH" | "CRITICAL")))
                .count()
        })
        .unwrap_or(usize::MAX);
    let p0 = json["risk_summary"]["counts"]["p0"].as_u64().unwrap_or(1);
    let p1 = json["risk_summary"]["counts"]["p1"].as_u64().unwrap_or(1);
    let p2 = json["risk_summary"]["counts"]["p2"]
        .as_u64()
        .unwrap_or(u64::MAX);
    assert_eq!(
        high_or_higher,
        0,
        "self-audit high severity should stay clean\n{}",
        serde_json::to_string_pretty(&json).unwrap_or_default()
    );
    assert_eq!(p0, 0, "self-audit should not produce P0 findings");
    assert!(
        p1 <= 1,
        "self-audit should keep default-visible P1 findings within the product signal budget, got {p1}"
    );
    assert!(
        p2 <= 135,
        "self-audit P2 noise should stay within the signal-quality budget, got {p2}\n{}",
        serde_json::to_string_pretty(&json).unwrap_or_default()
    );
}
