use super::contract::{RecoveryAction, SessionStatus};
use super::storage::{
    read_result, result_reference as stored_result_reference, session_record_path, write_result,
    write_session_snapshot,
};
use super::{Snapshot, SnapshotError, read_snapshot_for_session};
use repopilot::review::diff::resolve_git_root;
use std::path::{Path, PathBuf};

pub(super) fn record_signals(
    scan_path: &Path,
    session_id: &str,
    signal_keys: &[String],
) -> Result<(), SnapshotError> {
    let (path, mut snapshot) = session_record(scan_path, session_id)?;
    let session = active_session_mut(&mut snapshot)?;
    session.last_hook_signals = signal_keys.to_vec();
    write_session_snapshot(&snapshot, &path)
}

pub(super) fn finish(
    scan_path: &Path,
    session_id: &str,
    result: &serde_json::Value,
    review_revision: Option<&str>,
) -> Result<String, SnapshotError> {
    let (path, mut snapshot) = session_record(scan_path, session_id)?;
    let session = active_session_mut(&mut snapshot)?;
    let reference = write_result(
        &path_root(&path)?,
        session_id,
        &serde_json::to_vec(result).map_err(|source| SnapshotError::Json {
            path: path.clone(),
            source,
        })?,
    )?;
    session.status = SessionStatus::Completed;
    session.completed_at = Some(repopilot::utc::now_seconds());
    session.result_ref = Some(reference.clone());
    session.last_review_revision = review_revision.map(str::to_string);
    write_session_snapshot(&snapshot, &path)?;
    Ok(reference)
}

pub(super) fn resume(scan_path: &Path, session_id: &str) -> Result<(), SnapshotError> {
    let (path, mut snapshot) = session_record(scan_path, session_id)?;
    let session = snapshot.session.as_mut().expect("validated session record");
    session.status = SessionStatus::Active;
    session.completed_at = None;
    session.result_ref = None;
    write_session_snapshot(&snapshot, &path)
}

pub(super) fn read_completed_result(
    scan_path: &Path,
    session_id: &str,
) -> Result<Option<serde_json::Value>, SnapshotError> {
    let (_, snapshot) = session_record(scan_path, session_id)?;
    let session = snapshot.session.as_ref().expect("validated session record");
    if session.status != SessionStatus::Completed {
        return Ok(None);
    }
    read_result(
        &path_root(&session_record_path(
            &resolve_git_root(scan_path)?,
            session_id,
        ))?,
        session_id,
    )
    .map(Some)
}

pub(super) fn result_reference(
    scan_path: &Path,
    session_id: &str,
) -> Result<String, SnapshotError> {
    let root = resolve_git_root(scan_path)?;
    Ok(stored_result_reference(&root, session_id))
}

fn session_record(
    scan_path: &Path,
    session_id: &str,
) -> Result<(PathBuf, Snapshot), SnapshotError> {
    let root = resolve_git_root(scan_path)?;
    let snapshot = read_snapshot_for_session(scan_path, session_id)?;
    Ok((session_record_path(&root, session_id), snapshot))
}

fn active_session_mut(
    snapshot: &mut Snapshot,
) -> Result<&mut super::contract::SessionContract, SnapshotError> {
    let session = snapshot.session.as_mut().expect("validated session record");
    if session.status == SessionStatus::Completed {
        return Err(SnapshotError::RecoveryRequired {
            action: RecoveryAction::ResumeRecordedIdentity,
            details: "the session is already completed".to_string(),
        });
    }
    Ok(session)
}

fn path_root(session_path: &Path) -> Result<PathBuf, SnapshotError> {
    session_path
        .ancestors()
        .find(|ancestor| ancestor.join(".git").exists())
        .map(Path::to_path_buf)
        .ok_or_else(|| SnapshotError::InvalidSnapshot {
            path: session_path.to_path_buf(),
            reason: "the session record is outside a Git worktree".to_string(),
        })
}
