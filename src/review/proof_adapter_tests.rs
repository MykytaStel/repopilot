use super::proof::{
    ChangeProofReasonCode, ChangeProofVerdict, ProofCapabilityStatus, ProofScope,
    derive_change_proof_from_review,
};
use super::{MergeReadinessRecord, ReadinessReason, ReadinessReasonCode, ReadinessVerdict};
use crate::findings::provenance::AnalysisScope;
use crate::findings::types::Confidence;
use crate::review::contract::ContractChangeKind;
use crate::review::diff::{ChangeStatus, ChangedFile, ChangedRange, DiffHunk};
use crate::review::model::ReviewReport;
use crate::review::signals::tiered::{
    ConfidenceTier, ReviewSignal, ReviewSignalProvenance, ReviewSignalVerificationPlan,
    SignalFamily,
};
use crate::review::verification::{VerificationPolicy, VerificationPolicyCheck};
use crate::rules::{RuleLifecycle, SignalSource};
use crate::scan::types::{ScanMetadata, ScanMetrics, ScanMode, ScanSummary};
use crate::verification::{VerificationOutcome, VerificationRole, VerificationStatus};
use std::path::PathBuf;

fn report(mode: ScanMode, discovered: usize, analyzed: usize) -> ReviewReport {
    let changed_files = (0..discovered.min(1))
        .map(|_| ChangedFile {
            path: PathBuf::from("src/lib.rs"),
            status: ChangeStatus::Modified,
            ranges: Vec::new(),
            previous_path: None,
            hunks: Vec::new(),
        })
        .collect();
    let mut summary = ScanSummary {
        metadata: ScanMetadata {
            mode,
            ..ScanMetadata::default()
        },
        metrics: ScanMetrics {
            files_discovered: discovered,
            files_analyzed: analyzed,
            changed_files_count: discovered.min(1),
            ..ScanMetrics::default()
        },
        ..ScanSummary::default()
    };
    summary.metadata.root_path = PathBuf::from("/repo");
    ReviewReport {
        analysis_revision: None,
        revisions: Default::default(),
        summary,
        repo_root: PathBuf::from("/repo"),
        baseline_path: None,
        changed_files,
        blast_radius: Vec::new(),
        impact_paths: Default::default(),
        symbol_impact: None,
        ownership: Default::default(),
        ownership_diagnostics: Vec::new(),
        boundary_signals: Vec::new(),
        boundary_missing_test: false,
        tiered_signals: Default::default(),
        timings: Default::default(),
        verification_policy: Default::default(),
        verification: Vec::new(),
        intent: Default::default(),
        findings: Vec::new(),
    }
}

fn readiness(verdict: ReadinessVerdict, reasons: Vec<ReadinessReason>) -> MergeReadinessRecord {
    MergeReadinessRecord {
        verdict,
        reasons,
        impact: Default::default(),
        ownership: Default::default(),
        verification_steps: Vec::new(),
        verification: Vec::new(),
        limitations: Vec::new(),
        risk_delta: None,
    }
}

fn outcome(status: VerificationStatus, revision_compatible: bool) -> VerificationOutcome {
    let revision_after = if revision_compatible {
        "before"
    } else {
        "after"
    };
    VerificationOutcome {
        check_id: "unit".to_string(),
        role: VerificationRole::Test,
        status,
        duration_ms: 1,
        exit_code: Some(0),
        working_directory: ".".to_string(),
        stdout_excerpt: String::new(),
        stderr_excerpt: String::new(),
        stdout_truncated: false,
        stderr_truncated: false,
        revision_before: "before".to_string(),
        revision_after: revision_after.to_string(),
        revision_compatible,
        limitations: Vec::new(),
        reused: false,
        diagnostics: None,
    }
}

#[test]
fn assessed_ready_review_with_passed_check_maps_to_verified() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report.verification = vec![outcome(VerificationStatus::Passed, true)];
    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.verdict, ChangeProofVerdict::Verified);
    assert_eq!(proof.coverage.scope, ProofScope::Changed);
}

