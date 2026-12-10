use super::{FlowCoverage, MAX_CFG_NESTING, SemanticIr, SemanticOperationKind};

#[test]
fn js_cfg_records_assignments_calls_branches_and_returns() {
    let source = r#"
function calculate(input) {
  const result = normalize(input);
  if (input) {
    return save(result);
  } else {
    return fallback();
  }
}
"#;
    let ir = SemanticIr::from_source(source, "JavaScript").unwrap();
    assert_eq!(ir.schema_version, 1);
    assert_eq!(ir.coverage, FlowCoverage::Complete);
    let flow = ir
        .functions
        .iter()
        .find(|flow| flow.name.as_deref() == Some("calculate"))
        .unwrap();
    assert!(
        flow.blocks
            .iter()
            .flat_map(|block| &block.operations)
            .any(|op| { matches!(op.kind, SemanticOperationKind::Assignment { .. }) })
    );
    assert!(
        flow.blocks
            .iter()
            .flat_map(|block| &block.operations)
            .any(|op| {
                matches!(&op.kind, SemanticOperationKind::Call { callee } if callee == "normalize")
            })
    );
    assert!(
        flow.blocks
            .iter()
            .flat_map(|block| &block.operations)
            .any(|op| { matches!(op.kind, SemanticOperationKind::Branch { .. }) })
    );
    assert_eq!(
        flow.blocks
            .iter()
            .flat_map(|block| &block.operations)
            .filter(|op| matches!(op.kind, SemanticOperationKind::Return { .. }))
            .count(),
        2
    );
    assert!(flow.blocks.iter().any(|block| block.successors.len() == 2));
}

#[test]
fn unreachable_after_return_and_constant_branch_is_not_inferred_as_reachable() {
    let source = r#"
#[test]
fn check() {
    if false {
        assert!(flag);
    }
    return;
    assert_eq!(1, 1);
}
"#;
    let ir = SemanticIr::from_source(source, "Rust").unwrap();
    let flow = ir
        .functions
        .iter()
        .find(|flow| flow.name.as_deref() == Some("check"))
        .unwrap();
    let hidden_assertion = source.find("assert!(flag)").unwrap();
    let after_return = source.find("assert_eq!").unwrap();
    assert_eq!(flow.reachable_at(hidden_assertion), Some(false));
    assert_eq!(flow.reachable_at(after_return), Some(false));
}

#[test]
fn unresolved_control_flow_disables_reachability_claims() {
    let source = "fn check() { loop { assert!(true); } assert!(false); }";
    let ir = SemanticIr::from_source(source, "Rust").unwrap();
    let flow = &ir.functions[0];
    assert_eq!(flow.coverage, FlowCoverage::Partial);
    assert_eq!(
        flow.reachable_at(source.find("assert!(false)").unwrap()),
        None
    );
    assert_eq!(ir.unsupported.len(), 1);
}

#[test]
fn deeply_nested_blocks_fail_closed_at_the_nesting_budget() {
    let depth = MAX_CFG_NESTING + 1;
    let source = format!(
        "function f() {{ {} expect(true).toBe(false); {} }}",
        "{".repeat(depth),
        "}".repeat(depth)
    );
    let ir = SemanticIr::from_source(&source, "JavaScript").unwrap();
    let flow = &ir.functions[0];
    assert_eq!(flow.coverage, FlowCoverage::Partial);
    assert_eq!(flow.reachable_at(source.find("expect").unwrap()), None);
}

#[test]
fn python_and_go_return_blocks_cut_off_following_assertions() {
    let python = "def test_value():\n    return\n    assert False\n";
    let python_ir = SemanticIr::from_source(python, "Python").unwrap();
    let python_flow = &python_ir.functions[0];
    assert_eq!(
        python_flow.reachable_at(python.find("assert False").unwrap()),
        Some(false)
    );

    let go = "package p\nfunc TestValue(t *testing.T) {\n return\n t.Fatal(\"failure\")\n}\n";
    let go_ir = SemanticIr::from_source(go, "Go").unwrap();
    let go_flow = &go_ir.functions[0];
    assert_eq!(
        go_flow.reachable_at(go.find("t.Fatal").unwrap()),
        Some(false)
    );
}

