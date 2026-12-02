//! Generates folder index notes (`00 <Folder> Index.md`) using natural sort
//! and writes them safely through [`crate::writer`].
//!
//! Naming rules (note names must stay unique in the vault, links depend on it):
//! - The leading number of a folder name is dropped: `01 Projects` gets
//!   `00 Projects Index`.
//! - If another folder in the vault has the same name, parent folder names are
//!   added until the name is unique: `01 Projects/Templates` gets
//!   `00 Projects Templates Index` when `11 Vaults Systems/Templates` exists.
//! - The vault root gets `00 Vault Index`.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use schema_engine::{FolderMode, Schema};

use crate::catalog::Catalog;
use crate::error::VaultError;
use crate::folders::{mode_for, normalize_path, rule_for};
use crate::writer::{WriteOutcome, write_generated_file};

const ROOT_INDEX_NAME: &str = "00 Vault Index";

/// Result of generating (and writing) a folder index note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedIndex {
    /// Vault-relative path of the generated index note (e.g. `01 Projects/00 Projects Index.md`).
    pub rel_path: String,
    /// Whether the file was written or skipped because existing content matched.
    pub outcome: WriteOutcome,
    /// Full Markdown text of the generated index note.
    pub content: String,
}

/// Drops a leading number and its separator from a folder name:
/// `01 Projects` → `Projects`, `11-Vaults` → `Vaults`. Names without a number
/// prefix (`S2 Early`, `3D Models`) and names that are only a number (`2026`)
/// are returned unchanged.
#[must_use]
pub fn strip_number_prefix(name: &str) -> &str {
    let after_digits = name.trim_start_matches(|c: char| c.is_ascii_digit());
    if after_digits.len() == name.len() {
        return name;
    }
    let after_separator = after_digits.trim_start_matches([' ', '-', '_', '.']);
    if after_separator.len() == after_digits.len() || after_separator.is_empty() {
        name
    } else {
        after_separator
    }
}

/// Computes the note name (without `.md`) for a folder's generated index.
/// See the module docs for the naming rules; `catalog` is needed to detect
/// folders that share a name.
#[must_use]
pub fn index_note_name(folder_rel_path: &str, catalog: &Catalog) -> String {
    index_name_among(&normalize_path(folder_rel_path), &vault_folders(catalog))
}

/// Computes the vault-relative `.md` path for a folder's generated index note.
#[must_use]
pub fn index_note_rel_path(folder_rel_path: &str, catalog: &Catalog) -> String {
    let norm = normalize_path(folder_rel_path);
    let name = index_note_name(&norm, catalog);
    join_rel_path(&norm, &format!("{name}.md"))
}

/// Returns `true` if `folder_rel_path` gets a generated index: its effective
/// folder rule is `mode: normal` with `generate_index: true` (inherited from the
/// nearest parent rule, like folder modes). Dot-folders never get one.
#[must_use]
pub fn index_enabled(folder_rel_path: &str, schema: &Schema) -> bool {
    mode_for(folder_rel_path, schema) == FolderMode::Normal
        && rule_for(folder_rel_path, schema)
            .is_some_and(|rule| rule.mode == FolderMode::Normal && rule.generate_index)
}

/// Renders the Markdown contents of a folder's generated index note without
/// writing to disk.
#[must_use]
pub fn render_folder_index(folder_rel_path: &str, catalog: &Catalog, schema: &Schema) -> String {
    let norm = normalize_path(folder_rel_path);
    let folders = vault_folders(catalog);
    let index_name = index_name_among(&norm, &folders);
    render_with(&norm, &index_name, &folders, catalog, schema)
}