#[test]
fn static_only_ready_review_stays_at_review() {
    let report = report(ScanMode::Changed, 1, 1);
    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.verdict, ChangeProofVerdict::Review);
    assert!(
        proof
            .reasons
            .iter()
            .any(|reason| reason.code == ChangeProofReasonCode::InsufficientPolicy)
    );
}

#[test]
fn blocked_verification_maps_to_review_not_broken() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report.verification = vec![outcome(VerificationStatus::Failed, true)];
    let readiness = readiness(
        ReadinessVerdict::Blocked,
        vec![ReadinessReason {
            code: ReadinessReasonCode::VerificationFailed,
            count: 1,
            message: "Selected verification check(s) failed.".to_string(),
        }],
    );

    let proof = derive_change_proof_from_review(&report, &readiness);

    assert_eq!(proof.verdict, ChangeProofVerdict::Review);
    assert!(
        !proof
            .reasons
            .iter()
            .any(|reason| reason.code == ChangeProofReasonCode::BrokenContract)
    );
    assert!(
        proof
            .reasons
            .iter()
            .any(|reason| reason.code == ChangeProofReasonCode::RequiredVerificationFailed)
    );
}

#[test]
fn empty_review_scope_is_not_assessed() {
    let report = report(ScanMode::Changed, 0, 0);
    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.verdict, ChangeProofVerdict::NotAssessed);
    assert!(
        proof
            .reasons
            .iter()
            .any(|reason| reason.code == ChangeProofReasonCode::ScopeNotAssessed)
    );
}

#[test]
fn full_review_uses_discovered_files_for_coverage() {
    let report = report(ScanMode::Full, 4, 3);
    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.coverage.scope, ProofScope::Full);
    assert_eq!(proof.coverage.requested_files, 4);
    assert_eq!(proof.coverage.analyzed_files, 3);
}

#[test]
fn incompatible_pass_is_reported_as_stale_proof() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report.verification = vec![outcome(VerificationStatus::Passed, false)];
    let readiness = readiness(
        ReadinessVerdict::Blocked,
        vec![ReadinessReason {
            code: ReadinessReasonCode::VerificationRevisionChanged,
            count: 1,
            message: "Workspace revision changed during verification.".to_string(),
        }],
    );

    let proof = derive_change_proof_from_review(&report, &readiness);

    assert!(
        proof
            .reasons
            .iter()
            .any(|reason| reason.code == ChangeProofReasonCode::RequiredVerificationStale)
    );
    assert!(
        !proof
            .reasons
            .iter()
            .any(|reason| reason.code == ChangeProofReasonCode::RequiredVerificationUnavailable)
    );
}

#[test]
fn contradictory_pass_revision_flag_cannot_verify() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report.analysis_revision = Some("before".to_string());
    let mut passed = outcome(VerificationStatus::Passed, true);
    passed.revision_after = "after".to_string();
    report.verification = vec![passed];

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.verdict, ChangeProofVerdict::Review);
    assert_eq!(proof.obligations.stale, 1);
    assert_eq!(proof.obligations.satisfied, 0);
}

#[test]
fn contradictory_exit_status_cannot_verify() {
    for exit_code in [None, Some(1)] {
        let mut report = report(ScanMode::Changed, 1, 1);
        let mut passed = outcome(VerificationStatus::Passed, true);
        passed.exit_code = exit_code;
        report.verification = vec![passed];
        let readiness = crate::review::derive_readiness(&report, None, None, None);
        let proof = derive_change_proof_from_review(&report, &readiness);

        assert_eq!(readiness.verdict, ReadinessVerdict::Blocked);
        assert_eq!(proof.verdict, ChangeProofVerdict::Review);
        assert_eq!(proof.obligations.satisfied, 0);
        assert_eq!(proof.obligations.unavailable, 1);
    }
}

