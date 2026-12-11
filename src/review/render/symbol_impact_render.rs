use crate::output::DetailLevel;
use crate::output::render_helpers::escape_table_cell;
use crate::review::symbol_impact::{SymbolCallSite, SymbolImpact, SymbolImpactMap};

pub(super) fn render_console(output: &mut String, map: &SymbolImpactMap, detail: DetailLevel) {
    output.push_str("\nSymbol impact [informational]:\n");
    render_console_coverage(output, map);
    if map.symbols.is_empty() {
        output.push_str(
            "  No declaration changes were identified in the observed JS/TS inventory.\n",
        );
        return;
    }
    let limit = if detail == DetailLevel::Full {
        usize::MAX
    } else {
        10
    };
    for symbol in map.symbols.iter().take(limit) {
        render_console_symbol(output, symbol);
    }
    if map.symbols.len() > limit {
        output.push_str(&format!(
            "  ... {} additional symbol change(s) omitted.\n",
            map.symbols.len() - limit
        ));
    }
}

fn render_console_coverage(output: &mut String, map: &SymbolImpactMap) {
    output.push_str(&format!(
        "  Coverage: {:?}; {} of {} modules indexed; {} bytes analyzed.\n",
        map.coverage.status,
        map.coverage.modules_indexed,
        map.coverage.modules_considered,
        map.coverage.source_bytes_indexed
    ));
    for limit in &map.coverage.limits {
        output.push_str(&format!(
            "  Coverage limit: {:?}{}\n",
            limit.reason,
            limit
                .path
                .as_deref()
                .map(|path| format!(" at {path}"))
                .unwrap_or_default()
        ));
    }
}

fn render_console_symbol(output: &mut String, symbol: &SymbolImpact) {
    output.push_str(&format!(
        "  - {:?} {}{}\n",
        symbol.kind,
        symbol.name,
        symbol_location(symbol)
    ));
    render_console_calls(output, "caller before", &symbol.callers_before);
    render_console_calls(output, "caller after", &symbol.callers_after);
    render_console_calls(output, "test before", &symbol.tests_before);
    render_console_calls(output, "test after", &symbol.tests_after);
    for issue in &symbol.unresolved {
        render_console_issue(output, issue);
    }
}

fn render_console_issue(
    output: &mut String,
    issue: &crate::review::symbol_impact::SymbolResolutionIssue,
) {
    output.push_str(&format!(
        "      unresolved: {}:{} {} ({}){}\n",
        issue.path,
        issue.line,
        issue.callee,
        issue.reason,
        if issue.candidates.is_empty() {
            String::new()
        } else {
            format!(" candidates: {}", issue.candidates.join(", "))
        }
    ));
}

pub(super) fn render_markdown(output: &mut String, map: &SymbolImpactMap) {
    output.push_str("## Symbol Impact\n\n");
    output.push_str(&format!(
        "Coverage: **{:?}** — {} of {} modules indexed, {} source bytes.\n\n",
        map.coverage.status,
        map.coverage.modules_indexed,
        map.coverage.modules_considered,
        map.coverage.source_bytes_indexed
    ));
    for limit in &map.coverage.limits {
        output.push_str(&format!(
            "- Coverage limit: {:?}{}.\n",
            limit.reason,
            limit
                .path
                .as_deref()
                .map(|path| format!(" in {}", escape_table_cell(path)))
                .unwrap_or_default()
        ));
    }
    if !map.coverage.limits.is_empty() {
        output.push('\n');
    }
    if map.symbols.is_empty() {
        output.push_str(
            "No declaration changes were identified in the observed JS/TS inventory.\n\n",
        );
        return;
    }
    output
        .push_str("| Change | Symbol | Direct callers | Direct tests | Unresolved / ambiguous |\n");
    output.push_str("| --- | --- | --- | --- | --- |\n");
    for symbol in &map.symbols {
        output.push_str(&format!(
            "| {:?} | {} | {} | {} | {} |\n",
            symbol.kind,
            escape_table_cell(&format!("{}{}", symbol.name, symbol_location(symbol))),
            escape_table_cell(&format_calls(&symbol.callers_before, &symbol.callers_after)),
            escape_table_cell(&format_calls(&symbol.tests_before, &symbol.tests_after)),
            escape_table_cell(&format_issues(symbol))
        ));
    }
    output.push('\n');
}

