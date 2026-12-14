use repopilot::audits::security::env_file_committed::EnvFileCommittedAudit;
use repopilot::audits::security::private_key_candidate::PrivateKeyCandidateAudit;
use repopilot::audits::security::secret_candidate::SecretCandidateAudit;
use repopilot::audits::traits::{FileAudit, ProjectAudit};
use repopilot::findings::types::Confidence;
use repopilot::scan::config::ScanConfig;
use repopilot::scan::facts::{FileFacts, ScanFacts};
use std::path::PathBuf;

#[test]
fn secret_candidate_masks_secret_values_and_skips_placeholders() {
    let file = file(
        "src/config.rs",
        "API_KEY = \"abc123xyz987\"\npassword = \"\"\ntoken = \"${TOKEN}\"\n",
    );

    let findings = SecretCandidateAudit.audit(&file, &ScanConfig::default());

    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule_id, "security.secret-candidate");
    assert!(findings[0].evidence[0].snippet.contains("abc...***"));
    assert!(!findings[0].evidence[0].snippet.contains("abc123xyz987"));
}

#[test]
fn secret_candidate_redaction_handles_unicode_without_panicking() {
    let file = file("src/config.rs", "PASSWORD = \"pa😊ssword-with-unicode\"\n");

    let findings = SecretCandidateAudit.audit(&file, &ScanConfig::default());

    assert_eq!(findings.len(), 1);
    let snippet = &findings[0].evidence[0].snippet;
    assert!(
        snippet.contains("pa😊...***"),
        "unexpected redaction: {snippet}"
    );
    assert!(!snippet.contains("pa😊ssword-with-unicode"));
}

#[test]
fn secret_candidate_keeps_demo_docker_credentials_visible_and_masked() {
    let compose = file(
        "docker-compose.yml",
        "environment:\n  SA_PASSWORD=@someThingComplicated1234\n",
    );
    let appsettings = file(
        "src/PublicApi/appsettings.Docker.json",
        "    \"CatalogConnection\": \"Server=sqlserver,1433;User Id=sa;Password=@someThingComplicated1234;Trusted_Connection=false;TrustServerCertificate=true;\",\n",
    );

    let compose_findings = SecretCandidateAudit.audit(&compose, &ScanConfig::default());
    assert_eq!(
        compose_findings.len(),
        1,
        "demo credential must remain a finding"
    );
    assert_eq!(compose_findings[0].confidence, Confidence::High);
    let compose_snippet = &compose_findings[0].evidence[0].snippet;
    assert!(
        compose_snippet.contains("@so...***"),
        "unexpected redaction: {compose_snippet}"
    );
    assert!(!compose_snippet.contains("@someThingComplicated1234"));

    let appsettings_findings = SecretCandidateAudit.audit(&appsettings, &ScanConfig::default());
    assert_eq!(
        appsettings_findings.len(),
        1,
        "demo credential must remain a finding"
    );
    assert_eq!(appsettings_findings[0].confidence, Confidence::High);
    let appsettings_snippet = &appsettings_findings[0].evidence[0].snippet;
    assert!(
        appsettings_snippet.contains("Server=sqlserver")
            && appsettings_snippet.contains("Password=@so...***"),
        "the matched password segment should be masked in place: {appsettings_snippet}"
    );
    assert!(!appsettings_snippet.contains("@someThingComplicated1234"));
}

#[test]
fn secret_candidate_skips_test_and_fixture_paths() {
    let file = file("tests/fixture.rs", "API_KEY = \"abc123xyz987\"\n");

    let findings = SecretCandidateAudit.audit(&file, &ScanConfig::default());

    assert!(findings.is_empty());
}

#[test]
fn secret_candidate_skips_docs_and_lock_files() {
    for path in [
        "README.md",
        "docs/security.md",
        "Cargo.lock",
        "pnpm-lock.yaml",
    ] {
        let f = file(path, "API_KEY = \"xK9mQ2pL8rT5vN3wY7\"\n");
        let findings = SecretCandidateAudit.audit(&f, &ScanConfig::default());
        assert!(
            findings.is_empty(),
            "docs and lock files must not be scanned for secrets: {path}"
        );
    }
}

