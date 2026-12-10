use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub(super) struct HookLock {
    path: PathBuf,
}

pub(super) enum LockError {
    Busy,
    Io(std::io::Error),
}

impl HookLock {
    pub fn acquire(root: &Path, session_id: &str) -> Result<Self, LockError> {
        let hash = Sha256::digest(session_id.as_bytes());
        let suffix: String = hash.iter().map(|byte| format!("{byte:02x}")).collect();
        let path = root
            .join(".repopilot/sessions")
            .join(format!("{suffix}.hook.lock"));
        for _ in 0..2 {
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut lock) => {
                    writeln!(lock, "{}", std::process::id()).map_err(LockError::Io)?;
                    return Ok(Self { path });
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                    if process_is_running(&path) {
                        return Err(LockError::Busy);
                    }
                    fs::remove_file(&path).map_err(LockError::Io)?;
                }
                Err(error) => return Err(LockError::Io(error)),
            }
        }
        Err(LockError::Busy)
    }
}

impl Drop for HookLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn process_is_running(path: &Path) -> bool {
    if fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return true;
    }
    let pid = fs::read_to_string(path)
        .ok()
        .and_then(|content| content.trim().parse::<u32>().ok());
    let Some(pid) = pid else {
        return false;
    };
    process_exists(pid)
}

#[cfg(unix)]
fn process_exists(pid: u32) -> bool {
    // Signal zero checks existence without sending a signal.
    let result = unsafe { libc::kill(pid as libc::pid_t, 0) };
    result == 0 || std::io::Error::last_os_error().kind() == ErrorKind::PermissionDenied
}

#[cfg(windows)]
fn process_exists(pid: u32) -> bool {
    let output = std::process::Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH"])
        .output();
    output.is_ok_and(|output| String::from_utf8_lossy(&output.stdout).contains(&pid.to_string()))
}

#[cfg(not(any(unix, windows)))]
fn process_exists(_pid: u32) -> bool {
    true
}
