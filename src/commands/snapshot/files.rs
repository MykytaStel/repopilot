use super::contract::RecoveryAction;
use super::{SNAPSHOT_SCHEMA_VERSION, Snapshot, SnapshotError};
use std::fs;
use std::io::Write;
use std::path::Path;

pub(super) fn read_snapshot_file(path: &Path) -> Result<Snapshot, SnapshotError> {
    if let Some(parent) = path.parent() {
        reject_symlinked_state_dir(parent)?;
    }
    if fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err(SnapshotError::UnsafePath {
            path: path.to_path_buf(),
            reason: "the snapshot file must not be a symlink".to_string(),
        });
    }
    if !path.exists() {
        return Err(SnapshotError::Missing {
            path: path.to_path_buf(),
        });
    }
    let content = fs::read_to_string(path).map_err(|source| SnapshotError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let snapshot: Snapshot =
        serde_json::from_str(&content).map_err(|source| SnapshotError::Json {
            path: path.to_path_buf(),
            source,
        })?;
    validate_snapshot(&snapshot, path)?;
    Ok(snapshot)
}

pub(super) fn write_snapshot_file(snapshot: &Snapshot, path: &Path) -> Result<(), SnapshotError> {
    let content = serde_json::to_vec_pretty(snapshot).map_err(|source| SnapshotError::Json {
        path: path.to_path_buf(),
        source,
    })?;
    write_bytes_atomic(path, &content)
}

pub(super) fn write_bytes_atomic(path: &Path, content: &[u8]) -> Result<(), SnapshotError> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    ensure_state_dir(parent)?;
    if fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err(SnapshotError::UnsafePath {
            path: path.to_path_buf(),
            reason: "session state files must not be symlinks".to_string(),
        });
    }
    let mut temporary = tempfile::Builder::new()
        .prefix(".snapshot-")
        .tempfile_in(parent)
        .map_err(|source| SnapshotError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    temporary
        .write_all(content)
        .and_then(|()| temporary.as_file().sync_all())
        .map_err(|source| SnapshotError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    temporary.persist(path).map_err(|error| SnapshotError::Io {
        path: path.to_path_buf(),
        source: error.error,
    })?;
    Ok(())
}

pub(super) fn read_session_records(repo_root: &Path) -> Result<Vec<Snapshot>, SnapshotError> {
    let directory = repo_root.join(".repopilot/sessions");
    reject_symlinked_state_dir(&directory)?;
    let entries = match fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => {
            return Err(SnapshotError::Io {
                path: directory,
                source,
            });
        }
    };
    let mut snapshots = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| SnapshotError::Io {
            path: directory.clone(),
            source,
        })?;
        let path = entry.path();
        if !path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            continue;
        }
        snapshots.push(read_snapshot_file(&path).map_err(|error| {
            SnapshotError::RecoveryRequired {
                action: RecoveryAction::RepairSessionRecord,
                details: format!("cannot read {}: {error}", path.display()),
            }
        })?);
    }
    Ok(snapshots)
}

fn ensure_state_dir(directory: &Path) -> Result<(), SnapshotError> {
    let state = directory
        .ancestors()
        .find(|ancestor| {
            ancestor
                .file_name()
                .is_some_and(|name| name == ".repopilot")
        })
        .ok_or_else(|| SnapshotError::UnsafePath {
            path: directory.to_path_buf(),
            reason: "snapshot state must be stored under .repopilot".to_string(),
        })?;
    let mut ancestors: Vec<_> = directory
        .ancestors()
        .take_while(|ancestor| *ancestor != state.parent().unwrap_or(state))
        .collect();
    ancestors.reverse();
    for ancestor in ancestors {
        match fs::symlink_metadata(ancestor) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(SnapshotError::UnsafePath {
                    path: ancestor.to_path_buf(),
                    reason: "session state directories must not be symlinks".to_string(),
                });
            }
            Ok(metadata) if !metadata.is_dir() => {
                return Err(SnapshotError::UnsafePath {
                    path: ancestor.to_path_buf(),
                    reason: "session state parent is not a directory".to_string(),
                });
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir(ancestor).map_err(|source| SnapshotError::Io {
                    path: ancestor.to_path_buf(),
                    source,
                })?;
            }
            Err(source) => {
                return Err(SnapshotError::Io {
                    path: ancestor.to_path_buf(),
                    source,
                });
            }
        }
    }
    Ok(())
}

fn reject_symlinked_state_dir(directory: &Path) -> Result<(), SnapshotError> {
    let state = directory.ancestors().find(|ancestor| {
        ancestor
            .file_name()
            .is_some_and(|name| name == ".repopilot")
    });
    if let Some(state) = state
        && fs::symlink_metadata(state).is_ok_and(|metadata| metadata.file_type().is_symlink())
    {
        return Err(SnapshotError::UnsafePath {
            path: state.to_path_buf(),
            reason: "the .repopilot directory must not be a symlink".to_string(),
        });
    }
    let mut cursor = directory.to_path_buf();
    while cursor.file_name().is_some_and(|name| name != ".repopilot") {
        if fs::symlink_metadata(&cursor).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
            return Err(SnapshotError::UnsafePath {
                path: cursor.clone(),
                reason: "session state directories must not be symlinks".to_string(),
            });
        }
        if !cursor.pop() {
            break;
        }
    }
    Ok(())
}

fn validate_snapshot(snapshot: &Snapshot, path: &Path) -> Result<(), SnapshotError> {
    if !matches!(snapshot.schema_version, 1 | SNAPSHOT_SCHEMA_VERSION) {
        return Err(SnapshotError::UnsupportedSchemaVersion {
            found: snapshot.schema_version,
        });
    }
    if snapshot.head.trim().is_empty() {
        return invalid(path, "missing required field head");
    }
    if snapshot.created_at.trim().is_empty() {
        return invalid(path, "missing required field created_at");
    }
    if snapshot.schema_version == SNAPSHOT_SCHEMA_VERSION && snapshot.session.is_none() {
        return invalid(path, "missing required field session");
    }
    if let Some(session) = &snapshot.session
        && session.version != super::contract::SESSION_CONTRACT_VERSION
    {
        return invalid(path, "unsupported session contract version");
    }
    Ok(())
}

fn invalid(path: &Path, reason: &str) -> Result<(), SnapshotError> {
    Err(SnapshotError::InvalidSnapshot {
        path: path.to_path_buf(),
        reason: reason.to_string(),
    })
}
