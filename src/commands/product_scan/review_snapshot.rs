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
        let rebase = |path: PathBuf| match path.strip_prefix(from) {
            Ok(relative) => to.join(relative),
            Err(_) => path,
        };
        let from_text = from.to_string_lossy();
        let to_text = to.to_string_lossy();
        let rebase_text = |text: &mut String| {
            if text.contains(from_text.as_ref()) {
                *text = text.replace(from_text.as_ref(), to_text.as_ref());
            }
        };

        summary.metadata.root_path = original.analysis_path().to_path_buf();
        summary.metadata.repopilotignore_path =
            summary.metadata.repopilotignore_path.take().map(&rebase);
        // The snapshot cache is removed with its checkout.
        summary.artifacts.context_graph_cache = None;
        for finding in &mut summary.artifacts.findings {
            rebase_text(&mut finding.description);
            rebase_text(&mut finding.recommendation);
            for signal in &mut finding.risk.signals {
                rebase_text(&mut signal.reason);
            }
            for evidence in &mut finding.evidence {
                evidence.path = rebase(std::mem::take(&mut evidence.path));
            }
        }
        for project in &mut summary.artifacts.framework_projects {
            project.path = rebase(std::mem::take(&mut project.path));
        }
        for diagnostic in &mut summary.artifacts.diagnostics {
            diagnostic.path = diagnostic.path.take().map(&rebase);
            rebase_text(&mut diagnostic.message);
        }
        if let Some(graph) = &mut summary.artifacts.coupling_graph {
            graph.nodes = std::mem::take(&mut graph.nodes)
                .into_iter()
                .map(&rebase)
                .collect();
            for edges in [&mut graph.edges, &mut graph.deferred_edges] {
                *edges = std::mem::take(edges)
                    .into_iter()
                    .map(|(source, targets)| {
                        (rebase(source), targets.into_iter().map(&rebase).collect())
                    })
                    .collect();
            }
        }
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
