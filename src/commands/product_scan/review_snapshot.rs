use repopilot::review::ReviewInput;
use repopilot::review::diff::OwnedDiffTarget;
use repopilot::scan::{session::AnalysisSession, types::ScanSummary};
use repopilot::verification::validate_review_target;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

pub(super) struct ReviewSnapshot {
    _directory: TempDir,
    session: AnalysisSession,
}

impl ReviewSnapshot {
    pub(super) fn prepare(
        input: &ReviewInput,
        session: &AnalysisSession,
    ) -> io::Result<Option<Self>> {
        let OwnedDiffTarget::Refs { head, .. } = &input.target else {
            return Ok(None);
        };
        if validate_review_target(
            &input.repo_root,
            &input.target,
            &session.repo_config().scan.ignore,
        )
        .is_ok()
        {
            return Ok(None);
        }

        let directory = tempfile::Builder::new()
            .prefix("repopilot-review-")
            .tempdir()?;
        let root = directory.path().join("repository");
        let empty_config = directory.path().join("gitconfig");
        fs::write(&empty_config, "")?;
        run_git(
            isolated_git(&empty_config)
                .args([
                    "clone",
                    "--quiet",
                    "--shared",
                    "--no-checkout",
                    "--template=",
                    "--",
                ])
                .arg(&input.repo_root)
                .arg(&root),
            "clone repository metadata",
        )?;
        run_git(
            isolated_git(&empty_config).current_dir(&root).args([
                // Keep link blobs as text so materialization cannot make the
                // scan read targets outside the temporary checkout.
                "-c",
                "core.symlinks=false",
                "checkout",
                "--quiet",
                "--detach",
                "--no-recurse-submodules",
                head,
                "--",
            ]),
            "materialize requested head",
        )?;

        let scan_path = snapshot_path(session.analysis_path(), &input.repo_root, &root)?;
        Ok(Some(Self {
            _directory: directory,
            session: AnalysisSession::new(
                scan_path,
                session.repo_config().clone(),
                session.scan_config().clone(),
                session.visibility_profile(),
            ),
        }))
    }

    pub(super) fn session(&self) -> &AnalysisSession {
        &self.session
    }

    pub(super) fn rebase_summary(&self, summary: &mut ScanSummary, original: &AnalysisSession) {
        let from = self.session.workspace_root();
        let to = original.workspace_root();
        summary.metadata.root_path = original.analysis_path().to_path_buf();
        rebase_metadata_paths(summary, from, to);
        rebase_artifact_paths(summary, from, to);
    }
}

fn rebase_metadata_paths(summary: &mut ScanSummary, from: &Path, to: &Path) {
    summary.metadata.repopilotignore_path = summary
        .metadata
        .repopilotignore_path
        .take()
        .map(|path| rebase_path(path, from, to));
    if let Some(feedback) = &mut summary.metadata.local_feedback {
        feedback.feedback_path = feedback
            .feedback_path
            .take()
            .map(|path| rebase_path(path, from, to));
        if let Some(message) = &mut feedback.parse_error {
            rebase_text(message, from, to);
        }
    }
    if let Some(telemetry) = &mut summary.metadata.cache_telemetry {
        for file in &mut telemetry.changed_files {
            file.path = rebase_path(std::mem::take(&mut file.path), from, to);
            rebase_text(&mut file.cache_reason, from, to);
        }
    }
}

fn rebase_artifact_paths(summary: &mut ScanSummary, from: &Path, to: &Path) {
    for finding in &mut summary.artifacts.findings {
        rebase_text(&mut finding.description, from, to);
        rebase_text(&mut finding.recommendation, from, to);
        for signal in &mut finding.risk.signals {
            rebase_text(&mut signal.reason, from, to);
        }
        for evidence in &mut finding.evidence {
            evidence.path = rebase_path(std::mem::take(&mut evidence.path), from, to);
        }
    }
    for project in &mut summary.artifacts.framework_projects {
        project.path = rebase_path(std::mem::take(&mut project.path), from, to);
    }
    for diagnostic in &mut summary.artifacts.diagnostics {
        diagnostic.path = diagnostic
            .path
            .take()
            .map(|path| rebase_path(path, from, to));
        rebase_text(&mut diagnostic.message, from, to);
    }
    // The snapshot cache is removed with its checkout.
    summary.artifacts.context_graph_cache = None;
    rebase_context_graph(summary, from, to);
    rebase_coupling_graph(summary, from, to);
}