#[test]
fn secret_candidate_detects_and_masks_jwt_like_tokens() {
    let token = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c";
    let file = file(
        "src/config.rs",
        &format!("const TOKEN: &str = \"{token}\";\n"),
    );

    let findings = SecretCandidateAudit.audit(&file, &ScanConfig::default());

    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule_id, "security.secret-candidate");
    assert!(findings[0].evidence[0].snippet.contains("eyJhbGci...***"));
    assert!(!findings[0].evidence[0].snippet.contains(token));
}

#[test]
fn secret_candidate_does_not_flag_secret_scanner_variable_names() {
    let file = file(
        "src/audits/security/secret_candidate.rs",
        "let jwt = find_jwt_like_token(line)?;\n",
    );

    let findings = SecretCandidateAudit.audit(&file, &ScanConfig::default());

    assert!(findings.is_empty());
}

#[test]
fn secret_candidate_does_not_flag_variable_references() {
    for line in [
        "api_key=api_key,\n",
        "api_key=settings.openai_api_key,\n",
        "api_key=process.env.OPENAI_API_KEY,\n",
        "password=password,\n",
        "access_token=self.access_token,\n",
    ] {
        let f = file("src/provider.py", line);
        let findings = SecretCandidateAudit.audit(&f, &ScanConfig::default());
        assert!(
            findings.is_empty(),
            "variable reference must not be flagged as a secret: `{line}` -> {findings:?}"
        );
    }
}

#[test]
fn secret_candidate_does_not_flag_rust_path_qualifier() {
    // `Token::RecursiveSuffix` is an enum-path qualifier, not a `token: <secret>`
    // assignment — the `::` after the keyword names a type, not a credential.
    // (Regression: ripgrep's glob parser flagged `Token::RecursiveSuffix`.)
    for line in [
        "                Token::RecursivePrefix\n",
        "                | Token::RecursiveSuffix\n",
        "    let value = Self::secret_key();\n",
    ] {
        let f = file("crates/globset/src/glob.rs", line);
        let findings = SecretCandidateAudit.audit(&f, &ScanConfig::default());
        assert!(
            findings.is_empty(),
            "a `::` path qualifier must not be flagged as a secret: `{line}` -> {findings:?}"
        );
    }
}

#[test]
fn secret_candidate_does_not_borrow_values_from_unrelated_fields() {
    for line in [
        r#"type Config = { token: string; label = "AbC123xYz987" };"#,
        r#"function render(token: string, label = "AbC123xYz987") {}"#,
        r#"fn render(token: String) { let label = "AbC123xYz987"; }"#,
    ] {
        let f = file("src/config.ts", line);
        let findings = SecretCandidateAudit.audit(&f, &ScanConfig::default());
        assert!(findings.is_empty(), "{line}: {findings:?}");
    }
}

#[test]
fn secret_candidate_masks_the_detected_assignment_not_an_earlier_key() {
    for line in [
        r#"const token: string = "AbC123xYz987";"#,
        r#"const cfg = { token: "placeholder", other: 1, token: "AbC123xYz987" };"#,
        r#"const token: &str = "AbC123xYz987";"#,
        r#"const cfg = { token: "AbC123xYz987=extra" };"#,
    ] {
        let f = file("src/config.ts", line);
        let findings = SecretCandidateAudit.audit(&f, &ScanConfig::default());
        assert_eq!(findings.len(), 1, "{line}: {findings:?}");
        let snippet = &findings[0].evidence[0].snippet;
        assert!(snippet.contains("AbC...***"), "{snippet}");
        assert!(!snippet.contains("AbC123xYz987"), "{snippet}");
    }
}

#[test]
fn secret_candidate_keeps_kebab_and_snake_slugs_as_low_confidence() {
    for line in [
        "  OAI_API_KEY: \"excalidraw-oai-api-key\",\n",
        "password: \"correct-horse-battery-staple\",\n",
        "client_secret: \"prod-service-access-token\",\n",
        "auth_token: \"internal_service_access_token\",\n",
    ] {
        let slug = file("packages/common/src/constants.ts", line);
        let findings = SecretCandidateAudit.audit(&slug, &ScanConfig::default());
        assert_eq!(
            findings.len(),
            1,
            "lowercase secret-shaped slug must remain available in raw/strict findings: `{line}`"
        );
        assert_eq!(findings[0].confidence, Confidence::Low);
    }
}

