use repopilot::config::loader::load_optional_config;
use repopilot::verification::VerificationRole;
use std::path::Path;

#[test]
fn repository_checks_are_explicit_offline_and_scoped() {
    let config_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("repopilot.toml");
    let config = load_optional_config(&config_path).expect("repository config");
    let checks = config.verification.checks;

    let ids = checks
        .iter()
        .map(|check| check.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        ids,
        [
            "rust-format",
            "rust-clippy",
            "rust-check",
            "rust-tests",
            "npm-tests",
            "npm-package",
            "workflow-lint",
            "release-contract",
            "script-tests",
        ]
    );

    let expected = [
        (
            VerificationRole::Lint,
            600,
            ["--offline", "--locked", "fmt", "--all", "--", "--check"].as_slice(),
        ),
        (
            VerificationRole::Lint,
            600,
            [
                "--offline",
                "--locked",
                "clippy",
                "--all-targets",
                "--all-features",
                "--",
                "-D",
                "warnings",
            ]
            .as_slice(),
        ),
        (
            VerificationRole::Build,
            600,
            [
                "--offline",
                "--locked",
                "check",
                "--all-targets",
                "--all-features",
            ]
            .as_slice(),
        ),
        (
            VerificationRole::Test,
            600,
            ["--offline", "--locked", "test", "--all"].as_slice(),
        ),
    ];

    for (check, (role, timeout_seconds, args)) in checks.iter().zip(expected) {
        assert_eq!(check.role, role, "{}", check.id);
        assert_eq!(check.program, Path::new("cargo"), "{}", check.id);
        assert_eq!(check.args, args, "{}", check.id);
        assert_eq!(check.working_directory, Path::new("."), "{}", check.id);
        assert_eq!(check.timeout_seconds, timeout_seconds, "{}", check.id);
        assert!(!check.cache.enabled, "{}", check.id);
        for path in [
            "src/**",
            "tests/**",
            "Cargo.toml",
            "Cargo.lock",
            "build.rs",
            "rust-toolchain.toml",
            "repopilot.toml",
        ] {
            assert!(
                check.paths.iter().any(|configured| configured == path),
                "{} misses {path}",
                check.id
            );
        }
    }

    let additional = [
        (
            "npm-tests",
            VerificationRole::Test,
            "npm",
            ["test"].as_slice(),
            "package.json",
            600,
        ),
        (
            "npm-package",
            VerificationRole::Build,
            "npm",
            ["pack", "--dry-run"].as_slice(),
            "package.json",
            600,
        ),
        (
            "workflow-lint",
            VerificationRole::Test,
            "actionlint",
            [].as_slice(),
            ".github/workflows/**",
            300,
        ),
        (
            "release-contract",
            VerificationRole::Test,
            "python3",
            ["scripts/release-contract.py", "check"].as_slice(),
            "action.yml",
            600,
        ),
        (
            "script-tests",
            VerificationRole::Test,
            "python3",
            [
                "-m",
                "unittest",
                "discover",
                "-s",
                "scripts/tests",
                "-p",
                "test_*.py",
            ]
            .as_slice(),
            "scripts/**",
            600,
        ),
    ];

    for (id, role, program, args, path, timeout_seconds) in additional {
        let check = checks
            .iter()
            .find(|check| check.id == id)
            .unwrap_or_else(|| panic!("missing verification check {id}"));
        assert_eq!(check.role, role, "{id}");
        assert_eq!(check.program, Path::new(program), "{id}");
        assert_eq!(check.args, args, "{id}");
        assert_eq!(check.working_directory, Path::new("."), "{id}");
        assert_eq!(check.timeout_seconds, timeout_seconds, "{id}");
        assert!(!check.cache.enabled, "{id}");
        assert!(
            check.paths.iter().any(|configured| configured == path),
            "{id} misses {path}"
        );
    }
}
