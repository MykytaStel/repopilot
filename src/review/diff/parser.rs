use super::{ChangeStatus, ChangedFile, ChangedRange, DiffHunk};
use std::path::PathBuf;

pub fn parse_diff(diff: &str) -> Vec<ChangedFile> {
    let mut files = Vec::new();
    let mut current: Option<ChangedFile> = None;
    let mut hunk: Option<DiffHunk> = None;

    for line in diff.lines() {
        consume_diff_line(line, &mut files, &mut current, &mut hunk);
    }

    if let Some(file) = current {
        files.push(finalize_file(file, hunk.take()));
    }

    files
}

fn consume_diff_line(
    line: &str,
    files: &mut Vec<ChangedFile>,
    current: &mut Option<ChangedFile>,
    hunk: &mut Option<DiffHunk>,
) {
    if let Some(header) = line.strip_prefix("diff --git ") {
        finish_current_file(files, current, hunk.take());
        *current = parse_file_header(header).map(|new_path| ChangedFile {
            path: PathBuf::from(new_path),
            status: ChangeStatus::Modified,
            ranges: Vec::new(),
            previous_path: None,
            hunks: Vec::new(),
        });
        return;
    }

    let Some(file) = current.as_mut() else {
        return;
    };
    if hunk.is_some() && !line.starts_with("@@ ") {
        append_hunk_line(line, hunk);
        return;
    }
    if update_file_status(line, file) {
        return;
    }
    if update_file_path(line, file) {
        return;
    }
    if line.starts_with("@@ ") {
        finish_hunk(file, hunk);
        *hunk = Some(DiffHunk {
            header: parse_hunk_header(line),
            new_range: parse_hunk_added_range(line),
            old_range: parse_hunk_removed_range(line),
            added_lines: Vec::new(),
            removed_lines: Vec::new(),
        });
    }
}

fn parse_hunk_header(line: &str) -> Option<String> {
    let (_, suffix) = line.strip_prefix("@@")?.split_once("@@")?;
    let header = suffix.trim();
    (!header.is_empty()).then(|| header.to_string())
}

fn finish_current_file(
    files: &mut Vec<ChangedFile>,
    current: &mut Option<ChangedFile>,
    trailing: Option<DiffHunk>,
) {
    if let Some(file) = current.take() {
        files.push(finalize_file(file, trailing));
    }
}

fn update_file_status(line: &str, file: &mut ChangedFile) -> bool {
    let status = if line.starts_with("new file mode ") {
        Some(ChangeStatus::Added)
    } else if line.starts_with("deleted file mode ") {
        Some(ChangeStatus::Deleted)
    } else if line.starts_with("rename from ") {
        file.previous_path = line
            .strip_prefix("rename from ")
            .and_then(decode_patch_path)
            .map(PathBuf::from);
        Some(ChangeStatus::Renamed)
    } else {
        None
    };
    if let Some(status) = status {
        file.status = status;
        true
    } else {
        false
    }
}

fn update_file_path(line: &str, file: &mut ChangedFile) -> bool {
    if let Some(path) = line.strip_prefix("rename to ") {
        if let Some(path) = decode_patch_path(path) {
            file.path = PathBuf::from(path);
        }
        return true;
    }
    if let Some(path) = line.strip_prefix("+++ ") {
        if let Some(path) = normalize_single_diff_path(path)
            && file.status != ChangeStatus::Deleted
        {
            file.path = PathBuf::from(path);
        }
        return true;
    }
    if let Some(path) = line.strip_prefix("--- ") {
        if let Some(path) = normalize_single_diff_path(path)
            && file.status == ChangeStatus::Deleted
        {
            file.path = PathBuf::from(path);
        }
        return true;
    }
    false
}

fn finish_hunk(file: &mut ChangedFile, hunk: &mut Option<DiffHunk>) {
    if let Some(done) = hunk.take() {
        file.hunks.push(done);
    }
}

fn append_hunk_line(line: &str, hunk: &mut Option<DiffHunk>) {
    let Some(active) = hunk.as_mut() else {
        return;
    };
    if let Some(added) = line.strip_prefix('+') {
        active.added_lines.push(added.to_string());
    } else if let Some(removed) = line.strip_prefix('-') {
        active.removed_lines.push(removed.to_string());
    }
}

/// Push the trailing hunk (if any) and derive the public `ranges` view from the
/// captured hunks so existing range consumers see exactly what they did before.
fn finalize_file(mut file: ChangedFile, trailing: Option<DiffHunk>) -> ChangedFile {
    if let Some(done) = trailing {
        file.hunks.push(done);
    }
    file.ranges = file
        .hunks
        .iter()
        .filter_map(|hunk| hunk.new_range)
        .collect();
    file
}

fn parse_file_header(header: &str) -> Option<String> {
    if header.starts_with('"') {
        let (_, tail) = parse_quoted_git_path(header)?;
        return normalize_single_diff_path(tail.strip_prefix(' ')?);
    }

    // Git can leave spaces unquoted. Equal old/new paths disambiguate
    // ordinary headers containing " b/" inside the filename. For renames
    // the patch's explicit path metadata takes precedence.
    let mut fallback = None;
    let old = header.strip_prefix("a/")?;
    for (position, _) in old.match_indices(' ') {
        let candidate = &old[position + 1..];
        if !candidate.starts_with("b/") && !candidate.starts_with("\"b/") {
            continue;
        }
        let Some(path) = normalize_single_diff_path(candidate) else {
            continue;
        };
        if path == old[..position] {
            return Some(path);
        }
        fallback = Some(path);
    }
    fallback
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
    let decoded = decode_patch_path(path.strip_suffix('\t').unwrap_or(path))?;
    normalize_diff_path(&decoded)
}

fn decode_patch_path(path: &str) -> Option<String> {
    if path.starts_with('"') {
        let (decoded, tail) = parse_quoted_git_path(path)?;
        return tail.is_empty().then_some(decoded);
    }
    (!path.is_empty()).then(|| path.to_string())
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