#[test]
fn duplicate_unmatched_outcomes_cannot_verify() {
    let mut report = report(ScanMode::Changed, 1, 1);
    let passed = outcome(VerificationStatus::Passed, true);
    report.verification = vec![passed.clone(), passed];
    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.verdict, ChangeProofVerdict::Review);
    assert_eq!(proof.obligations.applicable, 1);
    assert_eq!(proof.obligations.unavailable, 1);
}

#[test]
fn unselected_outcome_cannot_satisfy_configured_policy() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report.verification_policy.configured = vec![VerificationPolicyCheck {
        id: "unit".to_string(),
        role: VerificationRole::Test,
        paths: Vec::new(),
    }];
    report.verification = vec![outcome(VerificationStatus::Passed, true)];
    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.verdict, ChangeProofVerdict::Review);
    assert_eq!(proof.obligations.satisfied, 0);
    assert_eq!(proof.obligations.unavailable, 1);
}

#[test]
fn readiness_rejects_pass_from_another_analysis_revision() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report.analysis_revision = Some("different".to_string());
    report.verification = vec![outcome(VerificationStatus::Passed, true)];
    let readiness = crate::review::derive_readiness(&report, None, None, None);
    let proof = derive_change_proof_from_review(&report, &readiness);

    assert_eq!(readiness.verdict, ReadinessVerdict::Blocked);
    assert_eq!(proof.verdict, ChangeProofVerdict::Review);
    assert_eq!(proof.obligations.stale, 1);
}

#[test]
fn unsupported_delivery_delta_is_limited_and_blocks_verified() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report.changed_files = vec![delivery_changed_file()];
    report.verification_policy = VerificationPolicy {
        configured: vec![VerificationPolicyCheck {
            id: "unit".to_string(),
            role: VerificationRole::Test,
            paths: Vec::new(),
        }],
        selected: vec!["unit".to_string()],
    };
    report.verification = vec![outcome(VerificationStatus::Passed, true)];

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.verdict, ChangeProofVerdict::Review);
    assert!(
        proof
            .reasons
            .iter()
            .any(|reason| reason.code == ChangeProofReasonCode::UnsupportedContractCoverage)
    );
    assert_eq!(
        proof
            .capability_coverage
            .iter()
            .find(|capability| capability.id == "contract-deltas")
            .map(|capability| capability.status),
        Some(ProofCapabilityStatus::Limited)
    );
}

#[test]
fn limited_runtime_delta_blocks_verified_even_when_verification_passes() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report.changed_files = vec![limited_runtime_changed_file()];
    report.verification_policy = VerificationPolicy {
        configured: vec![VerificationPolicyCheck {
            id: "unit".to_string(),
            role: VerificationRole::Test,
            paths: Vec::new(),
        }],
        selected: vec!["unit".to_string()],
    };
    report.verification = vec![outcome(VerificationStatus::Passed, true)];

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.verdict, ChangeProofVerdict::Review);
    assert!(
        proof
            .reasons
            .iter()
            .any(|reason| reason.code == ChangeProofReasonCode::UnsupportedContractCoverage)
    );
    assert_eq!(
        proof
            .capability_coverage
            .iter()
            .find(|capability| capability.id == "contract-deltas")
            .map(|capability| capability.status),
        Some(ProofCapabilityStatus::Limited)
    );
}

#[test]
fn mixed_broken_and_delivery_deltas_keep_both_reasons_visible() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report.changed_files = vec![delivery_changed_file()];
    let mut signal = access_control_signal();
    signal.kind = "behavioral.removed-export-still-imported".to_string();
    signal.family = SignalFamily::Behavioral;
    signal.target_path = Some("src/api.ts".to_string());
    signal.verification_plan = None;
    report.tiered_signals.definitely.push(signal);

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.verdict, ChangeProofVerdict::Broken);
    assert!(
        proof
            .reasons
            .iter()
            .any(|reason| reason.code == ChangeProofReasonCode::BrokenContract)
    );
    assert!(
        proof
            .reasons
            .iter()
            .any(|reason| reason.code == ChangeProofReasonCode::UnsupportedContractCoverage)
    );
    assert_eq!(
        proof
            .capability_coverage
            .iter()
            .find(|capability| capability.id == "contract-deltas")
            .map(|capability| capability.status),
        Some(ProofCapabilityStatus::Limited)
    );
}

