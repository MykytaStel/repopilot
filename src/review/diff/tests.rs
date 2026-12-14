use super::*;

#[test]
fn parses_git_octal_escapes_before_prefix_normalization() {
    let diff = r#"diff --git "a/src/caf\303\251 data.py" "b/src/caf\303\251 data.py""#;
    let files = parse_diff(diff);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, PathBuf::from("src/café data.py"));
}

#[test]
fn decodes_git_quoted_control_and_quote_escapes() {
    let diff = r#"diff --git "a/src/quote\"tab\tfile.py" "b/src/quote\"tab\tfile.py""#;
    let files = parse_diff(diff);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, PathBuf::from("src/quote\"tab\tfile.py"));
}

#[test]
fn keeps_hunk_lines_that_look_like_patch_headers() {
    let files = parse_diff(concat!(
        "diff --git a/notes.md b/notes.md\n",
        "--- a/notes.md\n",
        "+++ b/notes.md\n",
        "@@ -1 +1 @@\n",
        "--- previously copied text\n",
        "+++ newly copied text\n",
    ));
    assert_eq!(files[0].path, PathBuf::from("notes.md"));
    assert_eq!(
        files[0].hunks[0].removed_lines,
        ["-- previously copied text"]
    );
    assert_eq!(files[0].hunks[0].added_lines, ["++ newly copied text"]);
}

#[test]
fn repopilot_internal_paths_are_excluded_from_review_scope() {
    assert!(is_repopilot_internal_path(Path::new(
        ".repopilot/cache/repo_context.json"
    )));
    assert!(is_repopilot_internal_path(Path::new(
        r".repopilot\cache\repo_context.json"
    )));
    assert!(!is_repopilot_internal_path(Path::new("src/lib.rs")));
}

#[test]
fn parses_modified_file_added_and_removed_lines() {
    let diff = "\
diff --git a/src/app.ts b/src/app.ts
index 1111111..2222222 100644
--- a/src/app.ts
+++ b/src/app.ts
@@ -10,2 +10,3 @@ fn main()
-old one
-old two
+new one
+new two
+new three
";

    let files = parse_diff(diff);
    assert_eq!(files.len(), 1);
    let file = &files[0];
    assert_eq!(file.path, PathBuf::from("src/app.ts"));
    assert_eq!(file.status, ChangeStatus::Modified);
    // `ranges` stays the public added-line view, derived from the hunk.
    assert_eq!(file.ranges, vec![ChangedRange { start: 10, end: 12 }]);
    assert_eq!(file.hunks.len(), 1);
    let hunk = &file.hunks[0];
    assert_eq!(hunk.header.as_deref(), Some("fn main()"));
    assert_eq!(hunk.new_range, Some(ChangedRange { start: 10, end: 12 }));
    assert_eq!(hunk.added_lines, vec!["new one", "new two", "new three"]);
    assert_eq!(hunk.removed_lines, vec!["old one", "old two"]);
}

#[test]
fn parses_added_file_content() {
    let diff = "\
diff --git a/src/new.ts b/src/new.ts
new file mode 100644
index 0000000..3333333
--- /dev/null
+++ b/src/new.ts
@@ -0,0 +1,2 @@
+hello
+world
";

    let files = parse_diff(diff);
    let file = &files[0];
    assert_eq!(file.path, PathBuf::from("src/new.ts"));
    assert_eq!(file.status, ChangeStatus::Added);
    assert_eq!(file.ranges, vec![ChangedRange { start: 1, end: 2 }]);
    assert_eq!(file.hunks[0].added_lines, vec!["hello", "world"]);
    assert!(file.hunks[0].removed_lines.is_empty());
}

#[test]
fn parses_deleted_file_removed_lines_with_no_range() {
    let diff = "\
diff --git a/src/old.ts b/src/old.ts
deleted file mode 100644
index 4444444..0000000
--- a/src/old.ts
+++ /dev/null
@@ -1,3 +0,0 @@
-line a
-line b
-line c
";

    let files = parse_diff(diff);
    let file = &files[0];
    assert_eq!(file.path, PathBuf::from("src/old.ts"));
    assert_eq!(file.status, ChangeStatus::Deleted);
    // A pure-deletion hunk contributes no added-line range, just like before.
    assert!(file.ranges.is_empty());
    assert_eq!(file.hunks[0].new_range, None);
    assert_eq!(
        file.hunks[0].removed_lines,
        vec!["line a", "line b", "line c"]
    );
}