/// Generates and safely writes the folder index note for `folder_rel_path`
/// through [`crate::writer::write_generated_file`].
///
/// # Errors
///
/// Returns [`VaultError::ProtectedPath`] if the folder has no index enabled
/// (see [`index_enabled`]), [`VaultError::NameConflict`] if another note in the
/// vault already uses the index name, [`VaultError::NotGenerated`] if a
/// hand-written note sits at the index path, or [`VaultError::Io`] on write failure.
pub fn generate_folder_index(
    vault_root: &Path,
    folder_rel_path: &str,
    catalog: &Catalog,
    schema: &Schema,
) -> Result<GeneratedIndex, VaultError> {
    let norm = normalize_path(folder_rel_path);
    if !index_enabled(&norm, schema) {
        return Err(VaultError::ProtectedPath {
            path: vault_root.join(&norm),
        });
    }

    let folders = vault_folders(catalog);
    let index_name = index_name_among(&norm, &folders);
    let rel_path = join_rel_path(&norm, &format!("{index_name}.md"));

    // The index's own file may already exist (regeneration); any other note
    // with the same name would make `[[links]]` ambiguous.
    let own_path = rel_path.to_lowercase();
    if let Some(other) = catalog
        .by_name(&index_name)
        .into_iter()
        .find(|note| note.rel_path.to_lowercase() != own_path)
    {
        return Err(VaultError::NameConflict {
            name: index_name,
            existing: other.rel_path.clone(),
        });
    }

    let content = render_with(&norm, &index_name, &folders, catalog, schema);
    let outcome = write_generated_file(vault_root, &rel_path, &content, schema)?;

    Ok(GeneratedIndex {
        rel_path,
        outcome,
        content,
    })
}

fn render_with(
    norm: &str,
    index_name: &str,
    folders: &BTreeSet<String>,
    catalog: &Catalog,
    schema: &Schema,
) -> String {
    let scope = if norm.is_empty() { "/" } else { norm };

    let mut notes: Vec<_> = catalog
        .by_folder(norm)
        .into_iter()
        .filter(|note| note.name != index_name)
        .collect();
    notes.sort_by(|a, b| natural_cmp(&a.name, &b.name));

    let mut subfolders = direct_subfolders(norm, catalog, schema);
    subfolders.sort_by(|a, b| natural_cmp(a, b));

    let tags_yaml = match matching_folder_tag(norm, schema) {
        Some(tag) => format!("[{tag}]"),
        None => "[]".to_owned(),
    };

    let mut out = String::new();
    let _ = writeln!(out, "---");
    let _ = writeln!(out, "type: index");
    let _ = writeln!(out, "scope: {scope}");
    let _ = writeln!(out, "generated: true");
    let _ = writeln!(out, "tags: {tags_yaml}");
    let _ = writeln!(out, "---");
    let _ = writeln!(out);
    let _ = writeln!(out, "> Written by Neyrin — do not edit by hand.");

    if !notes.is_empty() || !subfolders.is_empty() {
        let _ = writeln!(out);
    }

    for note in notes {
        match note.description.as_deref().map(str::trim) {
            Some(desc) if !desc.is_empty() => {
                let _ = writeln!(out, "- [[{}]] - {desc}", note.name);
            }
            _ => {
                let _ = writeln!(out, "- [[{}]]", note.name);
            }
        }
    }

    // Link only to subfolders that get their own index; the rest are listed
    // as plain text so the index never links to a note that won't exist.
    for subfolder in subfolders {
        let child_path = join_rel_path(norm, &subfolder);
        if index_enabled(&child_path, schema) {
            let _ = writeln!(out, "- [[{}]]", index_name_among(&child_path, folders));
        } else {
            let _ = writeln!(out, "- {subfolder}/");
        }
    }

    out
}

