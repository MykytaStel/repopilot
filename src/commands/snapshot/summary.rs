use super::Snapshot;
use std::path::Path;

pub(super) fn print_summary(path: &Path, snapshot: &Snapshot, transition: &str) {
    println!("RepoPilot Snapshot");
    println!("Record: {}", path.display());
    println!("Session transition: {transition}");
    println!("Snapshot written to: {}", path.display());
    println!(
        "Client: {}",
        snapshot
            .session
            .as_ref()
            .map_or("legacy", |session| &session.client)
    );
    if let Some(baseline) = &snapshot.baseline {
        println!("Baseline: {baseline} (pinned for this worktree and session)");
    }
    if let Some(session) = &snapshot.session {
        println!("Session ID: {}", session.session_id);
        println!("Worktree: {}", session.worktree.id);
        println!("Status: {:?}", session.status);
        println!(
            "Review: {} from {}",
            session.review_boundary.kind, session.review_boundary.baseline_revision
        );
        if session.review_boundary.shared_scope {
            println!(
                "Shared scope: {}",
                session.review_boundary.attribution_limit
            );
        }
        if let Some(result) = &session.result_ref {
            println!("Result: {result}");
        }
        println!(
            "Review with: repopilot review --since-snapshot --session-id {}",
            session.session_id
        );
    }
}
