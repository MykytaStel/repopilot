use super::Snapshot;

pub(super) fn print_summary(snapshot: &Snapshot, transition: &str) {
    println!("RepoPilot Snapshot");
    println!("Record: worktree-local session state");
    println!("Session transition: {transition}");
    println!("Snapshot written to: worktree-local session store");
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
        if session.result_ref.is_some() {
            println!("Result: available");
        }
        println!("Review with: repopilot review --since-snapshot --session-id <session-id>");
    }
}