/// Natural sort comparator: splits strings into alternating text and numeric
/// chunks so `S2` comes before `S10` and `Chapter 2` before `Chapter 10`.
#[must_use]
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut chunks_a = NaturalChunks::new(a);
    let mut chunks_b = NaturalChunks::new(b);

    loop {
        match (chunks_a.next(), chunks_b.next()) {
            (None, None) => return a.cmp(b),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(Chunk::Num(na)), Some(Chunk::Num(nb))) => {
                let ord = compare_numeric_str(na, nb);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (Some(Chunk::Text(ta)), Some(Chunk::Text(tb))) => {
                let ord = ta.to_lowercase().cmp(&tb.to_lowercase());
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (Some(Chunk::Num(na)), Some(Chunk::Text(tb))) => {
                let ord = na.cmp(tb);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (Some(Chunk::Text(ta)), Some(Chunk::Num(nb))) => {
                let ord = ta.cmp(nb);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

fn join_rel_path(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// Lowercased paths of every folder that holds notes, directly or deeper.
fn vault_folders(catalog: &Catalog) -> BTreeSet<String> {
    let mut folders = BTreeSet::new();
    for note in catalog.notes() {
        let lower = note.rel_path.to_lowercase();
        let mut current = lower.as_str();
        while let Some((parent, _)) = current.rsplit_once('/') {
            folders.insert(parent.to_owned());
            current = parent;
        }
    }
    folders
}

/// Builds the index name for `norm` from its last folder name, adding parent
/// folder names while another folder in `folders` would produce the same label.
fn index_name_among(norm: &str, folders: &BTreeSet<String>) -> String {
    if norm.is_empty() {
        return ROOT_INDEX_NAME.to_owned();
    }

    let segments: Vec<&str> = norm.split('/').collect();
    let own_lower = norm.to_lowercase();
    let others: Vec<Vec<&str>> = folders
        .iter()
        .filter(|folder| **folder != own_lower)
        .map(|folder| folder.split('/').collect())
        .collect();

    for take in 1..segments.len() {
        let label = folder_label(&segments, take);
        let label_lower = label.to_lowercase();
        let clashes = others
            .iter()
            .any(|other| other.len() >= take && folder_label(other, take) == label_lower);
        if !clashes {
            return format!("00 {label} Index");
        }
    }

    format!("00 {} Index", folder_label(&segments, segments.len()))
}

/// Joins the last `take` folder names with spaces, number prefixes stripped:
/// `["11 Vaults Systems", "Templates"]`, 2 → `Vaults Systems Templates`.
fn folder_label(segments: &[&str], take: usize) -> String {
    segments[segments.len() - take..]
        .iter()
        .map(|segment| strip_number_prefix(segment))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Names of the direct subfolders of `norm_folder` that hold notes, excluding
/// hidden folders.
fn direct_subfolders(norm_folder: &str, catalog: &Catalog, schema: &Schema) -> Vec<String> {
    let mut names = BTreeSet::new();
    let prefix = if norm_folder.is_empty() {
        String::new()
    } else {
        format!("{norm_folder}/")
    };

    for note in catalog.notes() {
        let Some(rest) = note.rel_path.strip_prefix(&prefix) else {
            continue;
        };
        let Some((child, _)) = rest.split_once('/') else {
            continue;
        };
        let child_path = format!("{prefix}{child}");
        if mode_for(&child_path, schema) != FolderMode::Hidden {
            names.insert(child.to_owned());
        }
    }

    names.into_iter().collect()
}

fn matching_folder_tag<'a>(norm_folder: &str, schema: &'a Schema) -> Option<&'a str> {
    let top = norm_folder.split_once('/').map_or(norm_folder, |(t, _)| t);
    let wanted = strip_number_prefix(top).to_lowercase();

    schema
        .tags
        .folder_tags
        .iter()
        .find(|tag| tag.to_lowercase() == wanted)
        .map(String::as_str)
}

#[derive(Debug, Clone, Copy)]
enum Chunk<'a> {
    Text(&'a str),
    Num(&'a str),
}

struct NaturalChunks<'a> {
    rest: &'a str,
}

impl<'a> NaturalChunks<'a> {
    const fn new(s: &'a str) -> Self {
        Self { rest: s }
    }
}

impl<'a> Iterator for NaturalChunks<'a> {
    type Item = Chunk<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let first = self.rest.chars().next()?;
        let is_digit = first.is_ascii_digit();

        let split_at = self
            .rest
            .char_indices()
            .find(|(_, c)| c.is_ascii_digit() != is_digit)
            .map_or(self.rest.len(), |(idx, _)| idx);

        let (head, tail) = self.rest.split_at(split_at);
        self.rest = tail;

        if is_digit {
            Some(Chunk::Num(head))
        } else {
            Some(Chunk::Text(head))
        }
    }
}

fn compare_numeric_str(a: &str, b: &str) -> Ordering {
    let trimmed_a = a.trim_start_matches('0');
    let trimmed_b = b.trim_start_matches('0');

    trimmed_a
        .len()
        .cmp(&trimmed_b.len())
        .then_with(|| trimmed_a.cmp(trimmed_b))
        .then_with(|| a.len().cmp(&b.len()))
}
