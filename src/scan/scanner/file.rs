use crate::analysis::exports::extract_exports;
use crate::analysis::parse::ParsedFile;
use crate::analysis::symbols::extract_symbol_facts;
use crate::analysis::{FileContextFacts, ParsedArtifact, RoleEvidenceFact};
use crate::audits::code_quality::complexity::count_branches;
use crate::audits::context::classify_file_with_evidence;
use crate::audits::pipeline::FileAuditRegistration;
use crate::findings::types::Finding;
use crate::graph::imports::{
    extract_deferred_imports_from, extract_import_spans_from, extract_imports_from,
};
use crate::scan::config::ScanConfig;
use crate::scan::facts::{FileFacts, ScanFacts};
use crate::scan::language::detect_language;
use crate::scan::parsed_cache::{ParsedFactsCache, ParsedFactsEntry, content_hash};
use crate::scan::path_classification::is_low_signal_audit_path;
use crate::scan::workspace::{PackageRoot, path_in_executable_package};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io;
use std::path::Path;

use super::file_pipeline::analyze_file;

pub(super) struct PerFileResult {
    pub(super) file_facts: FileFacts,
    pub(super) findings: Vec<Finding>,
    pub(super) language: Option<String>,
    pub(super) artifact: Option<ParsedArtifact>,
    pub(super) import_spans: BTreeMap<String, (usize, usize)>,
    pub(super) skip_reason: SkipReason,
    pub(super) skipped_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SkipReason {
    None,
    LargeFile,
    Binary,
    LowSignal,
}

pub(super) enum LoadedFile {
    Analyzable {
        full_facts: FileFacts,
        language: Option<String>,
    },
    Skipped {
        language: Option<String>,
        reason: SkipReason,
        skipped_bytes: u64,
    },
}

pub(super) fn load_file(
    path: &Path,
    config: &ScanConfig,
    package_roots: &[PackageRoot],
) -> io::Result<LoadedFile> {
    let language = detect_language(path).map(str::to_string);

    if config.max_file_bytes > 0 {
        match fs::metadata(path) {
            Ok(metadata) => {
                let file_size = metadata.len();
                if file_size > config.max_file_bytes {
                    return Ok(LoadedFile::Skipped {
                        language,
                        reason: SkipReason::LargeFile,
                        skipped_bytes: file_size,
                    });
                }
            }
            Err(_) => {
                return Ok(LoadedFile::Skipped {
                    language,
                    reason: SkipReason::Binary,
                    skipped_bytes: 0,
                });
            }
        }
    }

    if !config.include_low_signal && is_low_signal_audit_path(path) {
        return Ok(LoadedFile::Skipped {
            language,
            reason: SkipReason::LowSignal,
            skipped_bytes: file_size(path),
        });
    }

    let Ok(content) = fs::read_to_string(path) else {
        return Ok(LoadedFile::Skipped {
            language,
            reason: SkipReason::Binary,
            skipped_bytes: file_size(path),
        });
    };

    let non_empty_lines = count_non_empty_lines(&content);
    let branch_count = count_branches(&content);
    let has_inline_tests = has_language_inline_tests(path, language.as_deref(), &content);

    // Imports are extracted later, from the shared `ParsedFile`, so a file's
    // syntax tree is produced once and reused by the per-file audits rather than
    // parsed separately here. See `process_file_inner` and `collect_file_facts`.
    let mut full_facts = FileFacts {
        path: path.to_path_buf(),
        language: language.clone(),
        non_empty_lines,
        branch_count,
        imports: Vec::new(),
        has_inline_tests,
        content: Some(content),
        in_executable_package: path_in_executable_package(path, package_roots),
        deferred_imports: Vec::new(),
        content_markers: Default::default(),
    };
    full_facts.content_markers =
        crate::audits::context::classify::helpers::content_markers(&full_facts);
    Ok(LoadedFile::Analyzable {
        full_facts,
        language,
    })
}

pub(super) fn without_content(file_facts: FileFacts) -> FileFacts {
    FileFacts {
        content: None,
        ..file_facts
    }
}

pub(super) fn empty_file_facts(path: &Path, language: Option<String>) -> FileFacts {
    FileFacts {
        path: path.to_path_buf(),
        language,
        non_empty_lines: 0,
        branch_count: 0,
        imports: Vec::new(),
        content: None,
        has_inline_tests: false,
        in_executable_package: false,
        deferred_imports: Vec::new(),
        content_markers: Default::default(),
    }
}

fn file_size(path: &Path) -> u64 {
    fs::metadata(path)
        .map(|metadata| metadata.len())
        .unwrap_or(0)
}

fn count_non_empty_lines(content: &str) -> usize {
    content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .count()
}

fn has_language_inline_tests(path: &Path, language: Option<&str>, content: &str) -> bool {
    match language {
        Some("Rust") => content.contains("#[cfg(test)]") || content.contains("#[test]"),
        Some("TypeScript")
        | Some("TypeScript React")
        | Some("JavaScript")
        | Some("JavaScript React") => {
            contains_call(content, "describe")
                || contains_call(content, "it")
                || contains_call(content, "test")
        }
        Some("Python") => content.contains("def test_") || content.contains("unittest."),
        Some("Go") => content.contains("func Test") || content.contains("func Benchmark"),
        Some("Java") | Some("Kotlin") => content.contains("@Test"),
        _ => path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.contains("_test.") || name.contains(".test.")),
    }
}