#[test]
fn signal_role_requirement_is_unselected_until_matching_check_is_selected() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report
        .tiered_signals
        .definitely
        .push(access_control_signal());
    report.verification_policy = VerificationPolicy {
        configured: vec![VerificationPolicyCheck {
            id: "unit".to_string(),
            role: VerificationRole::Test,
            paths: Vec::new(),
        }],
        selected: Vec::new(),
    };

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.obligations.applicable, 1);
    assert_eq!(proof.obligations.unselected, 1);
    assert_eq!(proof.obligations.unavailable, 0);
}

#[test]
fn signal_role_requirement_is_satisfied_by_selected_matching_check() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report
        .tiered_signals
        .definitely
        .push(access_control_signal());
    report.verification_policy = VerificationPolicy {
        configured: vec![VerificationPolicyCheck {
            id: "unit".to_string(),
            role: VerificationRole::Test,
            paths: Vec::new(),
        }],
        selected: vec!["unit".to_string()],
    };
    report.verification = vec![outcome(VerificationStatus::Passed, true)];

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.obligations.applicable, 1);
    assert_eq!(proof.obligations.satisfied, 1);
    assert_eq!(proof.obligations.unselected, 0);
    assert_eq!(proof.obligations.unavailable, 0);
    assert!(
        proof
            .capability_coverage
            .iter()
            .any(|capability| { capability.id == "verification" && capability.count == 1 })
    );
}

