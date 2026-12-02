//! Starting schema offered when a vault does not have `.neyrin/schema.json` yet.
//!
//! Instead of hardcoding every type and tag in Rust, the default rulebook lives
//! in `samples/default.json` and is loaded through [`crate::loader::load_from_str`].

use crate::loader::load_from_str;
use crate::model::Schema;

/// Raw JSON of the bundled default schema (`samples/default.json`).
pub const DEFAULT_SCHEMA_JSON: &str = include_str!("../../../samples/default.json");

/// Parses and validates the bundled default [`Schema`] from `samples/default.json`.
///
/// # Panics
///
/// Panics if the bundled `samples/default.json` is invalid (verified by tests).
#[must_use]
pub fn default_schema() -> Schema {
    load_from_str(DEFAULT_SCHEMA_JSON)
        .expect("bundled samples/default.json must always be a valid schema")
}
