use super::{GitDiffError, OwnedDiffTarget, explain_diff_failure, git_output, validate_git_ref};
use std::path::Path;

pub(crate) fn pin_review_target(
    root: &Path,
    target: OwnedDiffTarget,
) -> Result<OwnedDiffTarget, GitDiffError> {
    let OwnedDiffTarget::Refs { base, head } = &target else {
        return Ok(target);
    };
    let resolve = |reference: &str| {
        resolve_commit(root, reference)
            .map_err(|error| explain_diff_failure(root, target.as_borrowed(), error))
    };
    let base = resolve(base)?;
    let head = resolve(head)?;
    let merge_base = git_output(root, &["merge-base", &base, &head], "git merge-base")
        .map_err(|error| explain_diff_failure(root, target.as_borrowed(), error))?;
    Ok(OwnedDiffTarget::Refs {
        base: merge_base.trim().to_string(),
        head,
    })
}

fn resolve_commit(root: &Path, reference: &str) -> Result<String, GitDiffError> {
    validate_git_ref(reference)?;
    let query = format!("{reference}^{{commit}}");
    git_output(
        root,
        &["rev-parse", "--verify", "--quiet", &query],
        "git rev-parse",
    )
    .map(|output| output.trim().to_string())
}
