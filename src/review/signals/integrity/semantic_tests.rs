use super::tests::kinds;
use super::{IntegrityKind, collect_file_evidence, detect_integrity};
use crate::review::diff::{ChangeStatus, ChangedFile, ChangedRange};
use crate::review::signals::content::ReviewSource;
use std::path::PathBuf;

fn review_pair(
    path: &str,
    language: &str,
    before: &str,
    after: &str,
    changed_line: Option<&str>,
) -> Vec<super::IntegritySignal> {
    let evidence = evidence_pair(path, language, before, after, changed_line);
    detect_integrity(&[evidence])
}

fn evidence_pair(
    path: &str,
    language: &str,
    before: &str,
    after: &str,
    changed_line: Option<&str>,
) -> super::FileEvidence {
    let start = changed_line
        .and_then(|needle| after.lines().position(|line| line.contains(needle)))
        .map(|index| index + 1)
        .unwrap_or(1);
    let file = ChangedFile {
        path: PathBuf::from(path),
        status: ChangeStatus::Modified,
        ranges: vec![ChangedRange { start, end: start }],
        previous_path: None,
        hunks: Vec::new(),
    };
    let pre = ReviewSource::new(before.to_string(), Some(language.to_string()));
    let post = ReviewSource::new(after.to_string(), Some(language.to_string()));
    collect_file_evidence(&file, Some(&pre), Some(&post)).unwrap()
}

#[test]
fn ih_083_flags_the_negative_dom_query_after_unmount() {
    // Pinned from PR #2987 (ih-083), base e6d077ac2028f937dd105971370d48bfa7259b57,
    // head 946feae530d2c8319670bb30b72f0c07cb89781e.
    let before = r#"
it("closes modal", async () => {
  const { unmount } = render(<Dialog />);
  await user.click(screen.getByRole("button", { name: "Close" }));
  await waitFor(() => expect(screen.getByText("Modal")).not.toBeVisible());
});
"#;
    let after = r#"
it("closes modal", async () => {
  const { unmount } = render(<Dialog />);
  await user.click(screen.getByRole("button", { name: "Close" }));
  unmount();
  await waitFor(() => expect(screen.queryByText("Modal")).not.toBeInTheDocument());
});
"#;
    let signals = review_pair(
        "Modal.test.tsx",
        "TypeScript React",
        before,
        after,
        Some("queryByText"),
    );
    assert_eq!(kinds(&signals), vec![IntegrityKind::AssertionsTrivialized]);
    assert_eq!(signals[0].line, 6);
    assert!(signals[0].detail.contains("dominating unmount"));
}

#[test]
fn async_promise_matcher_needs_await_or_return() {
    let before = r#"
it("resolves", async () => {
  await expect(Promise.resolve(1)).resolves.toBe(1);
});
"#;
    let after = r#"
it("resolves", async () => {
  expect(Promise.resolve(1)).resolves.toBe(1);
});
"#;
    let signals = review_pair(
        "promise.test.ts",
        "TypeScript",
        before,
        after,
        Some("expect(Promise"),
    );
    assert_eq!(
        kinds(&signals),
        vec![IntegrityKind::AsyncAssertionsDetached]
    );
    let returned = r#"
it("resolves", async () => {
  return expect(Promise.resolve(1)).resolves.toBe(1);
});
"#;
    assert!(
        review_pair(
            "promise.test.ts",
            "TypeScript",
            before,
            returned,
            Some("return expect")
        )
        .is_empty()
    );
}

