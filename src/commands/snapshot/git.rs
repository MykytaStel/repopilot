use super::SnapshotError;
use super::contract::WorktreeIdentity;
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::process::Command;

pub(super) fn worktree_identity(root: &Path) -> Result<WorktreeIdentity, SnapshotError> {
    let canonical_root = fs::canonicalize(root).map_err(|source| SnapshotError::Io {
        path: root.to_path_buf(),
        source,
    })?;
    let git_dir = std::path::PathBuf::from(git_value(root, &["rev-parse", "--absolute-git-dir"])?);
    let git_dir = fs::canonicalize(&git_dir).map_err(|source| SnapshotError::Io {
        path: git_dir.clone(),
        source,
    })?;
    let git_dir_text = git_dir.to_string_lossy().to_string();
    Ok(WorktreeIdentity {
        id: hex(&Sha256::digest(git_dir_text.as_bytes())),
        root: canonical_root.to_string_lossy().to_string(),
        git_dir: git_dir_text,
    })
}

pub(super) fn ensure_state_is_gitignored(root: &Path) -> Result<(), SnapshotError> {
    let exclude = std::path::PathBuf::from(git_value(
        root,
        &["rev-parse", "--git-path", "info/exclude"],
    )?);
    let exclude = if exclude.is_absolute() {
        exclude
    } else {
        root.join(exclude)
    };
    if let Some(parent) = exclude.parent() {
        fs::create_dir_all(parent).map_err(|source| SnapshotError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let current = match fs::read_to_string(&exclude) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(source) => {
            return Err(SnapshotError::Io {
                path: exclude,
                source,
            });
        }
    };
    if current.lines().any(|line| line.trim() == "/.repopilot/") {
        return Ok(());
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&exclude)
        .map_err(|source| SnapshotError::Io {
            path: exclude.clone(),
            source,
        })?;
    if !current.is_empty() && !current.ends_with('\n') {
        file.write_all(b"\n").map_err(|source| SnapshotError::Io {
            path: exclude.clone(),
            source,
        })?;
    }
    file.write_all(b"/.repopilot/\n")
        .map_err(|source| SnapshotError::Io {
            path: exclude,
            source,
        })
}

pub(super) fn head_sha(root: &Path) -> Result<String, SnapshotError> {
    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root)
        .output()
        .map_err(|source| SnapshotError::Io {
            path: root.to_path_buf(),
            source,
        })?;
    if !output.status.success() {
        return Err(SnapshotError::NoCommits);
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub(super) fn is_dirty(root: &Path) -> Result<bool, SnapshotError> {
    let output = Command::new("git")
        .args(["status", "--porcelain", "--untracked-files=all"])
        .current_dir(root)
        .output()
        .map_err(|source| SnapshotError::Io {
            path: root.to_path_buf(),
            source,
        })?;
    if !output.status.success() {
        return Err(SnapshotError::Baseline {
            command: "git status --porcelain".to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    Ok(!output.stdout.is_empty())
}

pub(super) fn generated_session_id() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    format!(
        "cli-{}-{}-{}",
        now.as_secs(),
        now.subsec_nanos(),
        std::process::id()
    )
}

fn git_value(root: &Path, args: &[&str]) -> Result<String, SnapshotError> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|source| SnapshotError::Io {
            path: root.to_path_buf(),
            source,
        })?;
    if !output.status.success() {
        return Err(SnapshotError::Baseline {
            command: format!("git {}", args.join(" ")),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
