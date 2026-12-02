//! Starting schema used when a vault does not have `.neyrin/schema.json` yet.
//!
//! It is deliberately empty: no types, no tags. Neyrin never invents rules for
//! a vault; the user defines them. Only `.obsidian` and `.neyrin` are marked
//! hidden (every dot-folder is also hidden automatically by `vault-core`).
//!
//! The full schema written for the author's own vault lives in
//! `samples/full_schema.json` and is used only as a test fixture.

use std::collections::BTreeMap;

use crate::model::{FolderMode, FolderRule, Schema, TagTaxonomy};
use crate::validate::CURRENT_VERSION;

/// Returns the minimal default [`Schema`]: current version, no types, no tags,
/// and `.obsidian` / `.neyrin` hidden.
#[must_use]
pub fn default_schema() -> Schema {
    let hidden = FolderRule {
        mode: FolderMode::Hidden,
        ..FolderRule::default()
    };

    Schema {
        version: CURRENT_VERSION,
        types: BTreeMap::new(),
        tags: TagTaxonomy::default(),
        folders: BTreeMap::from([
            (".neyrin".to_owned(), hidden.clone()),
            (".obsidian".to_owned(), hidden),
        ]),
        excluded_paths: Vec::new(),
        plugin_keys: Vec::new(),
    }
}
