use crate::analysis::ParsedArtifact;
use crate::frameworks::DetectedFramework;
use crate::frameworks::FrameworkProject;
use crate::frameworks::ReactNativeArchitectureProfile;
use crate::scan::types::LanguageSummary;
use std::borrow::Cow;
use std::collections::HashMap;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ScanFacts {
    pub root_path: PathBuf,
    pub files_discovered: usize,
    pub files_analyzed: usize,
    pub directories_count: usize,
    pub non_empty_lines: usize,
    pub large_files_skipped: usize,
    pub files_skipped_low_signal: usize,
    pub binary_files_skipped: usize,
    pub skipped_bytes: u64,
    pub languages: Vec<LanguageSummary>,
    pub language_skipped: HashMap<String, usize>,
    pub files: Vec<FileFacts>,
    pub artifacts: BTreeMap<PathBuf, ParsedArtifact>,
    /// Current content hashes keyed by file path. Repository context persists
    /// this path-to-hash link while the parsed cache owns the fact payload.
    pub parsed_content_hashes: BTreeMap<PathBuf, String>,
    /// 1-indexed source spans keyed first by file path, then import specifier.
    /// Kept outside `FileFacts` so evidence-only parser metadata does not expand
    /// the stable per-file facts contract.
    pub import_spans_by_file: BTreeMap<PathBuf, BTreeMap<String, (usize, usize)>>,
    /// Missing imports whose absence is explicitly absorbed by language-level
    /// error handling. Repository graph audits consume this bounded projection
    /// without reparsing source.
    pub guarded_optional_imports_by_file: BTreeMap<PathBuf, Vec<String>>,
    pub detected_frameworks: Vec<DetectedFramework>,
    pub framework_projects: Vec<FrameworkProject>,
    pub react_native: Option<ReactNativeArchitectureProfile>,
    pub files_skipped_by_limit: usize,
    pub files_skipped_repopilotignore: usize,
    pub repopilotignore_path: Option<PathBuf>,
    /// Files per-file framework rules report on: `None` in a full scan (every
    /// file), the changed files in a changed scan. `files` stays complete for
    /// rules that look across files.
    pub audit_paths: Option<BTreeSet<PathBuf>>,
}

pub type FactStore = ScanFacts;

impl ScanFacts {
    /// The files per-file framework rules audit (see `audit_paths`).
    pub fn audited_files(&self) -> impl Iterator<Item = &FileFacts> {
        self.files.iter().filter(|file| {
            self.audit_paths
                .as_ref()
                .is_none_or(|paths| paths.contains(&file.path))
        })
    }

    pub fn insert_artifact(&mut self, artifact: ParsedArtifact) {
        if artifact.guarded_optional_imports.is_empty() {
            self.guarded_optional_imports_by_file.remove(&artifact.path);
        } else {
            self.guarded_optional_imports_by_file.insert(
                artifact.path.clone(),
                artifact.guarded_optional_imports.clone(),
            );
        }
        self.artifacts.insert(artifact.path.clone(), artifact);
    }

    pub fn artifact(&self, path: &Path) -> Option<&ParsedArtifact> {
        self.artifacts.get(path)
    }

    pub fn artifacts(&self) -> impl Iterator<Item = &ParsedArtifact> {
        self.artifacts.values()
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FileFacts {
    pub path: PathBuf,
    pub language: Option<String>,
    pub non_empty_lines: usize,
    pub branch_count: usize,
    pub imports: Vec<String>,
    /// Imports that are full coupling edges but not module-load/runtime edges for
    /// cycle detection: Python imports present only inside a function body, plus
    /// TypeScript/JavaScript type-only imports/exports erased by the compiler. A
    /// subset of `imports`; the coupling graph keeps them as edges but cycle
    /// detection subtracts them. Empty for languages without such non-runtime edges.
    pub deferred_imports: Vec<String>,
    /// Source text while file audits are running. `None` means the file was skipped,
    /// binary/unreadable, or retained only as summary metadata after auditing.
    pub content: Option<String>,
    /// True if the file contains a `#[cfg(test)]` block (Rust inline unit tests).
    /// Computed while content is available; preserved after content is dropped.
    pub has_inline_tests: bool,
    /// True if the file lives inside a package that declares an executable
    /// entrypoint (npm `package.json#bin`, Cargo `[[bin]]`/`src/bin`). Such a
    /// package is a CLI tool, so the knowledge engine treats `process.exit` and
    /// similar host-termination calls as an intended boundary (downgraded, not a
    /// hazard). Set by a post-collection pass once workspace layout is known.
    pub in_executable_package: bool,
    /// Role evidence only the file's text gives, read while the text is
    /// loaded. Project audits run after the text is dropped, so they classify
    /// from these instead of re-reading markers they can no longer see.
    pub content_markers: ContentMarkers,
}

/// What a file's text says about its role, beyond its path.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ContentMarkers {
    /// A generated-code or vendored-bundle marker (`@generated`,
    /// `Code generated … DO NOT EDIT`, an Emscripten shim).
    #[serde(default)]
    pub generated: bool,
    /// An entry function the language's conventions recognize in the text.
    #[serde(default)]
    pub entrypoint: bool,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct FileContentProvider;

impl FileContentProvider {
    pub fn content<'a>(&self, file: &'a FileFacts) -> Option<Cow<'a, str>> {
        if let Some(content) = file.content.as_deref() {
            return Some(Cow::Borrowed(content));
        }

        fs::read_to_string(&file.path).ok().map(Cow::Owned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{FileContextFacts, SyntaxSummary};

    #[test]
    fn fact_store_indexes_artifacts_by_path() {
        let mut store = FactStore::default();
        let artifact = ParsedArtifact::from_source(
            PathBuf::from("src/lib.rs"),
            Some("Rust".to_string()),
            vec!["crate::facts".to_string()],
            Vec::new(),
            vec!["run".to_string()],
            FileContextFacts::default(),
            SyntaxSummary {
                parsed: true,
                root_kind: Some("source_file".to_string()),
                has_errors: false,
                first_error_line: None,
                named_child_count: 2,
            },
        );

        store.insert_artifact(artifact);

        let stored = store
            .artifact(Path::new("src/lib.rs"))
            .expect("artifact should be indexed");
        assert_eq!(stored.exports, vec!["run"]);
        assert_eq!(store.artifacts().count(), 1);
    }
}
