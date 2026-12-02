//! Walks an Obsidian vault directory and produces a [`ScanResult`].

use std::fs;
use std::path::Path;

use schema_engine::{FolderMode, Schema, default_schema, load_from_vault, schema_path};

use crate::error::VaultError;
use crate::folders::{is_excluded, mode_for, normalize_path};
use crate::note::{Note, read_note};

/// A single file or directory that failed to read during a vault scan.
#[derive(Debug)]
pub struct ScanFailure {
    /// Vault-relative path (normalized with `/`) of the entry that failed.
    pub rel_path: String,
    /// Underlying error that occurred while reading the entry.
    pub error: VaultError,
}

/// Output of scanning a vault directory.
#[derive(Debug, Default)]
pub struct ScanResult {
    /// All `.md` notes successfully read, sorted by `rel_path`.
    pub notes: Vec<Note>,
    /// Files or subdirectories that failed to read or decode (non-fatal).
    pub failures: Vec<ScanFailure>,
    /// Number of non-`.md` files encountered (e.g. images, PDFs).
    pub other_files: usize,
}

/// Loads `.neyrin/schema.json` from `vault_root` if it exists, or falls back to
/// [`schema_engine::default_schema`] if the file has not been created yet.
///
/// # Errors
///
/// Returns [`VaultError::Schema`] if `.neyrin/schema.json` exists but cannot be
/// read, parsed, or validated.
pub fn load_schema_or_default(vault_root: &Path) -> Result<(Schema, bool), VaultError> {
    if schema_path(vault_root).exists() {
        Ok((load_from_vault(vault_root)?, true))
    } else {
        Ok((default_schema(), false))
    }
}

/// Walks `vault_root` recursively, skipping [`FolderMode::Hidden`] folders without
/// descending into them, reading every `.md` file into a [`Note`], marking protected
/// notes, and counting non-`.md` files separately.
///
/// # Errors
///
/// Returns [`VaultError::Io`] if `vault_root` itself cannot be opened. Errors on
/// individual child entries are collected into [`ScanResult::failures`].
pub fn scan_vault(vault_root: &Path, schema: &Schema) -> Result<ScanResult, VaultError> {
    // Verify the vault root itself is readable before starting the walk.
    let _ = fs::read_dir(vault_root).map_err(|source| VaultError::Io {
        path: vault_root.to_path_buf(),
        source,
    })?;

    let mut result = ScanResult::default();
    walk_dir(vault_root, vault_root, schema, &mut result);
    result.notes.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    Ok(result)
}

fn walk_dir(vault_root: &Path, dir: &Path, schema: &Schema, result: &mut ScanResult) {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(source) => {
            let rel_path = dir
                .strip_prefix(vault_root)
                .map_or_else(|_| normalize_path(dir), normalize_path);
            result.failures.push(ScanFailure {
                rel_path,
                error: VaultError::Io {
                    path: dir.to_path_buf(),
                    source,
                },
            });
            return;
        }
    };

    for entry_res in entries {
        let entry = match entry_res {
            Ok(entry) => entry,
            Err(source) => {
                let rel_path = dir
                    .strip_prefix(vault_root)
                    .map_or_else(|_| normalize_path(dir), normalize_path);
                result.failures.push(ScanFailure {
                    rel_path,
                    error: VaultError::Io {
                        path: dir.to_path_buf(),
                        source,
                    },
                });
                continue;
            }
        };

        let path = entry.path();
        let rel_path = path
            .strip_prefix(vault_root)
            .map_or_else(|_| normalize_path(&path), normalize_path);

        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(source) => {
                result.failures.push(ScanFailure {
                    rel_path,
                    error: VaultError::Io { path, source },
                });
                continue;
            }
        };

        if file_type.is_dir() {
            if mode_for(&rel_path, schema) == FolderMode::Hidden {
                continue;
            }
            walk_dir(vault_root, &path, schema, result);
        } else if file_type.is_file() {
            if is_markdown_file(&path) {
                match read_note(vault_root, &path) {
                    Ok(mut note) => {
                        note.protected = is_protected(&note, schema);
                        result.notes.push(note);
                    }
                    Err(error) => {
                        result.failures.push(ScanFailure { rel_path, error });
                    }
                }
            } else {
                result.other_files += 1;
            }
        }
    }
}

fn is_markdown_file(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
}

fn is_protected(note: &Note, schema: &Schema) -> bool {
    mode_for(&note.rel_path, schema) == FolderMode::ReadOnly
        || is_excluded(&note.rel_path, schema)
        || has_plugin_key(note, schema)
}

fn has_plugin_key(note: &Note, schema: &Schema) -> bool {
    let Some(fm) = &note.frontmatter else {
        return false;
    };

    schema.plugin_keys.iter().any(|key| fm.get(key).is_some())
}
