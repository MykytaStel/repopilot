//! Shared path normalization for review, explain, and SARIF locations.

use crate::baseline::key::normalized_relative_path;
use std::path::{Path, PathBuf};

/// Normalize `path` to a repo-root-relative path while preserving symlink names.
pub(crate) fn normalized_review_path(path: &Path, repo_root: &Path) -> PathBuf {
    let current_dir = std::env::current_dir().unwrap_or_default();
    let lexical_root = if repo_root.is_absolute() {
        repo_root.to_path_buf()
    } else {
        current_dir.join(repo_root)
    };
    let lexical_root = normalize_components(&lexical_root);
    let canonical_root = repo_root
        .canonicalize()
        .unwrap_or_else(|_| lexical_root.clone());
    let input = PathBuf::from(path.to_string_lossy().replace('\\', "/"));
    let absolute = if input.is_absolute() {
        input
    } else {
        canonical_root.join(input)
    };
    let absolute = normalize_components(&absolute);
    let relative = absolute
        .strip_prefix(&lexical_root)
        .or_else(|_| absolute.strip_prefix(&canonical_root))
        .map(Path::to_path_buf)
        .or_else(|_| relative_to_canonical_root(&absolute, &canonical_root));
    if let Ok(relative) = relative {
        if relative.as_os_str().is_empty() {
            PathBuf::from(".")
        } else {
            relative
        }
    } else {
        PathBuf::from(normalized_relative_path(&absolute, &canonical_root))
    }
}

fn relative_to_canonical_root(path: &Path, canonical_root: &Path) -> Result<PathBuf, ()> {
    for prefix in path.ancestors() {
        if let Ok(prefix_root) = prefix.canonicalize()
            && prefix_root == canonical_root
        {
            return path
                .strip_prefix(prefix)
                .map(Path::to_path_buf)
                .map_err(|_| ());
        }
    }
    Err(())
}

fn normalize_components(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

#[cfg(test)]
mod tests {
    use super::normalized_review_path;
    use std::fs;
    use std::path::{Path, PathBuf};

    #[test]
    fn windows_separators_and_nested_paths_normalize_to_repo_relative_paths() {
        let temp = tempfile::tempdir().expect("tempdir");
        let nested = temp.path().join("packages/api/src");
        fs::create_dir_all(&nested).expect("nested source dir");
        fs::write(nested.join("звіт.rs"), "pub fn report() {}\n").expect("source");

        assert_eq!(
            normalized_review_path(Path::new("packages\\api\\src\\звіт.rs"), temp.path()),
            PathBuf::from("packages/api/src/звіт.rs")
        );
    }

    #[cfg(unix)]
    #[test]
    fn symlink_locations_keep_the_repo_visible_link_path() {
        use std::os::unix::fs::symlink;

        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("src/real.rs");
        fs::create_dir_all(source.parent().expect("parent")).expect("source dir");
        fs::write(&source, "pub fn source() {}\n").expect("source");
        symlink(&source, temp.path().join("src/alias.rs")).expect("symlink");

        assert_eq!(
            normalized_review_path(Path::new("src/alias.rs"), temp.path()),
            PathBuf::from("src/alias.rs")
        );
    }

    #[cfg(unix)]
    #[test]
    fn absolute_paths_keep_repo_relative_suffix_when_root_is_canonicalized() {
        use std::os::unix::fs::symlink;

        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().join("repo");
        let alias = temp.path().join("repo-alias");
        fs::create_dir_all(&root).expect("repo root");
        symlink(&root, &alias).expect("repo root alias");
        let source = alias.join("src/module.ts");
        fs::create_dir_all(source.parent().expect("parent")).expect("source dir");
        fs::write(&source, "export const value = 1;\n").expect("source");
        let canonical_root = root.canonicalize().expect("canonical root");

        assert_eq!(
            normalized_review_path(&source, &canonical_root),
            PathBuf::from("src/module.ts")
        );
    }
}
