//! Core library for Neyrin.
//!
//! All vault logic (scanning, frontmatter handling, schema validation,
//! indexing, and safe file writes) will live here so both the CLI and
//! the future Tauri desktop UI share the exact same engine.

pub mod frontmatter;
pub mod yaml;

pub use frontmatter::{LineEnding, Split, split_frontmatter};
pub use yaml::{Frontmatter, Value, YamlError, parse as parse_yaml};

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
