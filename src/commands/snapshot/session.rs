use super::baseline;
use super::contract::{
    BaselineState, RecoveryAction, ReviewBoundary, SESSION_CONTRACT_VERSION, SessionContract,
    SessionStatus, WorktreeIdentity,
};
use super::git::{
    ensure_state_is_gitignored, generated_session_id, head_sha, is_dirty, worktree_identity,
};
use super::storage::write_snapshot_file;
use super::storage::{
    read_session_records, read_snapshot_file, scoped_baseline_ref, session_key,
    session_record_path, write_result, write_session_snapshot,
};
use super::summary::print_summary;
use super::validation::{ensure_identity, ensure_revision, recovery, validate_identity_part};
use super::{SNAPSHOT_SCHEMA_VERSION, Snapshot, SnapshotError};
use crate::cli::{SnapshotOptions, SnapshotTransitionArg};
use repopilot::review::diff::resolve_git_root;
use std::io::Read;
use std::path::Path;

pub(super) fn transition(options: SnapshotOptions) -> Result<(), SnapshotError> {
    if options.result_stdin && options.transition != SnapshotTransitionArg::Finish {
        return Err(recovery(
            RecoveryAction::ResumeRecordedIdentity,
            "--result-stdin is only valid with --transition finish".to_string(),
        ));
    }
    let result_json = if options.result_stdin {
        let mut content = Vec::new();
        std::io::stdin()
            .read_to_end(&mut content)
            .map_err(|source| SnapshotError::Io {
                path: Path::new("stdin").to_path_buf(),
                source,
            })?;
        Some(content)
    } else {
        None
    };
    let root = resolve_git_root(&options.path)?;
    let worktree = worktree_identity(&root)?;
    let session_id = match options.session_id {
        Some(id) => id,
        None if options.transition == SnapshotTransitionArg::Start => generated_session_id(),
        None => {
            return Err(SnapshotError::RecoveryRequired {
                action: RecoveryAction::ResumeRecordedIdentity,
                details: "resume and finish require --session-id".to_string(),
            });
        }
    };
    validate_identity_part("session id", &session_id)?;
    validate_identity_part("client", &options.client)?;
    let path = session_record_path(&root, &session_id);

    match options.transition {
        SnapshotTransitionArg::Start => {
            start(&root, &path, &worktree, &options.client, &session_id)
        }
        SnapshotTransitionArg::Resume => {
            resume(&root, &path, &worktree, &options.client, &session_id)
        }
        SnapshotTransitionArg::Finish => finish(
            &root,
            &path,
            &worktree,
            &options.client,
            &session_id,
            options.result_ref.as_deref(),
            result_json.as_deref(),
        ),
    }
}

fn start(
    root: &Path,
    path: &Path,
    worktree: &WorktreeIdentity,
    client: &str,
    session_id: &str,
) -> Result<(), SnapshotError> {
    match read_snapshot_file(path) {
        Ok(existing) => {
            ensure_identity(&existing, worktree, client, session_id)?;
            ensure_revision(root, &existing)?;
            write_session_snapshot(&existing, path)?;
            print_summary(&existing, "continued existing session");
            return Ok(());
        }
        Err(SnapshotError::Missing { .. }) => {}
        Err(error) => {
            return Err(recovery(
                RecoveryAction::RepairSessionRecord,
                format!("existing session record is unavailable: {error}"),
            ));
        }
    }

    let existing_sessions = read_session_records(root)?;
    let other_active = existing_sessions.iter().any(|snapshot| {
        snapshot.session.as_ref().is_some_and(|session| {
            session.worktree.id == worktree.id && session.status == SessionStatus::Active
        })
    });
    ensure_state_is_gitignored(root)?;
    let head = head_sha(root)?;
    let dirty = is_dirty(root)?;
    if dirty || other_active {
        mark_active_sessions_shared(root, &existing_sessions, &worktree.id)?;
    }
    let baseline_ref = scoped_baseline_ref(&worktree.id, session_id);
    let (baseline, baseline_revision) = if dirty {
        let baseline = baseline::record(root, &head, &baseline_ref, &session_key(session_id))?;
        (Some(baseline.clone()), baseline)
    } else {
        baseline::pin(root, &head, &baseline_ref)?;
        (None, head.clone())
    };
    let shared_scope = dirty || other_active;
    let attribution_limit = if shared_scope {
        "Git records shared worktree state and cannot attribute each edit to one session."
    } else {
        "Git records the worktree diff; it does not provide per-edit authorship."
    };
    let snapshot = Snapshot {
        schema_version: SNAPSHOT_SCHEMA_VERSION,
        head: head.clone(),
        dirty,
        baseline,
        created_at: repopilot::utc::now_seconds(),
        session: Some(SessionContract {
            version: SESSION_CONTRACT_VERSION,
            client: client.to_string(),
            session_id: session_id.to_string(),
            worktree: worktree.clone(),
            review_boundary: ReviewBoundary {
                kind: "since_session_start".to_string(),
                base_revision: head,
                baseline_revision,
                baseline_ref,
                shared_scope,
                attribution_limit: attribution_limit.to_string(),
            },
            baseline_state: if dirty {
                BaselineState::SharedDirtyWorktree
            } else {
                BaselineState::CleanWorktree
            },
            status: SessionStatus::Active,
            started_at: repopilot::utc::now_seconds(),
            completed_at: None,
            result_ref: None,
            last_hook_signals: Vec::new(),
            last_review_revision: None,
        }),
    };
    write_session_snapshot(&snapshot, path)?;
    print_summary(&snapshot, "started");
    Ok(())
}