pub(super) fn render_optional_markdown(output: &mut String, map: Option<&SymbolImpactMap>) {
    if let Some(map) = map {
        render_markdown(output, map);
    }
}

pub(super) fn render_html(map: Option<&SymbolImpactMap>) -> String {
    let Some(map) = map else { return String::new() };
    let mut body = format!(
        "<p>Coverage: <strong>{:?}</strong> — {} of {} modules indexed, {} source bytes.</p>",
        map.coverage.status,
        map.coverage.modules_indexed,
        map.coverage.modules_considered,
        map.coverage.source_bytes_indexed
    );
    if map.symbols.is_empty() {
        body.push_str(
            "<p>No declaration changes were identified in the observed JS/TS inventory.</p>",
        );
    }
    for limit in &map.coverage.limits {
        body.push_str(&format!(
            "<p>Coverage limit: {:?} {}</p>",
            limit.reason,
            escape_html(limit.path.as_deref().unwrap_or(""))
        ));
    }
    for symbol in &map.symbols {
        body.push_str(&render_html_symbol(symbol));
    }
    format!("<section class=\"panel\" id=\"symbol-impact\"><h2>Symbol Impact</h2>{body}</section>")
}

fn render_html_symbol(symbol: &SymbolImpact) -> String {
    let mut body = format!(
        "<article class=\"symbol-impact\"><strong>{:?} {}</strong><code>{}</code>{}{}</article>",
        symbol.kind,
        escape_html(&symbol.name),
        escape_html(&symbol_location(symbol)),
        render_html_calls("Callers", &symbol.callers_before, &symbol.callers_after),
        render_html_calls("Tests", &symbol.tests_before, &symbol.tests_after)
    );
    for issue in &symbol.unresolved {
        body.push_str(&render_html_issue(issue));
    }
    body
}

fn render_html_issue(issue: &crate::review::symbol_impact::SymbolResolutionIssue) -> String {
    let candidates = if issue.candidates.is_empty() {
        String::new()
    } else {
        format!("; candidates: {}", issue.candidates.join(", "))
    };
    format!(
        "<p class=\"muted\">Unresolved: {}:{} {} ({}{})</p>",
        escape_html(&issue.path),
        issue.line,
        escape_html(&issue.callee),
        escape_html(&issue.reason),
        escape_html(&candidates)
    )
}

fn render_console_calls(output: &mut String, label: &str, calls: &[SymbolCallSite]) {
    if !calls.is_empty() {
        output.push_str(&format!("      {label}: {}\n", format_sites(calls)));
    }
}

fn symbol_location(symbol: &SymbolImpact) -> String {
    match (&symbol.before, &symbol.after) {
        (Some(before), Some(after)) => format!(
            " ({}:{} → {}:{})",
            before.module.display(),
            before.line_start,
            after.module.display(),
            after.line_start
        ),
        (Some(before), None) => format!(" ({}:{})", before.module.display(), before.line_start),
        (None, Some(after)) => format!(" ({}:{})", after.module.display(), after.line_start),
        (None, None) => String::new(),
    }
}

fn format_calls(before: &[SymbolCallSite], after: &[SymbolCallSite]) -> String {
    format!(
        "before: {}; after: {}",
        format_sites(before),
        format_sites(after)
    )
}

fn format_sites(calls: &[SymbolCallSite]) -> String {
    if calls.is_empty() {
        return "—".to_string();
    }
    calls
        .iter()
        .map(|call| {
            format!(
                "{}{} at {}:{}",
                call.caller
                    .as_deref()
                    .map(|caller| format!("{caller} → "))
                    .unwrap_or_default(),
                call.callee,
                call.path,
                call.line
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn format_issues(symbol: &SymbolImpact) -> String {
    if symbol.unresolved.is_empty() {
        return "—".to_string();
    }
    symbol
        .unresolved
        .iter()
        .map(|issue| {
            format!(
                "{}:{} {} ({}){}",
                issue.path,
                issue.line,
                issue.callee,
                issue.reason,
                if issue.candidates.is_empty() {
                    String::new()
                } else {
                    format!(" candidates: {}", issue.candidates.join(", "))
                }
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn render_html_calls(label: &str, before: &[SymbolCallSite], after: &[SymbolCallSite]) -> String {
    format!(
        "<div>{label}: before: {}; after: {}</div>",
        escape_html(&format_sites(before)),
        escape_html(&format_sites(after))
    )
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