#[test]
fn secret_candidate_treats_algolia_docsearch_key_as_low() {
    // The Algolia DocSearch widget config carries the public, search-only API key
    // (it ships in the browser bundle), so the `apiKey` here is not a committed
    // secret — but keep it Low so strict still surfaces the value.
    let config = file(
        "dev-docs/docusaurus.config.js",
        "      algolia: {\n        appId: \"8FEAOD28DI\",\n        apiKey: \"4b07cca33ff2d2919bc95ff98f148e9e\",\n        indexName: \"excalidraw\",\n      },\n",
    );
    let findings = SecretCandidateAudit.audit(&config, &ScanConfig::default());

    assert_eq!(findings.len(), 1, "Algolia search key still fires (strict)");
    assert_eq!(findings[0].confidence, Confidence::Low);
}

#[test]
fn secret_candidate_keeps_real_secret_high_in_algolia_config_file() {
    // The Algolia downgrade is scoped to the `apiKey` field — a real credential
    // elsewhere in the same config file must still flag as High.
    let config = file(
        "dev-docs/docusaurus.config.js",
        "      algolia: { appId: \"8FEAOD28DI\", apiKey: \"4b07cca33ff2d2919bc95ff98f148e9e\", indexName: \"excalidraw\" },\n      client_secret: \"sk-Zj4Hn8Qw2Kp6Mv9Rs1Tb7\",\n",
    );
    let findings = SecretCandidateAudit.audit(&config, &ScanConfig::default());

    let high: Vec<_> = findings
        .iter()
        .filter(|f| f.confidence == Confidence::High)
        .collect();
    assert_eq!(
        high.len(),
        1,
        "the real client_secret must stay High even in an Algolia config file: {findings:?}"
    );
}

#[test]
fn secret_candidate_keeps_unrelated_api_key_high_in_algolia_config_file() {
    let config = file(
        "dev-docs/docusaurus.config.js",
        "      algolia: { appId: \"8FEAOD28DI\", apiKey: \"4b07cca33ff2d2919bc95ff98f148e9e\", indexName: \"excalidraw\" },\n      stripe: { apiKey: \"sk_live_Zj4Hn8Qw2Kp6Mv9Rs1Tb7\" },\n",
    );
    let findings = SecretCandidateAudit.audit(&config, &ScanConfig::default());

    let high: Vec<_> = findings
        .iter()
        .filter(|f| f.confidence == Confidence::High)
        .collect();
    assert_eq!(
        high.len(),
        1,
        "only the Algolia apiKey should be downgraded: {findings:?}"
    );
}

#[test]
fn secret_candidate_keeps_mixed_case_credentials_high_confidence() {
    let real = file(
        "packages/common/src/constants.ts",
        "  OAI_API_KEY: \"sk-Zj4Hn8Qw2Kp6Mv9Rs1Tb7\",\n",
    );
    let findings = SecretCandidateAudit.audit(&real, &ScanConfig::default());

    assert_eq!(findings.len(), 1, "a real secret-shaped value must fire");
    assert_eq!(findings[0].confidence, Confidence::High);
}

#[test]
fn secret_candidate_does_not_flag_shell_expansions() {
    // A captured command output or variable expansion is not a literal secret,
    // even when a closing quote and line continuation follow it.
    for line in [
        "token=\"$(printf '%s' \"$auth_response\" | json_field token)\"\n",
        "  -e POSTGRES_PASSWORD=\"$PGPASSWORD\" \\\n",
        "API_TOKEN=`vault read secret/token`\n",
    ] {
        let f = file("scripts/deploy.sh", line);
        let findings = SecretCandidateAudit.audit(&f, &ScanConfig::default());
        assert!(
            findings.is_empty(),
            "shell expansion must not be flagged as a secret: `{line}` -> {findings:?}"
        );
    }
}