#[test]
fn proof_groups_each_path_scoped_obligation_by_role_across_projections() {
    let mut report = report(ScanMode::Changed, 1, 1);
    let test_signal = access_control_signal();
    let mut second_test_signal = access_control_signal();
    second_test_signal.signal_id = "boundary:src/routes.rs:access-control".to_string();
    second_test_signal.path = "src/routes.rs".to_string();
    let mut type_signal = access_control_signal();
    type_signal.signal_id = "behavioral:src/api.ts:removed-export".to_string();
    type_signal.kind = "behavioral.removed-export-still-imported".to_string();
    type_signal.family = SignalFamily::Behavioral;
    type_signal.path = "src/api.ts".to_string();
    report.tiered_signals.definitely = vec![test_signal, second_test_signal, type_signal];
    report.verification_policy = VerificationPolicy {
        configured: vec![
            VerificationPolicyCheck {
                id: "unit".to_string(),
                role: VerificationRole::Test,
                paths: Vec::new(),
            },
            VerificationPolicyCheck {
                id: "types".to_string(),
                role: VerificationRole::TypeCheck,
                paths: Vec::new(),
            },
        ],
        selected: vec!["unit".to_string(), "types".to_string()],
    };
    let mut type_outcome = outcome(VerificationStatus::Failed, true);
    type_outcome.check_id = "types".to_string();
    type_outcome.role = VerificationRole::TypeCheck;
    report.verification = vec![outcome(VerificationStatus::Passed, true), type_outcome];

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.obligations.applicable, 3);
    assert_eq!(proof.obligations.satisfied, 2);
    assert_eq!(proof.obligations.failed, 1);
    assert_eq!(proof.obligation_groups.len(), 2);
    assert_eq!(
        proof.obligation_groups[0].role,
        Some(VerificationRole::Test)
    );
    assert_eq!(proof.obligation_groups[0].counts.applicable, 2);
    assert_eq!(proof.obligation_groups[0].counts.satisfied, 2);
    assert_eq!(proof.obligation_groups[0].obligations.len(), 2);
    assert_eq!(
        proof.obligation_groups[0].obligations[0].path.as_deref(),
        Some("src/lib.rs")
    );
    assert_eq!(
        proof.obligation_groups[0].obligations[1].path.as_deref(),
        Some("src/routes.rs")
    );
    assert_eq!(
        proof.obligation_groups[0].obligations[0].check_ids,
        ["unit"]
    );
    assert_eq!(
        proof.obligation_groups[0].obligations[0].status,
        super::proof::ProofObligationStatus::Satisfied
    );
    assert_eq!(
        proof.obligation_groups[1].role,
        Some(VerificationRole::TypeCheck)
    );
    assert_eq!(proof.obligation_groups[1].counts.failed, 1);
    assert_eq!(
        proof.obligation_groups[1].obligations[0].path.as_deref(),
        Some("src/api.ts")
    );
    assert_eq!(
        proof.obligation_groups[1].next_action,
        "Fix the failed type-check checks first, then rerun the review."
    );

    let console = crate::review::render::render_console(&report, None);
    let markdown = crate::review::render::render_markdown(&report, None);
    let html = crate::review::render::render_review_html(&report, None, None);
    assert!(console.contains("Verification obligations by role:"));
    assert!(markdown.contains("Verification obligations by role:"));
    assert!(html.contains("Verification obligations by role"));
    assert!(console.contains("test: 2 obligation(s) (2 satisfied"));
    assert!(markdown.contains("test: 2 obligation(s) (2 satisfied"));
    assert!(html.contains("test: 2 obligation(s) (2 satisfied"));
    assert!(console.contains("Fix the failed type-check checks first"));
    assert!(markdown.contains("Fix the failed type-check checks first"));
    assert!(html.contains("Fix the failed type-check checks first"));

    let json: serde_json::Value = serde_json::from_str(
        &crate::review::render::render_json(&report, None).expect("review JSON renders"),
    )
    .expect("review JSON parses");
    let json_groups = &json["change_proof"]["obligation_groups"];
    assert_eq!(json_groups.as_array().unwrap().len(), 2);
    assert_eq!(json_groups[0]["obligations"].as_array().unwrap().len(), 2);
    assert_eq!(json_groups[1]["obligations"][0]["path"], "src/api.ts");
    assert_eq!(json_groups[1]["obligations"][0]["status"], "failed");
    assert_eq!(json_groups[1]["obligations"][0]["check_ids"][0], "types");

    let sarif: serde_json::Value = serde_json::from_str(
        &crate::review::render::render_review_sarif(&report).expect("review SARIF renders"),
    )
    .expect("review SARIF parses");
    assert_eq!(
        sarif["runs"][0]["properties"]["changeProof"]["obligation_groups"][1]["obligations"][0]["path"],
        "src/api.ts"
    );
}

#[test]
fn signal_role_requirement_is_unavailable_without_matching_capability() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report
        .tiered_signals
        .definitely
        .push(access_control_signal());

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.obligations.applicable, 1);
    assert_eq!(proof.obligations.unavailable, 1);
    assert_eq!(proof.obligations.unselected, 0);
}

#[test]
fn selected_path_inapplicable_check_is_unavailable_not_unselected() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report.verification_policy = VerificationPolicy {
        configured: vec![VerificationPolicyCheck {
            id: "unit".to_string(),
            role: VerificationRole::Test,
            paths: vec!["tests/**".to_string()],
        }],
        selected: vec!["unit".to_string()],
    };
    report.verification = vec![outcome(VerificationStatus::Skipped, true)];

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.obligations.unavailable, 1);
    assert_eq!(proof.obligations.unselected, 0);
}

