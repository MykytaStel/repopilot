//! TypeScript / JavaScript import resolution, including `tsconfig`/`jsconfig`
//! `paths` and `baseUrl` aliases (cached by effective readable config content).

use super::{normalize_path, probe};
mod candidates;
pub(super) use candidates::definitive_local_candidates;
use candidates::probe_ts_extensions;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};

pub(super) fn resolve_ts(
    raw: &str,
    from_file: &Path,
    root: &Path,
    known_files: &HashSet<PathBuf>,
) -> Option<PathBuf> {
    if raw.starts_with('.') {
        let dir = from_file.parent()?;
        let base = normalize_path(&dir.join(raw));
        return probe_ts_extensions(&base, raw, known_files);
    }

    if raw.starts_with('/') {
        let base = normalize_path(&root.join(raw.trim_start_matches('/')));
        if let Some(path) = probe_ts_extensions(&base, raw, known_files) {
            return Some(path);
        }
    }

    let aliases = tsconfig_paths(root);
    resolve_ts_alias(raw, &aliases, known_files)
}

fn alias_candidate_bases(raw: &str, aliases: &[TsAlias]) -> Vec<PathBuf> {
    aliases
        .iter()
        .filter_map(|alias| {
            let suffix = if alias.wildcard {
                if alias.prefix.is_empty() {
                    raw
                } else {
                    raw.strip_prefix(&format!("{}/", alias.prefix))?
                }
            } else if raw == alias.prefix {
                ""
            } else {
                return None;
            };
            Some(
                alias
                    .roots
                    .iter()
                    .map(|root| normalize_path(&root.join(suffix)))
                    .collect::<Vec<_>>(),
            )
        })
        .flatten()
        .collect()
}

pub(super) fn has_alias_candidates(raw: &str, root: &Path) -> bool {
    !local_alias_candidate_bases(raw, &tsconfig_paths(root)).is_empty()
}

fn local_alias_candidate_bases(raw: &str, aliases: &[TsAlias]) -> Vec<PathBuf> {
    aliases
        .iter()
        .filter(|alias| alias.is_paths_mapping && !alias.prefix.is_empty())
        .flat_map(|alias| alias_candidate_bases(raw, std::slice::from_ref(alias)))
        .collect()
}

#[derive(Clone)]
struct TsAlias {
    prefix: String,
    wildcard: bool,
    roots: Vec<PathBuf>,
    is_paths_mapping: bool,
}

struct CachedAliases {
    content: Option<String>,
    aliases: Vec<TsAlias>,
}

static TSCONFIG_CACHE: OnceLock<RwLock<HashMap<PathBuf, CachedAliases>>> = OnceLock::new();

fn get_tsconfig_cache() -> &'static RwLock<HashMap<PathBuf, CachedAliases>> {
    TSCONFIG_CACHE.get_or_init(|| RwLock::new(HashMap::new()))
}

pub(crate) fn effective_tsconfig_content(root: &Path) -> Option<String> {
    ["tsconfig.json", "jsconfig.json"]
        .iter()
        .find_map(|name| std::fs::read_to_string(root.join(name)).ok())
}

fn tsconfig_paths(root: &Path) -> Vec<TsAlias> {
    let content = effective_tsconfig_content(root);
    let cache = get_tsconfig_cache();
    if let Some(cached) = cache.read().unwrap().get(root)
        && cached.content == content
    {
        return cached.aliases.clone();
    }
    let aliases = content
        .as_deref()
        .map(|text| parse_tsconfig_paths(root, text))
        .unwrap_or_default();
    cache.write().unwrap().insert(
        root.to_path_buf(),
        CachedAliases {
            content,
            aliases: aliases.clone(),
        },
    );
    aliases
}

fn parse_tsconfig_paths(root: &Path, content: &str) -> Vec<TsAlias> {
    let stripped = strip_json_line_comments(content);
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&stripped) else {
        return Vec::new();
    };

    let base_url = value
        .get("compilerOptions")
        .and_then(|options| options.get("baseUrl"))
        .and_then(|base| base.as_str())
        .map(|base| root.join(base));

    let Some(paths) = value
        .get("compilerOptions")
        .and_then(|options| options.get("paths"))
        .and_then(|paths| paths.as_object())
    else {
        return base_url.map(base_url_alias).into_iter().collect();
    };

    let fallback_base_url = base_url.clone();
    let mut aliases = parse_path_aliases(paths, &base_url.unwrap_or_else(|| root.to_path_buf()));
    if let Some(base_url) = fallback_base_url {
        aliases.push(base_url_alias(base_url));
    }
    aliases
}

fn parse_path_aliases(
    paths: &serde_json::Map<String, serde_json::Value>,
    base_url: &Path,
) -> Vec<TsAlias> {
    let mut aliases = paths
        .iter()
        .filter_map(|(pattern, mappings)| parse_path_alias(pattern, mappings, base_url))
        .collect::<Vec<_>>();
    aliases.sort_by_key(|right| std::cmp::Reverse(right.prefix.len()));
    aliases
}

fn parse_path_alias(
    pattern: &str,
    mappings: &serde_json::Value,
    base_url: &Path,
) -> Option<TsAlias> {
    let roots = mappings
        .as_array()?
        .iter()
        .filter_map(|mapping| mapping.as_str())
        .map(|mapping| base_url.join(mapping.strip_suffix("/*").unwrap_or(mapping)))
        .collect::<Vec<_>>();
    if roots.is_empty() {
        return None;
    }
    Some(TsAlias {
        prefix: if pattern == "*" {
            String::new()
        } else {
            pattern.strip_suffix("/*").unwrap_or(pattern).to_string()
        },
        wildcard: pattern == "*" || pattern.ends_with("/*"),
        roots,
        is_paths_mapping: true,
    })
}

fn base_url_alias(base_url: PathBuf) -> TsAlias {
    TsAlias {
        prefix: String::new(),
        wildcard: true,
        roots: vec![base_url],
        is_paths_mapping: false,
    }
}

fn strip_json_line_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    let mut in_string = false;
    let mut escaped = false;

    while let Some(ch) = chars.next() {
        if in_string {
            out.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }

        if ch == '"' {
            in_string = true;
            out.push(ch);
        } else if ch == '/' && chars.peek() == Some(&'/') {
            for next in chars.by_ref() {
                if next == '\n' {
                    out.push('\n');
                    break;
                }
            }
        } else {
            out.push(ch);
        }
    }

    out
}

fn resolve_ts_alias(
    raw: &str,
    aliases: &[TsAlias],
    known_files: &HashSet<PathBuf>,
) -> Option<PathBuf> {
    for alias in aliases {
        if alias.prefix.is_empty() {
            let base = normalize_path(&alias.roots[0].join(raw));
            if let Some(path) = probe_ts_extensions(&base, raw, known_files) {
                return Some(path);
            }
            continue;
        }

        if alias.wildcard {
            let match_prefix = format!("{}/", alias.prefix);
            let Some(tail) = raw.strip_prefix(&match_prefix) else {
                continue;
            };

            for root in &alias.roots {
                let base = normalize_path(&root.join(tail));
                if let Some(path) = probe_ts_extensions(&base, tail, known_files) {
                    return Some(path);
                }
            }
        } else if raw == alias.prefix {
            for root in &alias.roots {
                if let Some(path) = probe_ts_extensions(root, raw, known_files) {
                    return Some(path);
                }
            }
        }
    }

    None
}

#[cfg(test)]
#[path = "ts_freshness_tests.rs"]
mod freshness_tests;