#[test]
fn secret_candidate_skips_inline_cfg_test_module_but_keeps_production() {
    // A fake credential inside an inline `#[cfg(test)]` module is a fixture;
    // a real assignment in the production body of the same file still counts.
    let file = file(
        "src/api/dto/auth.rs",
        "pub const API_KEY: &str = \"abc123xyz987def\";\n\
         #[cfg(test)]\n\
         mod tests {\n\
             fn case() {\n\
                 let password = \"sup3rSekret_inTest_99\";\n\
             }\n\
         }\n",
    );

    let findings = SecretCandidateAudit.audit(&file, &ScanConfig::default());

    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].evidence[0].line_start, 1);
}

#[test]
fn secret_candidate_detects_secret_named_literals() {
    let file = file("src/config.rs", "let jwt = \"abc123xyz987\";\n");

    let findings = SecretCandidateAudit.audit(&file, &ScanConfig::default());

    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule_id, "security.secret-candidate");
    assert!(findings[0].evidence[0].snippet.contains("abc...***"));
}

#[test]
fn private_key_candidate_reports_header_without_key_body() {
    let file = file(
        "src/key.pem",
        "-----BEGIN RSA PRIVATE KEY-----\nvery-secret-key-bytes\n-----END RSA PRIVATE KEY-----\n",
    );

    let findings = PrivateKeyCandidateAudit.audit(&file, &ScanConfig::default());

    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule_id, "security.private-key-candidate");
    assert_eq!(
        findings[0].evidence[0].snippet,
        "-----BEGIN RSA PRIVATE KEY-----"
    );
    assert!(
        !findings[0].evidence[0]
            .snippet
            .contains("very-secret-key-bytes")
    );
}

#[test]
fn private_key_candidate_ignores_documented_examples() {
    let file = file(
        "docs/rulesets.md",
        "Example: -----BEGIN RSA PRIVATE KEY-----\n",
    );

    let findings = PrivateKeyCandidateAudit.audit(&file, &ScanConfig::default());

    assert!(findings.is_empty());
}

fn env_findings(name: &str, content: &str) -> Vec<repopilot::findings::types::Finding> {
    let facts = ScanFacts {
        root_path: PathBuf::from("demo"),
        files: vec![file(name, content)],
        files_analyzed: 1,
        ..ScanFacts::default()
    };
    EnvFileCommittedAudit.audit(&facts, &ScanConfig::default())
}

fn unreadable_env_findings(name: &str) -> Vec<repopilot::findings::types::Finding> {
    let facts = ScanFacts {
        root_path: PathBuf::from("demo"),
        files: vec![FileFacts {
            path: PathBuf::from(name),
            content: None,
            ..file(name, "")
        }],
        files_analyzed: 1,
        ..ScanFacts::default()
    };
    EnvFileCommittedAudit.audit(&facts, &ScanConfig::default())
}

#[test]
fn env_file_committed_always_flags_local_secret_files() {
    // `.env` / `.env.local` are the developer-local secret files — committing
    // one at all is the anti-pattern, regardless of contents.
    for name in [".env", ".env.local"] {
        let findings = env_findings(name, "API_KEY=abc123xyz987\n");
        assert_eq!(findings.len(), 1, "{name} must be flagged");
        assert_eq!(findings[0].rule_id, "security.env-file-committed");
    }
}

#[test]
fn env_file_committed_fails_closed_when_shared_env_content_is_unreadable() {
    let findings = unreadable_env_findings("missing/.env.production");

    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].rule_id, "security.env-file-committed");
    assert_eq!(findings[0].confidence, Confidence::High);
}

#[test]
fn env_file_committed_skips_public_build_config_without_secret_shape() {
    let content = "VITE_API_URL=https://api.example.com\n\
        VITE_FEATURE_ENABLED=true\n";

    for name in [".env.production", ".env.development", ".env.staging"] {
        assert!(
            env_findings(name, content).is_empty(),
            "{name} with only ordinary public build config must not be flagged"
        );
    }
}

#[test]
fn env_file_committed_skips_ordinary_quoted_config_values() {
    let content = "MODE=\"production\"\n\
        APP_NAME=\"excalidraw\"\n\
        SERVICE_NAME=\"production-service\"\n\
        ENVIRONMENT=\"development\"\n";

    assert!(
        env_findings(".env.production", content).is_empty(),
        "ordinary quoted config values must not be treated as secrets"
    );
}

