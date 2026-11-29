fn git_diff_against_head(repo_root: &Path, pathspec: Option<&str>) -> Result<String, GitDiffError> {
    let mut args = vec!["diff", "--unified=0", "--no-ext-diff", "HEAD", "--"];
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
    let mut args = vec!["diff", "--unified=0", "--no-ext-diff", base, "--"];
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
    let mut args = vec!["diff", "--unified=0", "--no-ext-diff", range.as_str(), "--"];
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

fn parse_diff_git_line(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix("diff --git ")?;
    let (old_path, rest) = parse_git_path(rest)?;
    let (new_path, rest) = parse_git_path(rest)?;
    if !rest.trim().is_empty() {
        return None;
    }

    Some((normalize_diff_path(&old_path)?, normalize_diff_path(&new_path)?))
}

fn parse_git_path(rest: &str) -> Option<(String, &str)> {
    let rest = rest.trim_start_matches(|character: char| character.is_ascii_whitespace());
    if rest.starts_with('"') {
        return parse_quoted_git_path(rest);
    }

    let end = rest
        .find(|character: char| character.is_ascii_whitespace())
        .unwrap_or(rest.len());
    (end > 0).then(|| (rest[..end].to_string(), &rest[end..]))
}

fn parse_quoted_git_path(rest: &str) -> Option<(String, &str)> {
    let bytes = rest.as_bytes();
    let mut decoded = Vec::new();
    let mut cursor = 1;
    while let Some(&byte) = bytes.get(cursor) {
        match byte {
            b'"' => {
                let path = String::from_utf8(decoded).ok()?;
                return Some((path, &rest[cursor + 1..]));
            }
            b'\\' => {
                cursor += 1;
                match *bytes.get(cursor)? {
                    b'a' => decoded.push(b'\x07'),
                    b'b' => decoded.push(b'\x08'),
                    b't' => decoded.push(b'\t'),
                    b'n' => decoded.push(b'\n'),
                    b'v' => decoded.push(b'\x0b'),
                    b'f' => decoded.push(b'\x0c'),
                    b'r' => decoded.push(b'\r'),
                    b'\\' => decoded.push(b'\\'),
                    b'"' => decoded.push(b'"'),
                    first @ b'0'..=b'7' => {
                        let mut value = u16::from(first - b'0');
                        let mut digits = 1;
                        while digits < 3
                            && bytes
                                .get(cursor + 1)
                                .is_some_and(|next| (b'0'..=b'7').contains(next))
                        {
                            cursor += 1;
                            value = value * 8 + u16::from(bytes[cursor] - b'0');
                            digits += 1;
                        }
                        decoded.push(u8::try_from(value).ok()?);
                    }
                    _ => return None,
                }
            }
            other => decoded.push(other),
        }
        cursor += 1;
    }
    None
}

fn normalize_diff_path(path: &str) -> Option<String> {
    let path = path.trim();

    if path == "/dev/null" {
        return None;
    }

    let path = path
        .strip_prefix("a/")
        .or_else(|| path.strip_prefix("b/"))
        .unwrap_or(path);

    Some(path.to_string())
}

fn normalize_single_diff_path(path: &str) -> Option<String> {
    let (decoded, rest) = parse_git_path(path)?;
    if !rest.trim().is_empty() {
        return None;
    }
    normalize_diff_path(&decoded)
}

fn parse_hunk_added_range(line: &str) -> Option<ChangedRange> {
    let range = line.split_once(" +")?.1.split_once(" @@")?.0;
    let mut parts = range.split(',');
    let start = parts.next()?.parse::<usize>().ok()?;
    let count = parts
        .next()
        .and_then(|count| count.parse::<usize>().ok())
        .unwrap_or(1);

    if count == 0 {
        return None;
    }

    Some(ChangedRange {
        start,
        end: start + count - 1,
    })
}

fn parse_hunk_removed_range(line: &str) -> Option<ChangedRange> {
    let range = line.split_once("@@ -")?.1.split_once(" +")?.0;
    let mut parts = range.split(',');
    let start = parts.next()?.parse::<usize>().ok()?;
    let count = parts
        .next()
        .and_then(|count| count.parse::<usize>().ok())
        .unwrap_or(1);

    if count == 0 {
        return None;
    }

    Some(ChangedRange {
        start,
        end: start + count - 1,
    })
}
