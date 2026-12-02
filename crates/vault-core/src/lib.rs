//! Core library for Neyrin.
//!
//! All vault logic (scanning, frontmatter handling, schema validation,
//! indexing, and safe file writes) will live here so both the CLI and
//! the future Tauri desktop UI share the exact same engine.

pub mod frontmatter;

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