fn contains_call(content: &str, name: &str) -> bool {
    let needle = format!("{name}(");
    content.match_indices(&needle).any(|(index, _)| {
        content[..index]
            .chars()
            .next_back()
            .is_none_or(|ch| !ch.is_ascii_alphanumeric() && ch != '_' && ch != '.')
    })
}

pub(super) fn process_file(
    path: &Path,
    file_audits: &[FileAuditRegistration],
    config: &ScanConfig,
    package_roots: &[PackageRoot],
) -> io::Result<PerFileResult> {
    process_file_inner(path, file_audits, config, false, package_roots)
}

pub(super) fn process_file_with_content(
    path: &Path,
    file_audits: &[FileAuditRegistration],
    config: &ScanConfig,
    package_roots: &[PackageRoot],
) -> io::Result<PerFileResult> {
    process_file_inner(path, file_audits, config, true, package_roots)
}

fn process_file_inner(
    path: &Path,
    file_audits: &[FileAuditRegistration],
    config: &ScanConfig,
    retain_content: bool,
    package_roots: &[PackageRoot],
) -> io::Result<PerFileResult> {
    let loaded = load_file(path, config, package_roots)?;
    let LoadedFile::Analyzable {
        mut full_facts,
        language,
    } = loaded
    else {
        return Ok(skipped_result_from_loaded(path, loaded));
    };

    let context = file_context_facts(&full_facts);
    let analysis = analyze_file(&full_facts, file_audits, config);
    let findings = analysis.findings;
    let imports = analysis.imports;
    let import_spans = analysis.import_spans;
    let deferred_imports = analysis.deferred_imports;
    let guarded_optional_imports = analysis.guarded_optional_imports;
    let exports = analysis.exports;
    let javascript_symbols = analysis.javascript_symbols;
    let syntax = analysis.syntax;
    full_facts.imports = imports;
    full_facts.deferred_imports = deferred_imports;
    let artifact = ParsedArtifact::from_source(
        full_facts.path.clone(),
        full_facts.language.clone(),
        full_facts.imports.clone(),
        full_facts.deferred_imports.clone(),
        exports,
        context,
        syntax,
    )
    .with_guarded_optional_imports(guarded_optional_imports)
    .with_javascript_symbols(javascript_symbols);

    Ok(PerFileResult {
        file_facts: if retain_content {
            full_facts
        } else {
            without_content(full_facts)
        },
        findings,
        language,
        artifact: Some(artifact),
        import_spans,
        skip_reason: SkipReason::None,
        skipped_bytes: 0,
    })
}

pub(super) fn collect_file_facts(
    path: &Path,
    facts: &mut ScanFacts,
    languages: &mut HashMap<String, usize>,
    config: &ScanConfig,
    package_roots: &[PackageRoot],
) -> io::Result<()> {
    collect_file_facts_inner(path, facts, languages, config, package_roots, None)
}

