//! Error types for `vault-core` file reading, parsing, and writing operations.

use std::fmt;
use std::path::PathBuf;

/// Errors that can occur while reading, scanning, or writing vault files.
#[derive(Debug)]
pub enum VaultError {
    /// Failed to read, stat, or write a file on disk.
    Io {
        /// File path involved in the failed I/O operation.
        path: PathBuf,
        /// Underlying OS I/O error.
        source: std::io::Error,
    },
    /// A file's bytes were not valid UTF-8.
    InvalidUtf8 {
        /// File path whose contents were not valid UTF-8.
        path: PathBuf,
        /// Underlying UTF-8 decoding error.
        source: std::string::FromUtf8Error,
    },
    /// The given path does not live inside the specified vault root directory.
    PathOutsideVault {
        /// Expected vault root directory.
        vault_root: PathBuf,
        /// File path that fell outside `vault_root`.
        path: PathBuf,
    },
    /// Failed to load or validate the vault's `.neyrin/schema.json`.
    Schema(schema_engine::SchemaError),
    /// A file changed on disk between reading and writing.
    WriteConflict {
        /// File path that changed concurrently.
        path: PathBuf,
    },
    /// Refused to write to a protected note or non-normal folder.
    ProtectedPath {
        /// File path that is protected from modification.
        path: PathBuf,
    },
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(f, "I/O error for {}: {source}", path.display())
            }
            Self::InvalidUtf8 { path, source } => {
                write!(f, "file {} is not valid UTF-8: {source}", path.display())
            }
            Self::PathOutsideVault { vault_root, path } => {
                write!(
                    f,
                    "path {} is outside vault root {}",
                    path.display(),
                    vault_root.display()
                )
            }
            Self::Schema(err) => write!(f, "schema error: {err}"),
            Self::WriteConflict { path } => {
                write!(
                    f,
                    "write conflict: {} changed on disk since it was read",
                    path.display()
                )
            }
            Self::ProtectedPath { path } => {
                write!(f, "refused to modify protected path {}", path.display())
            }
        }
    }
}

impl std::error::Error for VaultError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::InvalidUtf8 { source, .. } => Some(source),
            Self::Schema(err) => Some(err),
            Self::PathOutsideVault { .. }
            | Self::WriteConflict { .. }
            | Self::ProtectedPath { .. } => None,
        }
    }
}

impl From<schema_engine::SchemaError> for VaultError {
    fn from(err: schema_engine::SchemaError) -> Self {
        Self::Schema(err)
    }
}
