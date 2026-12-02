//! Generates folder index notes (`00 <Folder> Index.md`) using natural sort
//! and writes them safely through [`crate::writer`].

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use schema_engine::{FolderMode, Schema};

use crate::catalog::Catalog;
use crate::error::VaultError;
use crate::folders::{mode_for, normalize_path, rule_for};
use crate::writer::{WriteOutcome, write_vault_file};

/// Result of generating (and writing) a folder index note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedIndex {
    /// Vault-relative path of the generated index note (e.g. `01 Projects/00 01 Projects Index.md`).
    pub rel_path: String,
    /// Whether the file was written or skipped because existing content matched.
    pub outcome: WriteOutcome,
    /// Full Markdown text of the generated index note.
    pub content: String,
}

/// Computes the note name (without `.md`) for a folder's generated index
/// using the `00 {folder} Index` pattern.
#[must_use]
pub fn index_note_name(folder_rel_path: &str) -> String {
    let norm = normalize_path(folder_rel_path);
    if norm.is_empty() {
        return "00 Vault Index".to_owned();
    }
    let folder_name = norm
        .rsplit_once('/')
        .map_or(norm.as_str(), |(_, name)| name);
    format!("00 {folder_name} Index")
}

/// Computes the vault-relative `.md` path for a folder's generated index note.
#[must_use]
pub fn index_note_rel_path(folder_rel_path: &str) -> String {
    let norm = normalize_path(folder_rel_path);
    let name = index_note_name(&norm);
    if norm.is_empty() {
        format!("{name}.md")
    } else {
        format!("{norm}/{name}.md")
    }
}

/// Renders the Markdown contents of a folder's generated index note without
/// writing to disk.
#[must_use]
pub fn render_folder_index(folder_rel_path: &str, catalog: &Catalog, schema: &Schema) -> String {
    let norm = normalize_path(folder_rel_path);
    let index_name = index_note_name(&norm);
    let scope = if norm.is_empty() { "/" } else { norm.as_str() };

    let mut notes: Vec<_> = catalog
        .by_folder(&norm)
        .into_iter()
        .filter(|note| note.name != index_name)
        .collect();
    notes.sort_by(|a, b| natural_cmp(&a.name, &b.name));

    let mut subfolders = direct_subfolders(&norm, catalog, schema);
    subfolders.sort_by(|a, b| natural_cmp(a, b));

    let folder_tag = matching_folder_tag(&norm, schema);
    let tags_yaml = match folder_tag {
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

    for subfolder in subfolders {
        let sub_index = format!("00 {subfolder} Index");
        let _ = writeln!(out, "- [[{sub_index}]]");
    }

    out
}

/// Generates and safely writes the folder index note for `folder_rel_path`
/// through [`crate::writer::write_vault_file`].
///
/// Only folders configured with `mode: normal` and `generate_index: true` are
/// allowed; all other folders return [`VaultError::ProtectedPath`].
///
/// # Errors
///
/// Returns [`VaultError::ProtectedPath`] if `generate_index` is not enabled or
/// the folder is not [`FolderMode::Normal`], or [`VaultError::Io`] on write failure.
pub fn generate_folder_index(
    vault_root: &Path,
    folder_rel_path: &str,
    catalog: &Catalog,
    schema: &Schema,
) -> Result<GeneratedIndex, VaultError> {
    let norm = normalize_path(folder_rel_path);
    let allowed = rule_for(&norm, schema)
        .is_some_and(|rule| rule.mode == FolderMode::Normal && rule.generate_index);

    if !allowed {
        return Err(VaultError::ProtectedPath {
            path: vault_root.join(&norm),
        });
    }

    let rel_path = index_note_rel_path(&norm);
    let content = render_folder_index(&norm, catalog, schema);
    let outcome = write_vault_file(vault_root, &rel_path, &content, schema)?;

    Ok(GeneratedIndex {
        rel_path,
        outcome,
        content,
    })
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
        if mode_for(&child_path, schema) == FolderMode::Normal {
            names.insert(child.to_owned());
        }
    }

    names.into_iter().collect()
}

fn matching_folder_tag<'a>(norm_folder: &str, schema: &'a Schema) -> Option<&'a str> {
    let top = norm_folder.split_once('/').map_or(norm_folder, |(t, _)| t);
    let trimmed = top
        .trim_start_matches(|c: char| c.is_ascii_digit() || c == ' ' || c == '-' || c == '_')
        .to_lowercase();

    schema
        .tags
        .folder_tags
        .iter()
        .find(|tag| tag.to_lowercase() == trimmed)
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
