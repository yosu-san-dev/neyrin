use std::fmt;
use std::path::PathBuf;

/// One validation problem found inside a [`crate::model::Schema`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaIssue {
    pub path: String,
    pub message: String,
}

impl SchemaIssue {
    #[must_use]
    pub fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for SchemaIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.message)
    }
}

/// Everything that can go wrong while reading, parsing, validating, or serializing a schema.
#[derive(Debug)]
pub enum SchemaError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },

    Json(serde_json::Error),

    UnsupportedVersion {
        found: u32,
        expected: u32,
    },

    InvalidSchema(Vec<SchemaIssue>),
}

impl fmt::Display for SchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(
                    f,
                    "failed to read schema file at {}: {source}",
                    path.display()
                )
            }
            Self::Json(err) => write!(f, "failed to parse schema JSON: {err}"),
            Self::UnsupportedVersion { found, expected } => {
                write!(
                    f,
                    "unsupported schema version {found} (expected {expected})"
                )
            }
            Self::InvalidSchema(issues) => {
                writeln!(
                    f,
                    "schema validation failed with {} issue(s):",
                    issues.len()
                )?;
                for issue in issues {
                    writeln!(f, "  - {issue}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for SchemaError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Json(err) => Some(err),
            Self::UnsupportedVersion { .. } | Self::InvalidSchema(_) => None,
        }
    }
}

impl From<serde_json::Error> for SchemaError {
    fn from(err: serde_json::Error) -> Self {
        Self::Json(err)
    }
}
