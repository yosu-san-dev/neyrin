//! Reading a single Markdown file on disk into an owned [`Note`] record.

use std::fs;
use std::path::{Component, Path};
use std::time::SystemTime;

use crate::error::VaultError;
use crate::frontmatter::{LineEnding, Split, detect_line_ending, split_frontmatter};
use crate::yaml::{Frontmatter, Value, parse as parse_yaml};

/// Owned classification of how a note's frontmatter delimiters split.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitKind {
    /// A valid `--- ... ---` block was found at the start of the file.
    Valid,
    /// No frontmatter block was present at the start of the file.
    Missing,
    /// One or more blank lines preceded an otherwise valid frontmatter block.
    BlankLineBefore,
    /// An opening `---` was found with no closing `---`.
    Unclosed,
}

/// Owned representation of a single Markdown note read from disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// Vault-relative path with forward slashes (e.g. `01 Projects/Good Project.md`).
    pub rel_path: String,
    /// Note file name without the `.md` extension (e.g. `Good Project`).
    pub name: String,
    /// Last modification time from filesystem metadata.
    pub modified: Option<SystemTime>,
    /// File size in bytes.
    pub size: u64,
    /// Detected line ending style (`Lf` or `CrLf`).
    pub line_ending: LineEnding,
    /// Whether the file began with a UTF-8 BOM (`\u{FEFF}`).
    pub has_bom: bool,
    /// Result category from [`split_frontmatter`].
    pub split_kind: SplitKind,
    /// Parsed frontmatter entries when `split_kind == SplitKind::Valid` and YAML parsed cleanly.
    pub frontmatter: Option<Frontmatter>,
    /// YAML error message when `split_kind == SplitKind::Valid` but YAML parsing failed.
    pub yaml_error: Option<String>,
    /// Convenience field: frontmatter `type` value, if present as a string.
    pub note_type: Option<String>,
    /// Convenience field: normalized frontmatter `tags` (leading `#` stripped, original spelling kept).
    pub tags: Vec<String>,
    /// Convenience field: frontmatter `description` value, if present as a string.
    pub description: Option<String>,
    /// Whether this note is protected from validation/writes (read-only folder,
    /// excluded path, or carrying a plugin-owned frontmatter key).
    pub protected: bool,
}