#[test]
fn selected_revision_changed_check_is_stale_not_unselected() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report
        .tiered_signals
        .definitely
        .push(access_control_signal());
    report.verification_policy = VerificationPolicy {
        configured: vec![VerificationPolicyCheck {
            id: "unit".to_string(),
            role: VerificationRole::Test,
            paths: Vec::new(),
        }],
        selected: vec!["unit".to_string()],
    };
    report.verification = vec![outcome(VerificationStatus::Skipped, false)];

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.obligations.stale, 1);
    assert_eq!(proof.obligations.unselected, 0);
}

#[test]
fn role_requirement_without_path_matching_capability_is_unavailable() {
    let mut report = report(ScanMode::Changed, 1, 1);
    report
        .tiered_signals
        .definitely
        .push(access_control_signal());
    report.verification_policy = VerificationPolicy {
        configured: vec![VerificationPolicyCheck {
            id: "unit".to_string(),
            role: VerificationRole::Test,
            paths: vec!["tests/**".to_string()],
        }],
        selected: Vec::new(),
    };

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.obligations.applicable, 1);
    assert_eq!(proof.obligations.unavailable, 1);
    assert_eq!(proof.obligations.unselected, 0);
}

#[test]
fn removed_export_contract_creates_typecheck_obligation_without_signal_plan() {
    let mut report = report(ScanMode::Changed, 1, 1);
    let mut signal = access_control_signal();
    signal.kind = "behavioral.removed-export-still-imported".to_string();
    signal.family = SignalFamily::Behavioral;
    signal.target_path = Some("src/api.ts".to_string());
    signal.path = "src/app.ts".to_string();
    signal.verification_plan = None;
    report.tiered_signals.definitely.push(signal);
    report.verification_policy = VerificationPolicy {
        configured: vec![VerificationPolicyCheck {
            id: "types".to_string(),
            role: VerificationRole::TypeCheck,
            paths: Vec::new(),
        }],
        selected: Vec::new(),
    };

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.contract_deltas.len(), 1);
    assert_eq!(proof.obligations.applicable, 1);
    assert_eq!(proof.obligations.unselected, 1);
}

#[test]
fn rust_arity_contract_is_a_broken_public_symbol_with_typecheck_obligation() {
    let mut report = report(ScanMode::Changed, 1, 1);
    let mut signal = access_control_signal();
    signal.kind = "behavioral.rust-public-function-arity-changed".to_string();
    signal.family = SignalFamily::Behavioral;
    signal.target_path = Some("src/api.rs".to_string());
    signal.path = "src/lib.rs".to_string();
    signal.verification_plan = None;
    report.tiered_signals.definitely.push(signal);
    report.verification_policy = VerificationPolicy {
        configured: vec![VerificationPolicyCheck {
            id: "types".to_string(),
            role: VerificationRole::TypeCheck,
            paths: Vec::new(),
        }],
        selected: Vec::new(),
    };

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.verdict, ChangeProofVerdict::Broken);
    assert_eq!(proof.contract_deltas.len(), 1);
    assert_eq!(
        proof.contract_deltas[0].change,
        ContractChangeKind::FunctionArityChanged
    );
    assert_eq!(proof.obligations.applicable, 1);
    assert_eq!(proof.obligations.unselected, 1);
}

#[test]
fn rust_struct_field_contract_is_a_broken_public_symbol_with_typecheck_obligation() {
    let mut report = report(ScanMode::Changed, 1, 1);
    let mut signal = access_control_signal();
    signal.kind = "behavioral.rust-public-struct-field-removed".to_string();
    signal.family = SignalFamily::Behavioral;
    signal.target_path = Some("src/api.rs".to_string());
    signal.path = "src/lib.rs".to_string();
    signal.verification_plan = None;
    report.tiered_signals.definitely.push(signal);
    report.verification_policy = VerificationPolicy {
        configured: vec![VerificationPolicyCheck {
            id: "types".to_string(),
            role: VerificationRole::TypeCheck,
            paths: Vec::new(),
        }],
        selected: Vec::new(),
    };

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.verdict, ChangeProofVerdict::Broken);
    assert_eq!(proof.contract_deltas.len(), 1);
    assert_eq!(
        proof.contract_deltas[0].change,
        ContractChangeKind::StructFieldRemoved
    );
    assert_eq!(proof.obligations.applicable, 1);
    assert_eq!(proof.obligations.unselected, 1);
}