#[test]
fn env_file_committed_downgrades_public_browser_credentials_to_low_confidence() {
    let findings = env_findings(
        ".env.production",
        "VITE_FIREBASE_CONFIG={\"apiKey\":\"FixtureOnlyPublicKey9qLx7Zr2Mv8Np4Tc6Yw3\"}\n",
    );

    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].rule_id, "security.env-file-committed");
    assert_eq!(findings[0].confidence, Confidence::Low);
}

#[test]
fn env_file_committed_flags_public_prefixed_sensitive_keys_as_high_confidence() {
    for line in [
        "VITE_DATABASE_PASSWORD=Zj4Hn8Qw2Kp6Mv9Rs1Tb7\n",
        "NEXT_PUBLIC_CLIENT_SECRET=sk-live-123456789\n",
        "PUBLIC_AUTH_TOKEN=ghp_actualCredential123\n",
    ] {
        let findings = env_findings(".env.production", line);
        assert_eq!(findings.len(), 1, "{line} -> {findings:?}");
        assert_eq!(findings[0].rule_id, "security.env-file-committed");
        assert_eq!(findings[0].confidence, Confidence::High);
    }
}

#[test]
fn env_file_committed_does_not_match_sensitive_substrings_inside_words() {
    let content = "TOKENIZER_MODEL=\"cl100k_base\"\n\
        SECRETARY_EMAIL=\"alice@example.com\"\n\
        VITE_PASSWORD_POLICY=\"minimum-length-12\"\n";

    assert!(
        env_findings(".env.production", content).is_empty(),
        "sensitive substrings inside ordinary words must not trigger env-file findings"
    );
}

#[test]
fn env_file_committed_flags_public_provider_tokens_as_high_confidence() {
    for line in [
        "VITE_OPENAI_API_KEY=sk-proj-realCredential123456\n",
        "NEXT_PUBLIC_STRIPE_SECRET=sk_live_realCredential123456\n",
    ] {
        let findings = env_findings(".env.production", line);
        assert_eq!(findings.len(), 1, "{line} -> {findings:?}");
        assert_eq!(findings[0].rule_id, "security.env-file-committed");
        assert_eq!(findings[0].confidence, Confidence::High);
    }
}

#[test]
fn env_file_committed_flags_provider_tokens_regardless_of_key_name() {
    for line in [
        "GITHUB_PAT=ghp_actualCredential123456\n",
        "CREDENTIAL=sk-proj-realCredential123456\n",
    ] {
        let findings = env_findings(".env.production", line);
        assert_eq!(findings.len(), 1, "{line} -> {findings:?}");
        assert_eq!(findings[0].rule_id, "security.env-file-committed");
        assert_eq!(findings[0].confidence, Confidence::High);
    }
}

#[test]
fn env_file_committed_flags_non_public_secret_assignment_as_high_confidence() {
    let findings = env_findings(
        ".env.production",
        "DATABASE_PASSWORD=Zj4Hn8Qw2Kp6Mv9Rs1Tb7\n",
    );
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].rule_id, "security.env-file-committed");
    assert_eq!(findings[0].confidence, Confidence::High);
}

#[test]
fn env_file_committed_flags_credentials_embedded_in_urls() {
    for line in [
        "DATABASE_URL=https://admin:realPassword123@example.com\n",
        "API_URL=https://api.example.com?access_token=realToken123456\n",
    ] {
        let findings = env_findings(".env.production", line);
        assert_eq!(findings.len(), 1, "{line} -> {findings:?}");
        assert_eq!(findings[0].rule_id, "security.env-file-committed");
        assert_eq!(findings[0].confidence, Confidence::High);
    }
}

#[test]
fn secret_candidate_skips_ellipsis_truncated_values() {
    // Common in documentation and README examples — clearly not real secrets.
    for line in [
        r#"const API_KEY = "sk_live_…";"#,
        r#"const TOKEN = "eyJhbGci...";"#,
        r#"password = "hunter2...""#,
    ] {
        let f = file("src/config.rs", &format!("{line}\n"));
        let findings = SecretCandidateAudit.audit(&f, &ScanConfig::default());
        assert!(
            findings.is_empty(),
            "ellipsis-truncated value must not be flagged: `{line}` → {findings:?}"
        );
    }
}

