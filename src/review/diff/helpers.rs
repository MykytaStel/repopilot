const PATCH_ARGS: &[&str] = &[
    "diff",
    "--unified=0",
    "--inter-hunk-context=0",
    "--no-relative",
    "--find-renames=50%",
    "--output-indicator-new=+",
    "--output-indicator-old=-",
    "--output-indicator-context= ",
    "--no-ext-diff",
    "--no-textconv",
    "--no-color",
    "--src-prefix=a/",
    "--dst-prefix=b/",
];

fn git_diff_against_head(repo_root: &Path, pathspec: Option<&str>) -> Result<String, GitDiffError> {
    let mut args = PATCH_ARGS.to_vec();
    args.extend(["HEAD", "--"]);
    if let Some(pathspec) = pathspec {
        args.push(pathspec);
    }

    git_output(repo_root, &args, "git diff --unified=0 --no-ext-diff HEAD")
}

/// Turn a failed diff into a plain message for the cases a person can fix: no
/// commits yet, a base or head ref that does not exist (often `main` vs
/// `master`, or an unfetched remote branch), and refs with no merge base (a
/// shallow clone). Each case is confirmed by asking Git directly rather than by
/// parsing its possibly localized error text; anything else keeps Git's message.
fn explain_diff_failure(
    repo_root: &Path,
    target: DiffTarget<'_>,
    error: GitDiffError,
) -> GitDiffError {
    if !matches!(error, GitDiffError::GitCommandFailed { .. }) {
        return error;
    }
    if !commit_resolves(repo_root, "HEAD") {
        return GitDiffError::NoCommits;
    }
    match target {
        DiffTarget::WorkingTree => error,
        DiffTarget::SinceRef { base } if !commit_resolves(repo_root, base) => {
            GitDiffError::RefNotFound(base.to_string())
        }
        DiffTarget::SinceRef { .. } => error,
        DiffTarget::Refs { base, head } => {
            if let Some(missing) = [base, head]
                .into_iter()
                .find(|reference| !commit_resolves(repo_root, reference))
            {
                return GitDiffError::RefNotFound(missing.to_string());
            }
            if !git_succeeds(repo_root, &["merge-base", base, head]) {
                return GitDiffError::NoMergeBase {
                    base: base.to_string(),
                    head: head.to_string(),
                };
            }
            error
        }
    }
}

fn commit_resolves(repo_root: &Path, reference: &str) -> bool {
    let spec = format!("{reference}^{{commit}}");
    git_succeeds(repo_root, &["rev-parse", "--verify", "--quiet", &spec])
}

fn git_succeeds(repo_root: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .args(args)
        .current_dir(repo_root)
        .output()
        .is_ok_and(|output| output.status.success())
}

fn git_diff_since_ref(
    repo_root: &Path,
    base: &str,
    pathspec: Option<&str>,
) -> Result<String, GitDiffError> {
    let mut args = PATCH_ARGS.to_vec();
    args.extend([base, "--"]);
    if let Some(pathspec) = pathspec {
        args.push(pathspec);
    }

    git_output(
        repo_root,
        &args,
        &format!("git diff --unified=0 --no-ext-diff {base}"),
    )
}

fn git_diff_between_refs(
    repo_root: &Path,
    base: &str,
    head: &str,
    pathspec: Option<&str>,
) -> Result<String, GitDiffError> {
    let range = format!("{base}...{head}");
    let mut args = PATCH_ARGS.to_vec();
    args.extend([range.as_str(), "--"]);
    if let Some(pathspec) = pathspec {
        args.push(pathspec);
    }

    git_output(
        repo_root,
        &args,
        &format!("git diff --unified=0 --no-ext-diff {range}"),
    )
}

fn load_untracked_files(
    repo_root: &Path,
    pathspec: Option<&str>,
) -> Result<Vec<ChangedFile>, GitDiffError> {
    let mut args = vec!["ls-files", "--others", "--exclude-standard", "-z", "--"];
    if let Some(pathspec) = pathspec {
        args.push(pathspec);
    }

    let output = git_output(repo_root, &args, "git ls-files --others --exclude-standard")?;

    output
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(|path| {
            let line_count = fs::read_to_string(repo_root.join(path))
                .map(|content| content.lines().count())
                .unwrap_or(0);
            let ranges = if line_count == 0 {
                Vec::new()
            } else {
                vec![ChangedRange {
                    start: 1,
                    end: line_count,
                }]
            };

            Ok(ChangedFile {
                path: PathBuf::from(path),
                status: ChangeStatus::Untracked,
                ranges,
                previous_path: None,
                hunks: Vec::new(),
            })
        })
        .collect()
}

fn is_repopilot_internal_path(path: &Path) -> bool {
    let normalized = path.to_string_lossy().replace('\\', "/");
    normalized == ".repopilot" || normalized.starts_with(".repopilot/")
}

fn git_output(cwd: &Path, args: &[&str], command_label: &str) -> Result<String, GitDiffError> {
    let output = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .env("LC_ALL", "C")
        .output()?;

    if !output.status.success() {
        return Err(GitDiffError::GitCommandFailed {
            command: command_label.to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}
