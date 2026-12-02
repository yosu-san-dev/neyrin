//! Rulebook and schema engine for Neyrin.
//!
//! This crate knows only about the `.neyrin/schema.json` specification — never
//! about Markdown files or vault scanning.

pub mod defaults;
pub mod error;
pub mod loader;
pub mod model;
pub mod validate;

pub use defaults::default_schema;
pub use error::{SchemaError, SchemaIssue};
pub use loader::{
    SCHEMA_DIR_NAME, SCHEMA_FILE_NAME, load_from_path, load_from_str, load_from_vault, schema_path,
    to_pretty_json,
};

pub use model::{
    FieldCondition, FieldDef, FieldKind, FolderMode, FolderRule, NoteType, Schema, TagDef, TagRule,
    TagTaxonomy,
};

pub use validate::{CURRENT_VERSION, is_valid_hex_color, validate_schema};
