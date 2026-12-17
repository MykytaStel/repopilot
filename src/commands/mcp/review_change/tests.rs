use super::verification_ids;
use serde_json::json;

#[test]
fn missing_and_empty_verification_selectors_are_equivalent() {
    assert_eq!(
        verification_ids(&json!({})).expect("missing selector"),
        verification_ids(&json!({ "verify": [] })).expect("empty selector")
    );
}

#[test]
fn verification_selectors_must_be_strings() {
    let error = verification_ids(&json!({ "verify": ["unit", 7] }))
        .expect_err("non-string selector must fail");

    assert!(error.to_string().contains("array of strings"));
}

#[test]
fn invalid_review_gate_values_are_rejected() {
    for value in [json!("invalid"), json!(true), json!(null), json!(7)] {
        assert!(super::review_gate_policy(&json!({ "fail_on_review": value })).is_err());
    }
}

#[test]
fn valid_review_gate_values_are_accepted() {
    assert!(super::review_gate_policy(&json!({})).is_ok());
    for value in ["none", "definitely"] {
        assert!(super::review_gate_policy(&json!({ "fail_on_review": value })).is_ok());
    }
}
