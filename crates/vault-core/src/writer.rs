//! Safe, atomic file writer — the **only** module in `vault-core` allowed to
//! write or modify files inside a vault.
//!
//! Safety guarantees:
//! 1. Refuses writes to protected notes, excluded paths, or non-normal folders.
//! 2. Re-checks file size and modification time before writing to detect concurrent edits.
//! 3. Skips writing (leaving `mtime` untouched) when new content equals existing bytes.
//! 4. Writes to `<file>.neyrin-tmp` in the same folder, syncs to disk, then renames over the target.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use schema_engine::{FolderMode, Schema};

use crate::error::VaultError;
use crate::folders::{is_excluded, mode_for};
use crate::note::Note;

/// Outcome of a safe write call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteOutcome {
    /// The file was atomically written and renamed into place.
    Written,
    /// Existing bytes matched `new_content` identically; disk was not touched.
    Unchanged,
}

/// Safely updates an existing [`Note`] on disk with `new_content`.
///
/// # Errors
///
/// Returns:
/// - [`VaultError::ProtectedPath`] if `note.protected` is true, its folder mode is not
///   [`FolderMode::Normal`], or its path is excluded.
/// - [`VaultError::WriteConflict`] if the file's size or modification time changed since
///   `note` was read.
/// - [`VaultError::Io`] if reading metadata/content, creating the temp file, or renaming fails.
pub fn write_note(
    vault_root: &Path,
    note: &Note,
    new_content: &str,
    schema: &Schema,
) -> Result<WriteOutcome, VaultError> {
    let full_path = vault_root.join(&note.rel_path);

    if note.protected
        || mode_for(&note.rel_path, schema) != FolderMode::Normal
        || is_excluded(&note.rel_path, schema)
    {
        return Err(VaultError::ProtectedPath { path: full_path });
    }

    let meta = fs::metadata(&full_path).map_err(|source| VaultError::Io {
        path: full_path.clone(),
        source,
    })?;

    if meta.len() != note.size || meta.modified().ok() != note.modified {
        return Err(VaultError::WriteConflict { path: full_path });
    }

    let existing = fs::read(&full_path).map_err(|source| VaultError::Io {
        path: full_path.clone(),
        source,
    })?;

    if existing == new_content.as_bytes() {
        return Ok(WriteOutcome::Unchanged);
    }

    atomic_write(&full_path, new_content.as_bytes())?;
    Ok(WriteOutcome::Written)
}

/// Safely creates or updates a vault-relative file (e.g. a generated folder index)
/// without requiring a prior [`Note`] snapshot.
///
/// Still enforces folder mode (`Normal`), exclusion rules, unchanged no-op checks,
/// and atomic temp-file + rename writes.
///
/// # Errors
///
/// Returns [`VaultError::ProtectedPath`] if the target folder is not [`FolderMode::Normal`]
/// or the path is excluded, or [`VaultError::Io`] on filesystem failure.
pub fn write_vault_file(
    vault_root: &Path,
    rel_path: &str,
    new_content: &str,
    schema: &Schema,
) -> Result<WriteOutcome, VaultError> {
    let full_path = vault_root.join(rel_path);

    if mode_for(rel_path, schema) != FolderMode::Normal || is_excluded(rel_path, schema) {
        return Err(VaultError::ProtectedPath { path: full_path });
    }

    if full_path.exists() {
        let existing = fs::read(&full_path).map_err(|source| VaultError::Io {
            path: full_path.clone(),
            source,
        })?;
        if existing == new_content.as_bytes() {
            return Ok(WriteOutcome::Unchanged);
        }
    }

    atomic_write(&full_path, new_content.as_bytes())?;
    Ok(WriteOutcome::Written)
}

fn atomic_write(target: &Path, bytes: &[u8]) -> Result<(), VaultError> {
    let tmp_path = temp_path_for(target);

    let write_res = (|| -> std::io::Result<()> {
        let mut file = File::create(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(source) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(VaultError::Io {
            path: tmp_path,
            source,
        });
    }

    if let Err(source) = fs::rename(&tmp_path, target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(VaultError::Io {
            path: target.to_path_buf(),
            source,
        });
    }

    Ok(())
}

fn temp_path_for(target: &Path) -> PathBuf {
    let mut file_name: OsString = target
        .file_name()
        .map_or_else(|| OsString::from("note"), OsString::from);
    file_name.push(".neyrin-tmp");
    target.with_file_name(file_name)
}
