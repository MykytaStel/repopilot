use crate::cli::SnapshotOptions;
use repopilot::review::diff::GitDiffError;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fmt;
use std::path::Path;
use std::path::PathBuf;

mod baseline;
pub mod contract;
mod files;
mod git;
mod hook_session;
mod session;
mod storage;
mod summary;
mod validation;

use contract::{RecoveryAction, SessionContract};

pub(super) const SNAPSHOT_SCHEMA_VERSION: u32 = 2;

/// Versioned session state plus the legacy snapshot boundary used by review.
/// Schema 1 snapshots remain readable and have `session: None`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub schema_version: u32,
    /// The `HEAD` commit sha recorded when the snapshot was taken.
    pub head: String,
    /// Whether the working tree already had uncommitted edits at snapshot time.
    pub dirty: bool,
    /// Commit holding the exact dirty working tree at snapshot time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline: Option<String>,
    /// RFC 3339 timestamp when the snapshot was taken.
    pub created_at: String,
    /// Additive lifecycle metadata. Old snapshots deserialize with no session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<SessionContract>,
}

#[derive(Debug)]
pub enum SnapshotError {
    Git(GitDiffError),
    NoCommits,
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    UnsafePath {
        path: PathBuf,
        reason: String,
    },
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    Missing {
        path: PathBuf,
    },
    InvalidSnapshot {
        path: PathBuf,
        reason: String,
    },
    UnsupportedSchemaVersion {
        found: u32,
    },
    Baseline {
        command: String,
        stderr: String,
    },
    RecoveryRequired {
        action: RecoveryAction,
        details: String,
    },
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(error) => write!(formatter, "{error}"),
            Self::NoCommits => write!(
                formatter,
                "the repository has no commits yet; commit at least once before taking a snapshot"
            ),
            Self::Io { path, source } => {
                write!(formatter, "failed to access {}: {source}", path.display())
            }
            Self::UnsafePath { path, reason } => write!(
                formatter,
                "refusing unsafe snapshot path {}: {reason}",
                path.display()
            ),
            Self::Json { path, source } => write!(
                formatter,
                "failed to parse snapshot file {}: {source}",
                path.display()
            ),
            Self::Missing { path } => write!(
                formatter,
                "no snapshot found at {}. Start a session with `repopilot snapshot` before reviewing.",
                path.display()
            ),
            Self::InvalidSnapshot { path, reason } => write!(
                formatter,
                "invalid snapshot file {}: {reason}",
                path.display()
            ),
            Self::Baseline { command, stderr } => write!(
                formatter,
                "failed to record the working-tree baseline (`{command}`): {stderr}"
            ),
            Self::UnsupportedSchemaVersion { found } => write!(
                formatter,
                "unsupported snapshot schema version: {found}; supported versions: 1 and {SNAPSHOT_SCHEMA_VERSION}"
            ),
            Self::RecoveryRequired { action, details } => write!(
                formatter,
                "session recovery required ({}) — {details}",
                action.as_str()
            ),
        }
    }
}

impl Error for SnapshotError {}

impl From<GitDiffError> for SnapshotError {
    fn from(error: GitDiffError) -> Self {
        Self::Git(error)
    }
}

impl Snapshot {
    /// The revision `review --since-snapshot` diffs from: the recorded
    /// working tree when there is one, otherwise `HEAD`.
    pub fn review_base(&self) -> &str {
        self.baseline.as_deref().unwrap_or(&self.head)
    }
}

pub fn run(options: SnapshotOptions) -> Result<(), Box<dyn Error>> {
    session::transition(options)?;
    Ok(())
}

/// Read the most recently written snapshot (legacy behavior).
pub fn read_snapshot(scan_path: &Path) -> Result<Snapshot, SnapshotError> {
    let snapshot = storage::read_snapshot(scan_path, None)?;
    validation::validate_for_review(scan_path, &snapshot)?;
    Ok(snapshot)
}

/// Read one named session record, independent of the worktree's latest marker.
pub fn read_snapshot_for_session(
    scan_path: &Path,
    session_id: &str,
) -> Result<Snapshot, SnapshotError> {
    let snapshot =
        storage::read_snapshot(scan_path, Some(session_id)).map_err(session_read_error)?;
    validation::validate_for_review(scan_path, &snapshot)?;
    Ok(snapshot)
}

/// Retain the last hook evidence set so an unchanged stop result is acknowledged once.
pub fn record_hook_signals(
    scan_path: &Path,
    session_id: &str,
    signal_keys: &[String],
) -> Result<(), SnapshotError> {
    hook_session::record_signals(scan_path, session_id, signal_keys)
}

/// Persist a completed hook report and mark its session finished atomically.
pub fn finish_hook_review(
    scan_path: &Path,
    session_id: &str,
    result: &serde_json::Value,
    review_revision: Option<&str>,
) -> Result<String, SnapshotError> {
    hook_session::finish(scan_path, session_id, result, review_revision)
}

/// Reopen a completed session when later work changes the reviewed workspace.
pub fn resume_hook_review(scan_path: &Path, session_id: &str) -> Result<(), SnapshotError> {
    hook_session::resume(scan_path, session_id)
}

/// Read the stored hook report after a repeated stop event.
pub fn read_hook_review_result(
    scan_path: &Path,
    session_id: &str,
) -> Result<Option<serde_json::Value>, SnapshotError> {
    hook_session::read_completed_result(scan_path, session_id)
}

/// Stable result path used by the hook decision before the result is written.
pub fn hook_result_reference(scan_path: &Path, session_id: &str) -> Result<String, SnapshotError> {
    hook_session::result_reference(scan_path, session_id)
}

fn session_read_error(error: SnapshotError) -> SnapshotError {
    let action = match &error {
        SnapshotError::Missing { .. } => RecoveryAction::StartNewSession,
        SnapshotError::Json { .. }
        | SnapshotError::InvalidSnapshot { .. }
        | SnapshotError::UnsupportedSchemaVersion { .. }
        | SnapshotError::UnsafePath { .. } => RecoveryAction::RepairSessionRecord,
        _ => return error,
    };
    SnapshotError::RecoveryRequired {
        action,
        details: error.to_string(),
    }
}