#[test]
fn rust_enum_variant_contract_is_a_broken_public_symbol_with_typecheck_obligation() {
    let mut report = report(ScanMode::Changed, 1, 1);
    let mut signal = access_control_signal();
    signal.kind = "behavioral.rust-public-enum-variant-removed".to_string();
    signal.family = SignalFamily::Behavioral;
    signal.target_path = Some("src/api.rs".to_string());
    signal.path = "src/lib.rs".to_string();
    signal.verification_plan = None;
    report.tiered_signals.definitely.push(signal);
    report.verification_policy = VerificationPolicy {
        configured: vec![VerificationPolicyCheck {
            id: "types".to_string(),
            role: VerificationRole::TypeCheck,
            paths: Vec::new(),
        }],
        selected: Vec::new(),
    };

    let proof =
        derive_change_proof_from_review(&report, &readiness(ReadinessVerdict::Ready, vec![]));

    assert_eq!(proof.verdict, ChangeProofVerdict::Broken);
    assert_eq!(proof.contract_deltas.len(), 1);
    assert_eq!(
        proof.contract_deltas[0].change,
        ContractChangeKind::RemovedExport
    );
    assert_eq!(proof.obligations.applicable, 1);
    assert_eq!(proof.obligations.unselected, 1);
}

fn access_control_signal() -> ReviewSignal {
    ReviewSignal {
        signal_id: "boundary:src/lib.rs:access-control".to_string(),
        kind: "boundary.access-control".to_string(),
        family: SignalFamily::Boundary,
        tier: ConfidenceTier::DefinitelySensitive,
        confidence: Confidence::High,
        path: "src/lib.rs".to_string(),
        target_path: None,
        line: Some(4),
        line_start: Some(4),
        line_end: Some(4),
        evidence_lines: vec![4],
        headline: "access control changed".to_string(),
        detail: None,
        blast_radius: 0,
        provenance: ReviewSignalProvenance {
            detector: "test".to_string(),
            lifecycle: RuleLifecycle::Stable,
            signal_source: SignalSource::GitDiff,
            analysis_scope: AnalysisScope::GitDiff,
        },
        suppressed: false,
        suppression_reason: None,
        gate_eligible: true,
        verification_plan: Some(ReviewSignalVerificationPlan {
            steps: vec!["run focused test".to_string()],
        }),
    }
}

fn delivery_changed_file() -> ChangedFile {
    ChangedFile {
        path: PathBuf::from(".github/workflows/ci.yml"),
        status: ChangeStatus::Modified,
        ranges: vec![ChangedRange { start: 4, end: 4 }],
        previous_path: None,
        hunks: vec![DiffHunk {
            header: None,
            old_range: Some(ChangedRange { start: 4, end: 1 }),
            new_range: Some(ChangedRange { start: 4, end: 1 }),
            added_lines: vec!["permissions: write-all".to_string()],
            removed_lines: vec!["permissions: read-all".to_string()],
        }],
    }
}

fn limited_runtime_changed_file() -> ChangedFile {
    ChangedFile {
        path: PathBuf::from(".env"),
        status: ChangeStatus::Modified,
        ranges: vec![ChangedRange { start: 1, end: 1 }],
        previous_path: None,
        hunks: vec![DiffHunk {
            header: None,
            new_range: Some(ChangedRange { start: 1, end: 1 }),
            old_range: Some(ChangedRange { start: 1, end: 1 }),
            added_lines: vec!["DATABASE_URL=postgres://new".to_string()],
            removed_lines: Vec::new(),
        }],
    }
}
