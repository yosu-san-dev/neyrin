//! Loading and serializing `.neyrin/schema.json` files.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::SchemaError;
use crate::model::Schema;
use crate::validate::validate_schema;

/// Name of Neyrin's per-vault configuration folder.
pub const SCHEMA_DIR_NAME: &str = ".neyrin";

/// Name of the main schema file inside `.neyrin/`.
pub const SCHEMA_FILE_NAME: &str = "schema.json";

/// Returns the expected path to `.neyrin/schema.json` inside `vault_root`.
#[must_use]
pub fn schema_path(vault_root: impl AsRef<Path>) -> PathBuf {
    vault_root
        .as_ref()
        .join(SCHEMA_DIR_NAME)
        .join(SCHEMA_FILE_NAME)
}

/// Parses a [`Schema`] from a JSON string and validates it.
///
/// # Errors
///
/// Returns [`SchemaError::Json`] if `input` is malformed or has unknown/missing
/// fields, or a validation error from [`validate_schema`].
pub fn load_from_str(input: &str) -> Result<Schema, SchemaError> {
    let schema: Schema = serde_json::from_str(input)?;
    validate_schema(&schema)?;
    Ok(schema)
}

/// Reads a JSON schema file from `path`, parses it, and validates it.
///
/// # Errors
///
/// Returns [`SchemaError::Io`] if the file cannot be read, or any error from
/// [`load_from_str`].
pub fn load_from_path(path: impl AsRef<Path>) -> Result<Schema, SchemaError> {
    let path = path.as_ref();
    let contents = fs::read_to_string(path).map_err(|source| SchemaError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    load_from_str(&contents)
}

/// Loads and validates `.neyrin/schema.json` from a vault root folder.
///
/// # Errors
///
/// Returns [`SchemaError::Io`] if `.neyrin/schema.json` does not exist or cannot
/// be read, or any error from [`load_from_str`].
pub fn load_from_vault(vault_root: impl AsRef<Path>) -> Result<Schema, SchemaError> {
    load_from_path(schema_path(vault_root))
}

/// Validates and formats a [`Schema`] as pretty-printed JSON with a trailing newline.
///
/// # Errors
///
/// Returns a validation error if `schema` is invalid, or [`SchemaError::Json`]
/// if serialization fails.
pub fn to_pretty_json(schema: &Schema) -> Result<String, SchemaError> {
    validate_schema(schema)?;
    let mut json = serde_json::to_string_pretty(schema)?;
    json.push('\n');
    Ok(json)
}