pub(super) fn collect_file_facts_with_cache(
    path: &Path,
    facts: &mut ScanFacts,
    languages: &mut HashMap<String, usize>,
    config: &ScanConfig,
    package_roots: &[PackageRoot],
    parsed_cache: &mut ParsedFactsCache,
) -> io::Result<()> {
    collect_file_facts_inner(
        path,
        facts,
        languages,
        config,
        package_roots,
        Some(parsed_cache),
    )
}

fn collect_file_facts_inner(
    path: &Path,
    facts: &mut ScanFacts,
    languages: &mut HashMap<String, usize>,
    config: &ScanConfig,
    package_roots: &[PackageRoot],
    mut parsed_cache: Option<&mut ParsedFactsCache>,
) -> io::Result<()> {
    let LoadedFile::Analyzable { mut full_facts, .. } =
        load_file_or_record_skip(path, facts, config, package_roots)?
    else {
        return Ok(());
    };

    let context = file_context_facts(&full_facts);
    let content_hash = full_facts.content.as_deref().map(content_hash);
    if let Some(hash) = &content_hash {
        facts
            .parsed_content_hashes
            .insert(full_facts.path.clone(), hash.clone());
    }
    let cached = content_hash.as_deref().and_then(|hash| {
        parsed_cache
            .as_deref_mut()
            .and_then(|cache| cache.lookup(hash, full_facts.language.as_deref()))
    });

    let mut from_parsed_cache = false;
    let (
        imports,
        import_spans,
        deferred_imports,
        guarded_optional_imports,
        exports,
        javascript_symbols,
        syntax,
    ) = if let Some(entry) = cached {
        from_parsed_cache = true;
        full_facts.branch_count = entry.branch_count;
        full_facts.has_inline_tests = entry.has_inline_tests;
        (
            entry.imports,
            entry.import_spans,
            entry.deferred_imports,
            entry.guarded_optional_imports,
            entry.exports,
            entry.javascript_symbols,
            (&entry.syntax).into(),
        )
    } else {
        // No audits run on this path, so the parse view is built solely to
        // extract imports and syntax facts.
        let parsed = ParsedFile::for_facts(&full_facts);
        let lang = full_facts.language.as_deref();
        let javascript_symbols = parsed
            .tree()
            .and_then(|tree| extract_symbol_facts(parsed.content(), lang, tree));
        (
            extract_imports_from(&parsed, lang),
            extract_import_spans_from(&parsed, lang),
            extract_deferred_imports_from(&parsed, lang),
            crate::graph::imports::extract_guarded_optional_imports_from(&parsed, lang),
            extract_exports(parsed.content(), lang),
            javascript_symbols,
            parsed.syntax_summary(),
        )
    };
    full_facts.imports = imports;
    full_facts.deferred_imports = deferred_imports;
    let artifact = if from_parsed_cache {
        ParsedArtifact::from_parsed_cache_v2(
            full_facts.path.clone(),
            full_facts.language.clone(),
            full_facts.imports.clone(),
            full_facts.deferred_imports.clone(),
            exports,
            context,
            syntax,
        )
        .with_guarded_optional_imports(guarded_optional_imports)
        .with_javascript_symbols(javascript_symbols)
    } else {
        ParsedArtifact::from_source(
            full_facts.path.clone(),
            full_facts.language.clone(),
            full_facts.imports.clone(),
            full_facts.deferred_imports.clone(),
            exports,
            context,
            syntax,
        )
        .with_guarded_optional_imports(guarded_optional_imports)
        .with_javascript_symbols(javascript_symbols)
    };
    if let (Some(cache), Some(hash)) = (parsed_cache.as_mut(), content_hash) {
        cache.insert(ParsedFactsEntry::from_artifact(
            hash,
            &full_facts,
            &artifact,
            import_spans.clone(),
        ));
    }

    record_analyzed_file(facts, languages, &full_facts);
    facts
        .import_spans_by_file
        .insert(full_facts.path.clone(), import_spans);
    facts.insert_artifact(artifact);
    facts.files.push(full_facts);

    Ok(())
}

