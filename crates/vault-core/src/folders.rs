//! Folder-mode resolution (inheritance) and path exclusion checks.
//!
//! All functions here are pure (no filesystem I/O) and compare vault-relative
//! paths case-insensitively with normalized `/` separators.

use std::path::Path;

use schema_engine::{FolderMode, FolderRule, Schema};

/// Normalizes a vault-relative path to use `/` separators with no leading or
/// trailing slashes and no `.` segments.
#[must_use]
pub fn normalize_path(path: impl AsRef<Path>) -> String {
    let raw = path.as_ref().to_string_lossy();
    raw.split(['/', '\\'])
        .filter(|part| !part.is_empty() && *part != ".")
        .collect::<Vec<_>>()
        .join("/")
}

/// Finds the nearest matching [`FolderRule`] for `path`, walking from the most
/// specific path prefix up to the top-level folder (case-insensitive).
///
/// For `a/b/c`, checks `a/b/c`, then `a/b`, then `a`, returning the first match.
#[must_use]
pub fn rule_for(path: impl AsRef<Path>, schema: &Schema) -> Option<&FolderRule> {
    let norm = normalize_path(path);
    if norm.is_empty() {
        return None;
    }

    let mut current = norm.as_str();
    loop {
        let candidate = current.to_lowercase();
        if let Some((_, rule)) = schema
            .folders
            .iter()
            .find(|(key, _)| normalize_path(key).to_lowercase() == candidate)
        {
            return Some(rule);
        }

        match current.rsplit_once('/') {
            Some((parent, _)) => current = parent,
            None => return None,
        }
    }
}

/// Returns `true` if any segment of `path` starts with `.` (e.g. `.obsidian`,
/// `.trash`, `.git/config`). Obsidian ignores these, so Neyrin does too.
#[must_use]
pub fn is_dot_path(path: impl AsRef<Path>) -> bool {
    normalize_path(path)
        .split('/')
        .any(|segment| segment.starts_with('.'))
}

/// Returns the effective [`FolderMode`] for `path`.
///
/// Any path inside a dot-folder is always [`FolderMode::Hidden`], whatever the
/// schema says. Otherwise the nearest-parent rule applies, defaulting to
/// [`FolderMode::Normal`] when no rule matches.
#[must_use]
pub fn mode_for(path: impl AsRef<Path>, schema: &Schema) -> FolderMode {
    if is_dot_path(&path) {
        return FolderMode::Hidden;
    }
    rule_for(path, schema).map_or(FolderMode::Normal, |rule| rule.mode)
}

/// Returns `true` if `path` matches any entry in `schema.excluded_paths`.
///
/// Exclusion syntax (case-insensitive, normalized `/` paths):
/// - **Exact file or folder prefix:** `AGENTS.md` or `Templates` matches that
///   exact path or anything nested inside that folder (`Templates/...`).
/// - **Folder wildcard suffix:** `08 Echoes of The Torn/Manuscript/*` matches
///   that folder and any file or subfolder inside it, without falsely matching
///   sibling folders like `08 Echoes of The Torn/Manuscript Notes/...`.
#[must_use]
pub fn is_excluded(path: impl AsRef<Path>, schema: &Schema) -> bool {
    let target = normalize_path(path).to_lowercase();
    if target.is_empty() {
        return false;
    }

    schema.excluded_paths.iter().any(|entry| {
        let raw_norm = normalize_path(entry).to_lowercase();
        let prefix = raw_norm.strip_suffix("/*").unwrap_or(&raw_norm);
        if prefix.is_empty() {
            return false;
        }
        target == prefix
            || target
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.starts_with('/'))
    })
}
