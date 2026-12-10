use repopilot::output::{DetailLevel, FindingRenderLimit, OutputFormat};
use repopilot::review::diff::{ChangeStatus, ChangedFile};
use repopilot::review::model::ReviewReport;
use repopilot::review::render::{ReviewRenderOptions, render_with_options};
use repopilot::scan::types::{ScanMetadata, ScanMetrics, ScanMode, ScanSummary};
use std::path::PathBuf;

#[test]
fn findings_detail_bounds_changed_files_and_summarizes_areas() {
    let report = report_with_changed_files();

    let output = render_console(&report, DetailLevel::Findings);

    assert!(output.contains("Changed areas:\n"));
    assert!(output.contains("Decision: PASS (not verified)"));
    assert!(output.contains("  docs: 2\n"));
    assert!(output.contains("  root: 1\n"));
    assert!(output.contains("  src: 8\n"));
    assert!(output.contains("  tests: 3\n"));
    assert!(output.contains("  tools: 1\n"));
    assert!(output.contains("Modified src/file-0.rs"));
    assert!(output.contains("Modified docs/page-0.md"));
    assert!(!output.contains("Modified docs/page-1.md"));
    assert!(output.contains("... 3 more changed file(s); rerun with --detail full"));
    assert!(output.contains("Details:\n"));
    assert!(!output.contains("\nNext:\n"));
    assert!(output.contains("Rerun with --detail full"));
    assert_eq!(
        output.matches("In-diff findings: 0").count(),
        1,
        "In-diff findings: 0 must not be duplicated in console output:\n{output}"
    );
}

#[test]
fn full_detail_keeps_every_changed_file_and_summary_keeps_none() {
    let report = report_with_changed_files();

    let full = render_console(&report, DetailLevel::Full);
    let summary = render_console(&report, DetailLevel::Summary);

    assert!(full.contains("Modified tools/check.rs"));
    assert!(full.contains("Modified docs/page-1.md"));
    assert!(!full.contains("more changed file(s)"));
    assert!(!full.contains("Details:\n"));
    assert!(!summary.contains("\nChanged files:\n"));
    assert!(!summary.contains("Changed areas:\n"));
    assert!(!summary.contains("Details:\n"));
}

#[test]
fn machine_and_markdown_inventories_remain_complete() {
    let report = report_with_changed_files();
    let options = options(DetailLevel::Findings);

    let json = render_with_options(&report, OutputFormat::Json, None, None, options)
        .expect("JSON review should render");
    let markdown = render_with_options(&report, OutputFormat::Markdown, None, None, options)
        .expect("Markdown review should render");
    let value: serde_json::Value = serde_json::from_str(&json).expect("valid JSON review");

    assert_eq!(value["changed_files"].as_array().map(Vec::len), Some(15));
    assert!(markdown.contains("`docs/page-1.md`"));
}

#[test]
fn empty_review_omits_redundant_changed_areas_and_detail_hint() {
    let mut report = report_with_changed_files();
    report.changed_files.clear();

    let output = render_console(&report, DetailLevel::Findings);

    assert!(output.contains("Changed files: 0"));
    assert!(!output.contains("Changed areas:\n"));
    assert!(!output.contains("No changed files found"));
    assert!(!output.contains("Rerun with --detail full"));
}

#[test]
fn default_console_shows_inline_blast_radius_preview_when_dependents_exist() {
    let mut report = report_with_changed_files();
    report.blast_radius = vec![
        PathBuf::from("src/app.rs"),
        PathBuf::from("src/cli.rs"),
        PathBuf::from("src/main.rs"),
        PathBuf::from("src/server.rs"),
    ];

    let output = render_console(&report, DetailLevel::Findings);

    assert!(
        output.contains(
            "Blast radius: 4 dependent file(s) (src/app.rs, src/cli.rs, src/main.rs, +1 more; --detail full for routes)"
        ),
        "{output}"
    );
}

fn render_console(report: &ReviewReport, detail: DetailLevel) -> String {
    render_with_options(report, OutputFormat::Console, None, None, options(detail))
        .expect("console review should render")
}

fn options(detail: DetailLevel) -> ReviewRenderOptions {
    ReviewRenderOptions {
        detail,
        findings_limit: FindingRenderLimit::Default,
    }
}

fn report_with_changed_files() -> ReviewReport {
    let paths = (0..8)
        .map(|index| format!("src/file-{index}.rs"))
        .chain((0..3).map(|index| format!("tests/test-{index}.rs")))
        .chain((0..2).map(|index| format!("docs/page-{index}.md")))
        .chain(["README.md".to_string(), "tools/check.rs".to_string()]);

    ReviewReport {
        analysis_revision: None,
        revisions: Default::default(),
        summary: ScanSummary {
            metadata: ScanMetadata {
                root_path: PathBuf::from("."),
                mode: ScanMode::Changed,
                ..Default::default()
            },
            metrics: ScanMetrics {
                files_discovered: 15,
                files_analyzed: 15,
                ..Default::default()
            },
            ..Default::default()
        },
        repo_root: PathBuf::from("."),
        baseline_path: None,
        changed_files: paths
            .map(|path| ChangedFile {
                path: PathBuf::from(path),
                status: ChangeStatus::Modified,
                ranges: Vec::new(),
                previous_path: None,
                hunks: Vec::new(),
            })
            .collect(),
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
