//! Compare CFG-backed semantic test facts across a changed file.

use super::{FileEvidence, IntegrityKind, IntegritySignal, accounting::TestFacts};
use std::collections::BTreeMap;

pub(super) fn detect(files: &[FileEvidence]) -> Vec<IntegritySignal> {
    let mut signals = Vec::new();
    for file in files {
        signals.extend(detect_file(file));
    }
    signals
}

fn detect_file(file: &FileEvidence) -> Vec<IntegritySignal> {
    let before = unique_by_name(&file.pre.tests);
    let after = unique_by_name(&file.post.tests);
    let mut signals = Vec::new();
    for (name, post) in after {
        let pre = before.get(name).copied();
        append_new_lines(
            &mut signals,
            file,
            name,
            pre.map_or(0, |test| test.semantic.unreachable_lines.len()),
            &post.semantic.unreachable_lines,
            IntegrityKind::AssertionsUnreachable,
            "assertions are unreachable after a return or in a constant-dead branch",
        );
        append_new_lines(
            &mut signals,
            file,
            name,
            pre.map_or(0, |test| test.semantic.trivialized_lines.len()),
            &post.semantic.trivialized_lines,
            IntegrityKind::AssertionsTrivialized,
            "negative DOM query follows a dominating unmount and cannot observe the close behavior",
        );
        append_new_lines(
            &mut signals,
            file,
            name,
            pre.map_or(0, |test| test.semantic.detached_async_lines.len()),
            &post.semantic.detached_async_lines,
            IntegrityKind::AsyncAssertionsDetached,
            "promise matcher in an async test is missing await or return",
        );
    }
    signals
}

fn append_new_lines(
    signals: &mut Vec<IntegritySignal>,
    file: &FileEvidence,
    name: &str,
    previous: usize,
    current: &[usize],
    kind: IntegrityKind,
    detail: &str,
) {
    if current.len() <= previous {
        return;
    }
    let added = current.len() - previous;
    let line = current
        .get(previous)
        .copied()
        .unwrap_or(file.first_changed_line);
    signals.push(IntegritySignal {
        kind,
        path: file.path.clone(),
        line,
        detail: format!("\"{name}\": {added} {detail}"),
    });
}

fn unique_by_name(tests: &[TestFacts]) -> BTreeMap<&str, &TestFacts> {
    let mut grouped = BTreeMap::<&str, Vec<&TestFacts>>::new();
    for test in tests {
        grouped.entry(test.name.as_str()).or_default().push(test);
    }
    grouped
        .into_iter()
        .filter_map(|(name, tests)| (tests.len() == 1).then(|| (name, tests[0])))
        .collect()
}
