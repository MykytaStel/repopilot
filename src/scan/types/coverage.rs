use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct LanguageSummary {
    pub name: String,
    pub files_analyzed: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub files_skipped: usize,
    /// Unknown-language files have no language support profile. Generic file
    /// checks still run, so this count may overlap `files_analyzed`.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub files_unsupported: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support_level: Option<String>,
}

fn is_zero(value: &usize) -> bool {
    *value == 0
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct WorkspacePackageCoverage {
    pub name: String,
    pub path: PathBuf,
    pub files_discovered: usize,
    pub files_analyzed: usize,
    /// Per-file skips among discovered files; `.repopilotignore` exclusions are
    /// reported separately and are not included here.
    pub files_skipped: usize,
    /// Files with unknown languages; generic file checks may still run.
    pub files_unsupported: usize,
    pub low_signal_skipped: usize,
    pub large_files_skipped: usize,
    pub binary_files_skipped: usize,
    pub max_files_skipped: usize,
    pub repopilotignore_skipped: usize,
    pub languages: Vec<LanguageSummary>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reasons: Vec<WorkspaceCoverageReason>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkspaceCoverageReason {
    pub code: String,
    pub count: usize,
    pub explanation: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub examples: Vec<PathBuf>,
}
