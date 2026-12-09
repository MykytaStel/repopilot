use super::contract::{RecoveryAction, SESSION_CONTRACT_VERSION, WorktreeIdentity};
use super::git::{head_sha, worktree_identity};
use super::{Snapshot, SnapshotError};
use repopilot::review::diff::resolve_git_root;
use std::path::Path;
use std::process::Command;

pub(super) fn validate_for_review(
    scan_path: &Path,
    snapshot: &Snapshot,
) -> Result<(), SnapshotError> {
    let Some(session) = &snapshot.session else {
        return Ok(());
    };
    let root = resolve_git_root(scan_path)?;
    let worktree = worktree_identity(&root)?;
    ensure_identity(snapshot, &worktree, &session.client, &session.session_id)?;
    ensure_revision(&root, snapshot)
}

pub(super) fn ensure_identity(
    snapshot: &Snapshot,
    worktree: &WorktreeIdentity,
    client: &str,
    session_id: &str,
) -> Result<(), SnapshotError> {
    let Some(session) = &snapshot.session else {
        return Err(recovery(
            RecoveryAction::StartNewSession,
            "the snapshot predates the session contract".to_string(),
        ));
    };
    if session.version != SESSION_CONTRACT_VERSION {
        return Err(recovery(
            RecoveryAction::RepairSessionRecord,
            format!("unsupported session contract version {}", session.version),
        ));
    }
    if session.worktree != *worktree {
        return Err(recovery(
            RecoveryAction::RestoreRecordedWorktree,
            "the checkout no longer matches the worktree recorded at session start".to_string(),
        ));
    }
    if session.client != client || session.session_id != session_id {
        return Err(recovery(
            RecoveryAction::ResumeRecordedIdentity,
            format!(
                "record belongs to client '{}' and session '{}'",
                session.client, session.session_id
            ),
        ));
    }
    Ok(())
}

pub(super) fn ensure_revision(root: &Path, snapshot: &Snapshot) -> Result<(), SnapshotError> {
    let Some(session) = &snapshot.session else {
        return Err(recovery(
            RecoveryAction::StartNewSession,
            "the snapshot has no session revision boundary".to_string(),
        ));
    };
    if snapshot.review_base() != session.review_boundary.baseline_revision {
        return Err(recovery(
            RecoveryAction::RepairSessionRecord,
            "snapshot and session boundary name different baseline revisions".to_string(),
        ));
    }
    let baseline = Command::new("git")
        .args([
            "rev-parse",
            "--verify",
            &session.review_boundary.baseline_ref,
        ])
        .current_dir(root)
        .output()
        .map_err(|source| SnapshotError::Io {
            path: root.to_path_buf(),
            source,
        })?;
    let pinned = String::from_utf8_lossy(&baseline.stdout).trim().to_string();
    if !baseline.status.success() || pinned != session.review_boundary.baseline_revision {
        return Err(recovery(
            RecoveryAction::StartNewSession,
            "the pinned baseline ref is missing or no longer matches this session".to_string(),
        ));
    }
    let output = Command::new("git")
        .args([
            "merge-base",
            "--is-ancestor",
            &session.review_boundary.base_revision,
            "HEAD",
        ])
        .current_dir(root)
        .output()
        .map_err(|source| SnapshotError::Io {
            path: root.to_path_buf(),
            source,
        })?;
    if output.status.success() {
        return Ok(());
    }
    Err(recovery(
        RecoveryAction::StartNewSession,
        format!(
            "HEAD moved outside the recorded session history (base {}, current {})",
            session.review_boundary.base_revision,
            head_sha(root)?
        ),
    ))
}

pub(super) fn validate_identity_part(label: &str, value: &str) -> Result<(), SnapshotError> {
    if value.trim().is_empty() || value.chars().count() > 256 || value.chars().any(char::is_control)
    {
        return Err(recovery(
            RecoveryAction::ResumeRecordedIdentity,
            format!("{label} must be 1-256 printable characters"),
        ));
    }
    Ok(())
}

pub(super) fn recovery(action: RecoveryAction, details: String) -> SnapshotError {
    SnapshotError::RecoveryRequired { action, details }
}
