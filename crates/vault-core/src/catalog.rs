//! In-memory indexed view of a scanned vault for fast lookups and usage counts.
//!
//! [`Catalog`] owns the [`Note`] vector and stores `usize` indices in its lookup
//! maps (avoiding self-referential borrows).

use std::collections::{BTreeMap, HashMap};

use schema_engine::Schema;

use crate::folders::normalize_path;
use crate::note::{Note, same_tag, tag_key};
use crate::scanner::ScanResult;

/// Indexed collection of all notes in an open vault.
#[derive(Debug, Default)]
pub struct Catalog {
    notes: Vec<Note>,
    by_path: HashMap<String, usize>,
    by_name: HashMap<String, Vec<usize>>,
    by_type: BTreeMap<String, Vec<usize>>,
    by_folder: BTreeMap<String, Vec<usize>>,
    by_tag: BTreeMap<String, Vec<usize>>,
}

impl Catalog {
    /// Builds a [`Catalog`] from a [`ScanResult`], indexing every note by path,
    /// lowercased name, type, parent folder, and tag.
    #[must_use]
    pub fn from_scan(scan: ScanResult) -> Self {
        let mut catalog = Self {
            notes: scan.notes,
            ..Self::default()
        };

        for (idx, note) in catalog.notes.iter().enumerate() {
            catalog
                .by_path
                .insert(normalize_path(&note.rel_path).to_lowercase(), idx);

            catalog
                .by_name
                .entry(note.name.to_lowercase())
                .or_default()
                .push(idx);

            if let Some(note_type) = &note.note_type {
                catalog
                    .by_type
                    .entry(note_type.clone())
                    .or_default()
                    .push(idx);
            }

            let folder = parent_folder(&note.rel_path).to_owned();
            catalog.by_folder.entry(folder).or_default().push(idx);

            for tag in &note.tags {
                // `Rust` and `rust` on the same note count once.
                let notes_with_tag = catalog.by_tag.entry(tag_key(tag)).or_default();
                if notes_with_tag.last() != Some(&idx) {
                    notes_with_tag.push(idx);
                }
            }
        }

        catalog
    }

    /// Returns all notes in the catalog.
    #[must_use]
    pub fn notes(&self) -> &[Note] {
        &self.notes
    }

    /// Returns the total number of notes in the catalog.
    #[must_use]
    pub fn len(&self) -> usize {
        self.notes.len()
    }

    /// Returns `true` if the catalog contains no notes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.notes.is_empty()
    }

    /// Looks up a note by its vault-relative path (case-insensitive, `/` or `\`).
    #[must_use]
    pub fn by_path(&self, rel_path: &str) -> Option<&Note> {
        let key = normalize_path(rel_path).to_lowercase();
        self.by_path.get(&key).map(|&idx| &self.notes[idx])
    }

    /// Looks up all notes matching `name` (file name without `.md`, case-insensitive).
    #[must_use]
    pub fn by_name(&self, name: &str) -> Vec<&Note> {
        let key = name.to_lowercase();
        self.by_name
            .get(&key)
            .map_or_else(Vec::new, |indices| self.resolve(indices))
    }

    /// Looks up all notes with the given frontmatter `type`.
    #[must_use]
    pub fn by_type(&self, note_type: &str) -> Vec<&Note> {
        self.by_type
            .get(note_type)
            .map_or_else(Vec::new, |indices| self.resolve(indices))
    }

    /// Looks up all notes sitting directly inside `folder` (`""` for the vault root).
    #[must_use]
    pub fn by_folder(&self, folder: &str) -> Vec<&Note> {
        let norm = normalize_path(folder);
        self.by_folder
            .get(&norm)
            .map_or_else(Vec::new, |indices| self.resolve(indices))
    }

    /// Looks up all notes carrying `tag` (case-insensitive, an optional leading `#` is ignored).
    #[must_use]
    pub fn by_tag(&self, tag: &str) -> Vec<&Note> {
        self.by_tag
            .get(&tag_key(tag))
            .map_or_else(Vec::new, |indices| self.resolve(indices))
    }

    /// Returns a sorted map of `note_type -> count` across all notes that have a `type`.
    #[must_use]
    pub fn type_counts(&self) -> BTreeMap<&str, usize> {
        self.by_type
            .iter()
            .map(|(k, v)| (k.as_str(), v.len()))
            .collect()
    }

    /// Returns a sorted map of `tag -> count` across all notes. Tags are merged
    /// case-insensitively (as Obsidian does), so keys are lowercase.
    #[must_use]
    pub fn tag_counts(&self) -> BTreeMap<&str, usize> {
        self.by_tag
            .iter()
            .map(|(k, v)| (k.as_str(), v.len()))
            .collect()
    }

    /// Returns tags used in non-protected notes that are missing from `schema.tags`
    /// (`folder_tags`, `topical_tags`, and `role_tags`), mapped to their usage counts.
    /// Comparison ignores case; keys are lowercase.
    #[must_use]
    pub fn undefined_tags(&self, schema: &Schema) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();

        for note in &self.notes {
            if note.protected {
                continue;
            }
            for tag in &note.tags {
                if !is_defined_tag(tag, schema) {
                    *counts.entry(tag_key(tag)).or_insert(0) += 1;
                }
            }
        }

        counts
    }

    fn resolve(&self, indices: &[usize]) -> Vec<&Note> {
        indices.iter().map(|&idx| &self.notes[idx]).collect()
    }
}

fn parent_folder(rel_path: &str) -> &str {
    rel_path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

fn is_defined_tag(tag: &str, schema: &Schema) -> bool {
    schema.tags.topical_tags.keys().any(|t| same_tag(t, tag))
        || schema.tags.folder_tags.iter().any(|t| same_tag(t, tag))
        || schema.tags.role_tags.iter().any(|t| same_tag(t, tag))
}