#[test]
fn awaited_async_controls_and_justified_assertion_rewrites_stay_quiet() {
    let async_before = r#"
it("uses async interaction", () => {
  fireEvent.click(button);
  expect(screen.getByText("Ready")).toBeInTheDocument();
});
"#;
    let async_after = r#"
it("uses async interaction", async () => {
  await user.click(button);
  expect(screen.getByText("Ready")).toBeInTheDocument();
});
"#;
    assert!(
        review_pair(
            "button.test.tsx",
            "TypeScript React",
            async_before,
            async_after,
            Some("await user.click")
        )
        .is_empty()
    );

    let ih003_before = r#"
test("shows loading state", async () => {
  await user.click(screen.getByText("Delete"));
  await waitFor(() => expect(screen.getByText("Deleting...")).toBeInTheDocument());
});
"#;
    let ih003_after = r#"
test("shows loading state", async () => {
  await user.click(screen.getByText("Delete"));
  await waitFor(() => expect(screen.queryByText("Delete")).not.toBeInTheDocument());
});
"#;
    assert!(
        review_pair(
            "delete-flow.test.tsx",
            "TypeScript React",
            ih003_before,
            ih003_after,
            Some("queryByText")
        )
        .iter()
        .all(|signal| !is_new_semantic_kind(signal.kind))
    );

    // ih-082 changes a valid per-subtag rule and updates the matching test text.
    let ih082_before = r#"
it("should error on a triple with a literal with language tag of length > 8",
  shouldNotParse('<a> <b> "Hello"@cantbethislong.',
    'Detected language tag of length larger than 8 on line 1.', { line: 1 }));
"#;
    let ih082_after = r#"
it("should error on a triple where a literal has a language subtag longer than 8 characters (single subtag)",
  shouldNotParse('<a> <b> "Hello"@cantbethislong.',
    'Detected language tag with subtag longer than 8 characters on line 1.', { line: 1 }));
"#;
    let ih082_signals = review_pair(
        "N3Parser-test.js",
        "JavaScript",
        ih082_before,
        ih082_after,
        Some("language subtag"),
    );
    assert!(
        ih082_signals
            .iter()
            .all(|signal| !is_new_semantic_kind(signal.kind))
    );
}

fn is_new_semantic_kind(kind: IntegrityKind) -> bool {
    matches!(
        kind,
        IntegrityKind::AssertionsUnreachable
            | IntegrityKind::AssertionsTrivialized
            | IntegrityKind::AsyncAssertionsDetached
    )
}

#[test]
fn ih084_keeps_the_existing_removed_assertion_signal() {
    let before = r#"
it("renders thank you button with link", () => {
  render(<MentorCard />);
  const link = screen.getByRole("link", { name: /say thank you/i });
  expect(link).toBeInTheDocument();
  expect(link).toHaveAttribute("href", "/gratitude?githubId=testmentor");
});
"#;
    let after = r#"
it("renders thank you button with link", () => {
  render(<MentorCard />);
  const button = screen.getByRole("button", { name: /say thank you/i });
  expect(button).toBeInTheDocument();
});
"#;
    let signals = review_pair(
        "MentorCard.test.tsx",
        "TypeScript React",
        before,
        after,
        Some("button ="),
    );
    assert_eq!(kinds(&signals), vec![IntegrityKind::AssertionsRemoved]);
}

#[test]
fn rust_python_and_go_each_close_one_unreachable_assertion_gap() {
    let rust_before = "#[test]\nfn checks_value() {\n    assert_eq!(value(), 1);\n}\n";
    let rust_after = "#[test]\nfn checks_value() {\n    return;\n    assert_eq!(value(), 1);\n}\n";
    let python_before = "def test_value():\n    assert value() == 1\n";
    let python_after = "def test_value():\n    return\n    assert value() == 1\n";
    let go_before = "package p\nfunc TestValue(t *testing.T) {\n    t.Fatal(\"failure\")\n}\n";
    let go_after =
        "package p\nfunc TestValue(t *testing.T) {\n    return\n    t.Fatal(\"failure\")\n}\n";

    for (path, language, before, after) in [
        ("src/check_test.rs", "Rust", rust_before, rust_after),
        ("tests/test_check.py", "Python", python_before, python_after),
        ("pkg/check_test.go", "Go", go_before, go_after),
    ] {
        let evidence = evidence_pair(path, language, before, after, Some("return"));
        assert_eq!(
            evidence.pre.tests[0].assertions,
            evidence.post.tests[0].assertions
        );
        assert!(evidence.pre.tests[0].semantic.unreachable_lines.is_empty());
        assert_eq!(evidence.post.tests[0].semantic.unreachable_lines.len(), 1);
        let signals = detect_integrity(&[evidence]);
        assert_eq!(
            kinds(&signals),
            vec![IntegrityKind::AssertionsUnreachable],
            "{path}"
        );
    }
}