#[test]
fn captures_multiple_hunks_independently() {
    let diff = "\
diff --git a/src/multi.ts b/src/multi.ts
index 5555555..6666666 100644
--- a/src/multi.ts
+++ b/src/multi.ts
@@ -1 +1 @@
-first old
+first new
@@ -20,0 +21,2 @@
+added a
+added b
";

    let files = parse_diff(diff);
    let file = &files[0];
    assert_eq!(file.hunks.len(), 2);
    assert_eq!(
        file.ranges,
        vec![
            ChangedRange { start: 1, end: 1 },
            ChangedRange { start: 21, end: 22 },
        ]
    );
    assert_eq!(file.hunks[0].added_lines, vec!["first new"]);
    assert_eq!(file.hunks[0].removed_lines, vec!["first old"]);
    assert_eq!(file.hunks[1].added_lines, vec!["added a", "added b"]);
    assert!(file.hunks[1].removed_lines.is_empty());
}

#[test]
fn validates_git_references_correctly() {
    // Valid refs should pass
    assert!(validate_git_ref("main").is_ok());
    assert!(validate_git_ref("refs/heads/feature-branch").is_ok());
    assert!(validate_git_ref("HEAD").is_ok());
    assert!(validate_git_ref("v1.0.0").is_ok());
    assert!(validate_git_ref("a1b2c3d4").is_ok()); // commit sha

    // Refs starting with hyphen should fail
    let err = validate_git_ref("-f").unwrap_err();
    assert!(err.to_string().contains("cannot start with a hyphen"));

    let err2 = validate_git_ref("--help").unwrap_err();
    assert!(err2.to_string().contains("cannot start with a hyphen"));

    // Refs containing whitespace or control chars should fail
    let err3 = validate_git_ref("main branch").unwrap_err();
    assert!(
        err3.to_string()
            .contains("cannot contain whitespace or control characters")
    );

    let err4 = validate_git_ref("main\nbranch").unwrap_err();
    assert!(
        err4.to_string()
            .contains("cannot contain whitespace or control characters")
    );
}

#[test]
fn rejects_invalid_and_overflowing_hunk_ranges() {
    for range in [
        "1,invalid".to_string(),
        "1,2,3".to_string(),
        "0,1".to_string(),
        format!("{},2", usize::MAX),
    ] {
        let patch = format!("diff --git a/a b/a\n@@ -{range} +{range} @@\n-old\n+new\n");
        let files = parse_diff(&patch);
        assert!(files[0].ranges.is_empty(), "{range}");
        assert_eq!(files[0].hunks[0].new_range, None, "{range}");
        assert_eq!(files[0].hunks[0].old_range, None, "{range}");
    }

    let patch = format!("diff --git a/a b/a\n@@ -1 +{} @@\n+new\n", usize::MAX);
    let files = parse_diff(&patch);
    assert_eq!(
        files[0].ranges,
        vec![ChangedRange {
            start: usize::MAX,
            end: usize::MAX,
        }]
    );
}

fn git_test_command(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn review_ignores_inter_hunk_context_and_disabled_rename_detection() {
    let temp = tempfile::tempdir().expect("temporary repository");
    let root = temp.path();
    git_test_command(root, &["init", "--quiet"]);
    git_test_command(root, &["config", "user.name", "RepoPilot tests"]);
    git_test_command(root, &["config", "user.email", "repopilot@example.test"]);
    git_test_command(root, &["config", "diff.interHunkContext", "10"]);
    git_test_command(root, &["config", "diff.renames", "false"]);
    fs::write(root.join("source.txt"), "old\nkeep\nold2\n").expect("write source");
    fs::write(root.join("original.txt"), "rename me\n").expect("write original");
    git_test_command(root, &["add", "--all"]);
    git_test_command(root, &["commit", "--quiet", "-m", "base"]);
    fs::write(root.join("source.txt"), "new\nkeep\nnew2\n").expect("edit source");
    git_test_command(root, &["mv", "original.txt", "renamed.txt"]);

    let files = load_changed_files(root, DiffTarget::WorkingTree, None).expect("load diff");
    assert_eq!(files.len(), 2);
    let source = files
        .iter()
        .find(|file| file.path == Path::new("source.txt"))
        .expect("source change");
    assert_eq!(
        source.ranges,
        vec![
            ChangedRange { start: 1, end: 1 },
            ChangedRange { start: 3, end: 3 },
        ]
    );
    assert!(!source.contains_line(2));
    assert_eq!(source.hunks.len(), 2);
    let renamed = files
        .iter()
        .find(|file| file.path == Path::new("renamed.txt"))
        .expect("rename change");
    assert_eq!(renamed.status, ChangeStatus::Renamed);
    assert_eq!(
        renamed.previous_path.as_deref(),
        Some(Path::new("original.txt"))
    );
}
