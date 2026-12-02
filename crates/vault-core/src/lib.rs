//! Core library for Neyrin.
//!
//! All vault logic (scanning, frontmatter handling, schema validation,
//! indexing, and safe file writes) will live here so both the CLI and
//! the future Tauri desktop UI share the exact same engine.

pub mod catalog;
pub mod classify;
pub mod doctor;
pub mod error;
pub mod folders;
pub mod frontmatter;
pub mod index_gen;
pub mod note;
pub mod patch;
pub mod scanner;
pub mod writer;
pub mod yaml;

pub use catalog::Catalog;
pub use classify::{Classification, Issue, IssueCode, NoteState, Severity, classify_note};
pub use doctor::{DoctorEntry, DoctorReport, Fix, diagnose};
pub use error::VaultError;
pub use folders::{is_dot_path, is_excluded, mode_for, normalize_path, rule_for};
pub use frontmatter::{LineEnding, Split, split_frontmatter};
pub use index_gen::{
    GeneratedIndex, generate_folder_index, index_enabled, index_note_name, index_note_rel_path,
    natural_cmp, render_folder_index, strip_number_prefix,
};
pub use note::{Note, SplitKind, read_note, same_tag, tag_key};
pub use patch::{add_key, apply_fix, remove_blank_lines_before, set_value};
pub use scanner::{ScanFailure, ScanResult, load_schema_or_default, scan_vault};
pub use writer::{WriteOutcome, write_generated_file, write_note};
pub use yaml::{Frontmatter, Value, YamlError, parse as parse_yaml};

// Re-exported so callers (CLI, desktop app) can name the schema type without
// depending on `schema-engine` directly.
pub use schema_engine::Schema;

/// Returns the current `vault-core` crate version.
#[must_use]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_not_empty() {
        assert_ne!(version(), "");
    }
}