/// Reads a single Markdown note from `path` (inside `vault_root`) into an owned [`Note`].
///
/// # Errors
///
/// Returns [`VaultError::PathOutsideVault`] if `path` is not inside `vault_root`,
/// [`VaultError::Io`] if metadata or file bytes cannot be read, or
/// [`VaultError::InvalidUtf8`] if the file is not valid UTF-8.
pub fn read_note(vault_root: &Path, path: &Path) -> Result<Note, VaultError> {
    let relative = path
        .strip_prefix(vault_root)
        .map_err(|_| VaultError::PathOutsideVault {
            vault_root: vault_root.to_path_buf(),
            path: path.to_path_buf(),
        })?;

    let rel_path = normalize_rel_path(relative);
    let name = extract_note_name(path);

    let metadata = fs::metadata(path).map_err(|source| VaultError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let modified = metadata.modified().ok();
    let size = metadata.len();

    let bytes = fs::read(path).map_err(|source| VaultError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let content = String::from_utf8(bytes).map_err(|source| VaultError::InvalidUtf8 {
        path: path.to_path_buf(),
        source,
    })?;

    Ok(note_from_content(rel_path, name, modified, size, &content))
}

fn note_from_content(
    rel_path: String,
    name: String,
    modified: Option<SystemTime>,
    size: u64,
    content: &str,
) -> Note {
    let has_bom = content.starts_with('\u{FEFF}');
    let text_without_bom = content.strip_prefix('\u{FEFF}').unwrap_or(content);
    let fallback_line_ending = detect_line_ending(text_without_bom);

    match split_frontmatter(content) {
        Split::Valid {
            frontmatter: raw_fm,
            line_ending,
            has_bom,
            ..
        } => match parse_yaml(raw_fm) {
            Ok(fm) => {
                let note_type = fm.get_str("type").map(str::to_owned);
                let description = fm.get_str("description").map(str::to_owned);
                let tags = extract_tags(&fm);
                Note {
                    rel_path,
                    name,
                    modified,
                    size,
                    line_ending,
                    has_bom,
                    split_kind: SplitKind::Valid,
                    frontmatter: Some(fm),
                    yaml_error: None,
                    note_type,
                    tags,
                    description,
                    protected: false,
                }
            }
            Err(err) => Note {
                rel_path,
                name,
                modified,
                size,
                line_ending,
                has_bom,
                split_kind: SplitKind::Valid,
                frontmatter: None,
                yaml_error: Some(err.to_string()),
                note_type: None,
                tags: Vec::new(),
                description: None,
                protected: false,
            },
        },
        Split::Missing => empty_note(
            rel_path,
            name,
            modified,
            size,
            fallback_line_ending,
            has_bom,
            SplitKind::Missing,
        ),
        Split::BlankLineBefore => empty_note(
            rel_path,
            name,
            modified,
            size,
            fallback_line_ending,
            has_bom,
            SplitKind::BlankLineBefore,
        ),
        Split::Unclosed => empty_note(
            rel_path,
            name,
            modified,
            size,
            fallback_line_ending,
            has_bom,
            SplitKind::Unclosed,
        ),
    }
}

fn empty_note(
    rel_path: String,
    name: String,
    modified: Option<SystemTime>,
    size: u64,
    line_ending: LineEnding,
    has_bom: bool,
    split_kind: SplitKind,
) -> Note {
    Note {
        rel_path,
        name,
        modified,
        size,
        line_ending,
        has_bom,
        split_kind,
        frontmatter: None,
        yaml_error: None,
        note_type: None,
        tags: Vec::new(),
        description: None,
        protected: false,
    }
}

fn normalize_rel_path(relative: &Path) -> String {
    relative
        .components()
        .filter_map(|comp| match comp {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn extract_note_name(path: &Path) -> String {
    let file_name = path
        .file_name()
        .map_or_default(|s| s.to_string_lossy().into_owned());

    if file_name.len() >= 3 && file_name[file_name.len() - 3..].eq_ignore_ascii_case(".md") {
        file_name[..file_name.len() - 3].to_owned()
    } else {
        file_name
    }
}

/// Extracts and normalizes tags from parsed frontmatter:
/// accepts inline/block lists (or a single string), strips a leading `#`, and
/// preserves original spelling.
fn extract_tags(fm: &Frontmatter) -> Vec<String> {
    match fm.get("tags") {
        Some(Value::List(items)) => items
            .iter()
            .filter_map(|item| match item {
                Value::String(s) => Some(normalize_tag(s)),
                Value::Number(n) => Some(n.clone()),
                _ => None,
            })
            .filter(|s| !s.is_empty())
            .collect(),
        Some(Value::String(s)) => {
            let tag = normalize_tag(s);
            if tag.is_empty() {
                Vec::new()
            } else {
                vec![tag]
            }
        }
        _ => Vec::new(),
    }
}

fn normalize_tag(raw: &str) -> String {
    raw.strip_prefix('#').unwrap_or(raw).to_owned()
}

/// Returns the key used to compare tags. Obsidian treats `#Rust` and `#rust`
/// as the same tag, so comparisons ignore case and a leading `#`.
#[must_use]
pub fn tag_key(tag: &str) -> String {
    tag.strip_prefix('#').unwrap_or(tag).to_lowercase()
}

/// Returns `true` if `a` and `b` are the same tag in Obsidian's eyes
/// (case-insensitive, leading `#` ignored).
#[must_use]
pub fn same_tag(a: &str, b: &str) -> bool {
    tag_key(a) == tag_key(b)
}