fn load_file_or_record_skip(
    path: &Path,
    facts: &mut ScanFacts,
    config: &ScanConfig,
    package_roots: &[PackageRoot],
) -> io::Result<LoadedFile> {
    let loaded = load_file(path, config, package_roots)?;
    if let LoadedFile::Skipped {
        language,
        reason,
        skipped_bytes,
    } = &loaded
    {
        record_skip(path, facts, language.clone(), *reason, *skipped_bytes);
    }
    Ok(loaded)
}

fn skipped_result_from_loaded(path: &Path, loaded: LoadedFile) -> PerFileResult {
    match loaded {
        LoadedFile::Skipped {
            language,
            reason,
            skipped_bytes,
        } => skipped_result(path, language, reason, skipped_bytes),
        LoadedFile::Analyzable { .. } => unreachable!("analyzable files are handled by caller"),
    }
}

fn record_analyzed_file(
    facts: &mut ScanFacts,
    languages: &mut HashMap<String, usize>,
    file_facts: &FileFacts,
) {
    facts.files_analyzed += 1;
    facts.non_empty_lines += file_facts.non_empty_lines;
    let language_name = file_facts
        .language
        .clone()
        .unwrap_or_else(|| "Unknown".to_string());
    *languages.entry(language_name).or_insert(0) += 1;
}

fn record_skip(
    path: &Path,
    facts: &mut ScanFacts,
    language: Option<String>,
    reason: SkipReason,
    skipped_bytes: u64,
) {
    let language_name = language.as_deref().unwrap_or("Unknown").to_string();
    *facts.language_skipped.entry(language_name).or_insert(0) += 1;
    match reason {
        SkipReason::None => {}
        SkipReason::LargeFile => track_skipped_file(facts, skipped_bytes),
        SkipReason::Binary => track_binary_file(facts, skipped_bytes),
        SkipReason::LowSignal => facts.files_skipped_low_signal += 1,
    }
    facts.files.push(empty_file_facts(path, language));
}

fn skipped_result(
    path: &Path,
    language: Option<String>,
    skip_reason: SkipReason,
    skipped_bytes: u64,
) -> PerFileResult {
    PerFileResult {
        file_facts: empty_file_facts(path, language.clone()),
        findings: Vec::new(),
        language,
        artifact: None,
        import_spans: BTreeMap::new(),
        skip_reason,
        skipped_bytes,
    }
}

fn file_context_facts(file: &FileFacts) -> FileContextFacts {
    let classified = classify_file_with_evidence(file);
    let context = classified.context;

    FileContextFacts {
        roles: context.role_ids().into_iter().map(str::to_string).collect(),
        role_evidence: classified
            .role_evidence
            .into_iter()
            .map(|evidence| RoleEvidenceFact {
                role: evidence.role.as_id().to_string(),
                source: evidence.source.as_id().to_string(),
                reason: evidence.reason.to_string(),
            })
            .collect(),
        frameworks: context
            .framework_ids()
            .into_iter()
            .map(str::to_string)
            .collect(),
        runtimes: context
            .runtime_ids()
            .into_iter()
            .map(str::to_string)
            .collect(),
        paradigms: context
            .paradigm_ids()
            .into_iter()
            .map(str::to_string)
            .collect(),
        is_test: context.is_test,
    }
}

fn track_skipped_file(facts: &mut ScanFacts, skipped_bytes: u64) {
    facts.large_files_skipped += 1;
    facts.skipped_bytes = facts.skipped_bytes.saturating_add(skipped_bytes);
}

fn track_binary_file(facts: &mut ScanFacts, skipped_bytes: u64) {
    facts.binary_files_skipped += 1;
    facts.skipped_bytes = facts.skipped_bytes.saturating_add(skipped_bytes);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_is_skipped_instead_of_aborting_scan() {
        let loaded = load_file(
            Path::new("missing-after-walk.rs"),
            &ScanConfig::default(),
            &[],
        )
        .expect("missing file should be classified as skipped");

        let LoadedFile::Skipped {
            language,
            reason,
            skipped_bytes,
        } = loaded
        else {
            panic!("missing file should not be analyzable");
        };

        assert_eq!(language.as_deref(), Some("Rust"));
        assert_eq!(reason, SkipReason::Binary);
        assert_eq!(skipped_bytes, 0);
    }
}