#[test]
fn secret_candidate_skips_low_entropy_values() {
    // Low-entropy strings (repetitive English words) look like secrets by keyword alone
    // but their character diversity is too low to be real credentials.
    for line in [
        r#"const SECRET = "testtest";"#,
        r#"password = "aaaaaaaa";"#,
        r#"api_key = "abcabcab";"#,
        r#"password = "password";"#,
        r#"password = "test-password";"#,
        r#"secret = "dummy";"#,
        r#"token = "example";"#,
        r#"api_key = "$PGPASSWORD";"#,
        r#"token = "${TOKEN}";"#,
    ] {
        let f = file("src/config.rs", &format!("{line}\n"));
        let findings = SecretCandidateAudit.audit(&f, &ScanConfig::default());
        assert!(
            findings.is_empty(),
            "low-entropy value must not be flagged: `{line}` → {findings:?}"
        );
    }
}

#[test]
fn secret_candidate_skips_api_key_placeholders_and_shell_examples() {
    for line in [
        r#"echo 'export OPENAI_API_KEY="your-openai-api-key"'"#,
        r#"echo 'export GEMINI_API_KEY="your-gemini-api-key"'"#,
        r#"echo 'export ANTHROPIC_API_KEY="replace-with-anthropic-api-key"'"#,
        r#"const setup = "export OPENAI_API_KEY=<OPENAI_API_KEY>";"#,
        r#"const setup = "export GEMINI_API_KEY=${GEMINI_API_KEY}";"#,
        r#"const setup = "export ANTHROPIC_API_KEY=example-anthropic-api-key";"#,
    ] {
        let f = file(
            "src/features/settings/SettingsTab.tsx",
            &format!("{line}\n"),
        );
        let findings = SecretCandidateAudit.audit(&f, &ScanConfig::default());
        assert!(
            findings.is_empty(),
            "placeholder shell example must not be flagged: `{line}` -> {findings:?}"
        );
    }
}

#[test]
fn secret_candidate_flags_high_entropy_values() {
    // High-entropy strings (mixed case + digits + symbols) are real credentials.
    for line in [
        r#"api_key = "xK9mQ2pL8rT5vN3wY7";"#,
        r#"secret_key = "Zj4Hn8Qw2Kp6Mv9Rs";"#,
        r#"api_key = sk_live_xK9mQ2pL8rT5vN3wY7;"#,
    ] {
        let f = file("src/config.rs", &format!("{line}\n"));
        let findings = SecretCandidateAudit.audit(&f, &ScanConfig::default());
        assert!(
            !findings.is_empty(),
            "high-entropy value must be flagged: `{line}`"
        );
        assert_eq!(findings[0].confidence, Confidence::High);
    }
}

#[test]
fn secret_candidate_flags_provider_looking_values_after_placeholder_filtering() {
    for line in [
        r#"OPENAI_API_KEY = "sk-proj-xK9mQ2pL8rT5vN3wY7";"#,
        r#"GEMINI_API_KEY = "AIzaSyD4mmyKeyQ7m2vK9pL4xR8tN6zB3w";"#,
        r#"GITHUB_TOKEN = "github_pat_11ABCDEFG0xK9mQ2pL8rT5vN3wY7";"#,
        r#"AWS_ACCESS_KEY_ID = "AKIAIOSFODNN7EXAMPLE";"#,
    ] {
        let f = file("src/config.ts", &format!("{line}\n"));
        let findings = SecretCandidateAudit.audit(&f, &ScanConfig::default());
        assert!(
            !findings.is_empty(),
            "provider-looking value must still be flagged: `{line}`"
        );
        assert_eq!(findings[0].confidence, Confidence::High);
        assert!(
            !findings[0].evidence[0]
                .snippet
                .contains("xK9mQ2pL8rT5vN3wY7")
        );
    }
}

fn file(path: &str, content: &str) -> FileFacts {
    FileFacts {
        path: PathBuf::from(path),
        language: None,
        non_empty_lines: content.lines().count(),
        branch_count: 0,
        imports: Vec::new(),
        content: Some(content.to_string()),
        has_inline_tests: false,
        in_executable_package: false,
        deferred_imports: Vec::new(),
        content_markers: Default::default(),
    }
}
