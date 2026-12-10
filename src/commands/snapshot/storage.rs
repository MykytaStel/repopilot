use super::contract::RecoveryAction;
pub(super) use super::files::{
    read_session_records, read_snapshot_file, write_bytes_atomic, write_snapshot_file,
};
use super::{Snapshot, SnapshotError};
use repopilot::review::diff::resolve_git_root;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub(super) fn snapshot_path(repo_root: &Path) -> PathBuf {
    repo_root.join(".repopilot/snapshot.json")
}

pub(super) fn session_record_path(repo_root: &Path, session_id: &str) -> PathBuf {
    repo_root
        .join(".repopilot/sessions")
        .join(format!("{}.json", session_key(session_id)))
}

pub(super) fn write_result(
    repo_root: &Path,
    session_id: &str,
    content: &[u8],
) -> Result<String, SnapshotError> {
    let path = repo_root
        .join(".repopilot/results")
        .join(format!("{}.json", session_key(session_id)));
    serde_json::from_slice::<serde_json::Value>(content).map_err(|source| SnapshotError::Json {
        path: path.clone(),
        source,
    })?;
    write_bytes_atomic(&path, content)?;
    Ok(path
        .strip_prefix(repo_root)
        .unwrap_or(&path)
        .to_string_lossy()
        .replace('\\', "/"))
}

pub(super) fn read_result(
    repo_root: &Path,
    session_id: &str,
) -> Result<serde_json::Value, SnapshotError> {
    let path = result_path(repo_root, session_id);
    if std::fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err(SnapshotError::UnsafePath {
            path,
            reason: "session result files must not be symlinks".to_string(),
        });
    }
    let content = std::fs::read(&path).map_err(|source| SnapshotError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&content).map_err(|source| SnapshotError::Json { path, source })
}

pub(super) fn result_reference(repo_root: &Path, session_id: &str) -> String {
    result_path(repo_root, session_id)
        .strip_prefix(repo_root)
        .unwrap_or(&result_path(repo_root, session_id))
        .to_string_lossy()
        .replace('\\', "/")
}

fn result_path(repo_root: &Path, session_id: &str) -> PathBuf {
    repo_root
        .join(".repopilot/results")
        .join(format!("{}.json", session_key(session_id)))
}

pub(super) fn session_key(session_id: &str) -> String {
    hex(&Sha256::digest(session_id.as_bytes()))
}

pub(super) fn scoped_baseline_ref(worktree_id: &str, session_id: &str) -> String {
    format!(
        "refs/repopilot/sessions/{worktree_id}/{}/baseline",
        session_key(session_id)
    )
}

pub(super) fn read_snapshot(
    scan_path: &Path,
    session_id: Option<&str>,
) -> Result<Snapshot, SnapshotError> {
    let repo_root = resolve_git_root(scan_path)?;
    let path = session_id
        .map(|id| session_record_path(&repo_root, id))
        .unwrap_or_else(|| snapshot_path(&repo_root));
    let snapshot = read_snapshot_file(&path)?;
    if let Some(session_id) = session_id
        && snapshot
            .session
            .as_ref()
            .is_none_or(|session| session.session_id != session_id)
    {
        return Err(SnapshotError::RecoveryRequired {
            action: RecoveryAction::RepairSessionRecord,
            details: "the session record does not match the requested session id".to_string(),
        });
    }
    Ok(snapshot)
}

pub(super) fn write_session_snapshot(
    snapshot: &Snapshot,
    session_path: &Path,
) -> Result<(), SnapshotError> {
    write_snapshot_file(snapshot, session_path)?;
    if let Some(root) = session_path
        .ancestors()
        .find(|ancestor| ancestor.join(".git").exists())
    {
        write_snapshot_file(snapshot, &snapshot_path(root))?;
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