fn rebase_context_graph(summary: &mut ScanSummary, from: &Path, to: &Path) {
    let Some(graph) = &mut summary.artifacts.context_graph_summary else {
        return;
    };
    repopilot::graph::context::refresh_risky_clusters(graph, &summary.artifacts.findings);
    for file in graph.top_hubs.iter_mut().chain(&mut graph.top_dependencies) {
        file.path = rebase_path(std::mem::take(&mut file.path), from, to);
    }
    graph.cycles = std::mem::take(&mut graph.cycles)
        .into_iter()
        .map(|cycle| {
            cycle
                .into_iter()
                .map(|path| rebase_path(path, from, to))
                .collect()
        })
        .collect();
    graph.changed_blast_radius = std::mem::take(&mut graph.changed_blast_radius)
        .into_iter()
        .map(|path| rebase_path(path, from, to))
        .collect();
}

fn rebase_coupling_graph(summary: &mut ScanSummary, from: &Path, to: &Path) {
    let Some(graph) = &mut summary.artifacts.coupling_graph else {
        return;
    };
    graph.nodes = std::mem::take(&mut graph.nodes)
        .into_iter()
        .map(|path| rebase_path(path, from, to))
        .collect();
    for edges in [&mut graph.edges, &mut graph.deferred_edges] {
        *edges = std::mem::take(edges)
            .into_iter()
            .map(|(source, targets)| {
                let source = rebase_path(source, from, to);
                let targets = targets
                    .into_iter()
                    .map(|path| rebase_path(path, from, to))
                    .collect();
                (source, targets)
            })
            .collect();
    }
}

fn rebase_path(path: PathBuf, from: &Path, to: &Path) -> PathBuf {
    match path.strip_prefix(from) {
        Ok(relative) => to.join(relative),
        Err(_) => path,
    }
}

fn rebase_text(text: &mut String, from: &Path, to: &Path) {
    let from = from.to_string_lossy();
    if text.contains(from.as_ref()) {
        *text = text.replace(from.as_ref(), &to.to_string_lossy());
    }
}

fn isolated_git(empty_config: &Path) -> Command {
    let mut command = Command::new("git");
    command
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", empty_config)
        .env("GIT_ATTR_NOSYSTEM", "1")
        .env_remove("GIT_CONFIG_COUNT")
        .env_remove("GIT_CONFIG_PARAMETERS")
        .env_remove("GIT_DIR")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE");
    command
}

fn run_git(command: &mut Command, action: &str) -> io::Result<()> {
    let output = command.output()?;
    if output.status.success() {
        return Ok(());
    }
    Err(io::Error::other(format!(
        "could not {action} for review: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    )))
}

fn snapshot_path(path: &Path, original: &Path, snapshot: &Path) -> io::Result<PathBuf> {
    let absolute = path.canonicalize()?;
    let relative = absolute
        .strip_prefix(original)
        .map_err(|_| io::Error::other("review path is outside its repository"))?;
    let snapshot = snapshot.canonicalize()?;
    let candidate = snapshot.join(relative);
    let resolved = candidate.canonicalize().map_err(|error| {
        io::Error::other(format!(
            "review path {} is unavailable at the requested head: {error}",
            relative.display()
        ))
    })?;
    if !resolved.starts_with(&snapshot) {
        return Err(io::Error::other(
            "review path resolves outside the selected commit",
        ));
    }
    Ok(resolved)
}