fn mark_active_sessions_shared(
    root: &Path,
    snapshots: &[Snapshot],
    worktree_id: &str,
) -> Result<(), SnapshotError> {
    for snapshot in snapshots {
        let Some(session) = &snapshot.session else {
            continue;
        };
        if session.worktree.id != worktree_id || session.status != SessionStatus::Active {
            continue;
        }
        let mut shared = snapshot.clone();
        let Some(session) = shared.session.as_mut() else {
            continue;
        };
        session.review_boundary.shared_scope = true;
        session.review_boundary.attribution_limit =
            "Git records shared worktree state and cannot attribute each edit to one session."
                .to_string();
        let path = session_record_path(root, &session.session_id);
        write_snapshot_file(&shared, &path)?;
    }
    Ok(())
}

fn resume(
    root: &Path,
    path: &Path,
    worktree: &WorktreeIdentity,
    client: &str,
    session_id: &str,
) -> Result<(), SnapshotError> {
    let mut snapshot = read_for_transition(path, "resume")?;
    ensure_identity(&snapshot, worktree, client, session_id)?;
    ensure_revision(root, &snapshot)?;
    let session = session_mut(&mut snapshot)?;
    session.status = SessionStatus::Active;
    session.completed_at = None;
    session.result_ref = None;
    write_session_snapshot(&snapshot, path)?;
    print_summary(&snapshot, "resumed");
    Ok(())
}

fn finish(
    root: &Path,
    path: &Path,
    worktree: &WorktreeIdentity,
    client: &str,
    session_id: &str,
    result_ref: Option<&str>,
    result_json: Option<&[u8]>,
) -> Result<(), SnapshotError> {
    let mut snapshot = read_for_transition(path, "finish")?;
    ensure_identity(&snapshot, worktree, client, session_id)?;
    ensure_revision(root, &snapshot)?;
    if snapshot.session.as_ref().is_some_and(|session| {
        session.status == SessionStatus::Completed && result_ref.is_none() && result_json.is_none()
    }) {
        print_summary(&snapshot, "already completed");
        return Ok(());
    }
    let session = session_mut(&mut snapshot)?;
    session.status = SessionStatus::Completed;
    session.completed_at = Some(repopilot::utc::now_seconds());
    let stored_result = result_json
        .map(|content| write_result(root, session_id, content))
        .transpose()?;
    session.result_ref = Some(match (result_ref, stored_result) {
        (_, Some(reference)) => reference,
        (Some(reference), None) if !reference.trim().is_empty() => reference.to_string(),
        _ => format!("repopilot review --since-snapshot --session-id {session_id}"),
    });
    write_session_snapshot(&snapshot, path)?;
    print_summary(&snapshot, "completed");
    Ok(())
}

fn read_for_transition(path: &Path, transition: &str) -> Result<Snapshot, SnapshotError> {
    read_snapshot_file(path).map_err(|error| match error {
        SnapshotError::Missing { .. } => recovery(
            RecoveryAction::StartNewSession,
            format!("cannot {transition}: the session record is missing"),
        ),
        other => recovery(
            RecoveryAction::RepairSessionRecord,
            format!("cannot {transition}: the session record is invalid: {other}"),
        ),
    })
}

fn session_mut(snapshot: &mut Snapshot) -> Result<&mut SessionContract, SnapshotError> {
    snapshot.session.as_mut().ok_or_else(|| {
        recovery(
            RecoveryAction::RepairSessionRecord,
            "the session record is missing its session state".to_string(),
        )
    })
}