#[test]
fn each_pilot_language_records_assignments_calls_branches_and_returns() {
    let examples = [
        (
            "JavaScript",
            "function f(flag) { const value = load(); if (flag) { return save(value); } return fallback(); }",
        ),
        (
            "Python",
            "def f(flag):\n    value = load()\n    if flag:\n        return save(value)\n    return fallback()\n",
        ),
        (
            "Go",
            "package p\nfunc f(flag bool) int {\n value := load()\n if flag { return save(value) }\n return fallback()\n}\n",
        ),
        (
            "Rust",
            "fn f(flag: bool) -> i32 {\n let value = load();\n if flag { return save(value); }\n return fallback();\n}\n",
        ),
    ];
    for (language, source) in examples {
        let ir = SemanticIr::from_source(source, language).unwrap();
        let flow = &ir.functions[0];
        let operations = flow.blocks.iter().flat_map(|block| &block.operations);
        let operations: Vec<_> = operations.map(|operation| &operation.kind).collect();
        assert!(
            operations
                .iter()
                .any(|kind| matches!(kind, SemanticOperationKind::Assignment { .. })),
            "{language}"
        );
        assert!(
            operations
                .iter()
                .any(|kind| matches!(kind, SemanticOperationKind::Call { .. })),
            "{language}"
        );
        assert!(
            operations
                .iter()
                .any(|kind| matches!(kind, SemanticOperationKind::Branch { .. })),
            "{language}"
        );
        assert!(
            operations
                .iter()
                .any(|kind| matches!(kind, SemanticOperationKind::Return { .. })),
            "{language}"
        );
    }
}

#[test]
fn literal_boolean_conditions_prune_only_the_proven_branch() {
    let examples = [
        (
            "JavaScript",
            "function f() { if (false) { disabled(); } active(); }",
            "disabled",
        ),
        (
            "Python",
            "def f():\n    if False:\n        disabled()\n    active()\n",
            "disabled",
        ),
        (
            "Go",
            "package p\nfunc f() {\n if false { disabled() }\n active()\n}\n",
            "disabled",
        ),
        (
            "Rust",
            "fn f() {\n if false { disabled(); }\n active();\n}\n",
            "disabled",
        ),
    ];
    for (language, source, dead_call) in examples {
        let ir = SemanticIr::from_source(source, language).unwrap();
        assert_eq!(
            ir.functions[0].reachable_at(source.find(dead_call).unwrap()),
            Some(false),
            "{language}"
        );
    }
}

#[test]
fn assigned_boolean_conditions_are_not_pruned_without_binding_proof() {
    let source = "function f() { const enabled = false; if (enabled) { possible(); } }";
    let ir = SemanticIr::from_source(source, "JavaScript").unwrap();
    assert_eq!(
        ir.functions[0].reachable_at(source.find("possible").unwrap()),
        Some(true)
    );
}

#[test]
fn dominating_call_requires_a_supported_deterministic_path() {
    let source = r#"
function closes() {
  unmount();
  waitFor(() => expect(screen.queryByText("gone")).not.toBeInTheDocument());
}
function maybeCloses(flag) {
  if (flag) unmount();
  waitFor(() => expect(screen.queryByText("gone")).not.toBeInTheDocument());
}
function memberCloses() {
  renderer.unmount();
  waitFor(() => expect(screen.queryByText("gone")).not.toBeInTheDocument());
}
"#;
    let ir = SemanticIr::from_source(source, "TypeScript").unwrap();
    let wait = source.find("waitFor").unwrap();
    let closes = ir
        .functions
        .iter()
        .find(|flow| flow.name.as_deref() == Some("closes"))
        .unwrap();
    let maybe = ir
        .functions
        .iter()
        .find(|flow| flow.name.as_deref() == Some("maybeCloses"))
        .unwrap();
    assert!(closes.call_dominates("unmount", wait));
    assert!(!maybe.call_dominates("unmount", wait));
    let member_wait = source[source.find("function memberCloses").unwrap()..]
        .find("waitFor")
        .map(|offset| offset + source.find("function memberCloses").unwrap())
        .unwrap();
    let member = ir
        .functions
        .iter()
        .find(|flow| flow.name.as_deref() == Some("memberCloses"))
        .unwrap();
    assert!(!member.call_dominates("unmount", member_wait));
}

#[test]
fn serialization_is_stable_and_keeps_source_ranges() {
    let source = "function f() { const x = call(); return x; }";
    let first = SemanticIr::from_source(source, "JavaScript").unwrap();
    let second = SemanticIr::from_source(source, "JavaScript").unwrap();
    assert_eq!(
        serde_json::to_vec(&first).unwrap(),
        serde_json::to_vec(&second).unwrap()
    );
}
