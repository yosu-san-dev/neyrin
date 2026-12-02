//! Parses raw frontmatter YAML text into owned, ordered Neyrin values.
//!
//! All external YAML parser types (`yaml-rust2`) stay private to this module so
//! the rest of `vault-core` only works with [`Frontmatter`], [`Value`], and [`YamlError`].

use std::collections::HashSet;
use std::fmt;

use yaml_rust2::{Yaml, YamlLoader};

/// A single YAML value inside a note's frontmatter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// YAML `null`, `~`, or an empty scalar.
    Null,
    /// Boolean (`true` / `false`).
    Bool(bool),
    /// Numeric value kept as its string representation to avoid float precision drift.
    Number(String),
    /// String value.
    String(String),
    /// Ordered list (covers both inline `[a, b]` and block `- a` lists).
    List(Vec<Self>),
    /// Ordered mapping of string keys to values.
    Map(Vec<(String, Self)>),
}

/// Ordered key-value entries parsed from a note's YAML frontmatter block.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Frontmatter {
    /// Top-level frontmatter entries in their original file order.
    pub entries: Vec<(String, Value)>,
}

impl Frontmatter {
    /// Returns the number of top-level keys.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if there are no top-level keys.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Looks up a top-level value by key name.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// Looks up a top-level string value by key name.
    #[must_use]
    pub fn get_str(&self, key: &str) -> Option<&str> {
        match self.get(key) {
            Some(Value::String(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    /// Looks up a top-level list value by key name.
    #[must_use]
    pub fn get_list(&self, key: &str) -> Option<&[Value]> {
        match self.get(key) {
            Some(Value::List(items)) => Some(items.as_slice()),
            _ => None,
        }
    }

    /// Iterates over all top-level key names in their original order.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(k, _)| k.as_str())
    }
}

/// Errors that can occur when parsing a frontmatter YAML block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum YamlError {
    /// YAML syntax error with 1-based line and column numbers.
    Syntax {
        /// 1-based line number within the frontmatter block.
        line: usize,
        /// 1-based column number within that line.
        column: usize,
        /// Parser error message.
        message: String,
    },
    /// A top-level key appeared more than once.
    DuplicateKey {
        /// Repeated key name.
        key: String,
        /// 1-based line number where the duplicate appeared.
        line: usize,
    },
    /// The top-level YAML document was not a key-value mapping.
    NotAMapping,
    /// A YAML mapping contained a non-string key.
    NonStringKey,
}

impl fmt::Display for YamlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax {
                line,
                column,
                message,
            } => write!(
                f,
                "YAML syntax error at line {line}, column {column}: {message}"
            ),
            Self::DuplicateKey { key, line } => {
                write!(f, "duplicate top-level key {key:?} at line {line}")
            }
            Self::NotAMapping => write!(f, "frontmatter must be a YAML mapping"),
            Self::NonStringKey => write!(f, "frontmatter keys must be strings"),
        }
    }
}

impl std::error::Error for YamlError {}

/// Parses raw frontmatter YAML text into an ordered [`Frontmatter`].
///
/// # Errors
///
/// Returns [`YamlError::DuplicateKey`] if a top-level key is repeated,
/// [`YamlError::Syntax`] if the YAML is malformed, [`YamlError::NotAMapping`] if
/// the root value is not a mapping, or [`YamlError::NonStringKey`] if a mapping
/// contains a non-string key.
pub fn parse(text: &str) -> Result<Frontmatter, YamlError> {
    check_duplicate_top_level_keys(text)?;

    if text.trim().is_empty() {
        return Ok(Frontmatter::default());
    }

    let docs = YamlLoader::load_from_str(text).map_err(|err| YamlError::Syntax {
        line: err.marker().line(),
        column: err.marker().col() + 1,
        message: err.info().to_owned(),
    })?;

    let Some(root) = docs.into_iter().next() else {
        return Ok(Frontmatter::default());
    };

    match root {
        Yaml::Null => Ok(Frontmatter::default()),
        Yaml::Hash(map) => {
            let mut entries = Vec::with_capacity(map.len());
            for (k, v) in map {
                let key = yaml_key_to_string(k)?;
                let value = convert_value(v)?;
                entries.push((key, value));
            }
            Ok(Frontmatter { entries })
        }
        _ => Err(YamlError::NotAMapping),
    }
}

fn check_duplicate_top_level_keys(text: &str) -> Result<(), YamlError> {
    let mut seen = HashSet::new();

    for (idx, raw_line) in text.lines().enumerate() {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if line.is_empty() || line.starts_with([' ', '\t', '#', '-']) {
            continue;
        }

        if let Some(key) = extract_top_level_key(line)
            && !seen.insert(key.to_owned())
        {
            return Err(YamlError::DuplicateKey {
                key: key.to_owned(),
                line: idx + 1,
            });
        }
    }

    Ok(())
}

fn extract_top_level_key(line: &str) -> Option<&str> {
    let bytes = line.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b':' {
            let at_end = i + 1 == bytes.len();
            let followed_by_space = !at_end && matches!(bytes[i + 1], b' ' | b'\t');
            if at_end || followed_by_space {
                let raw_key = line[..i].trim();
                let unquoted = raw_key
                    .strip_prefix('"')
                    .and_then(|s| s.strip_suffix('"'))
                    .or_else(|| {
                        raw_key
                            .strip_prefix('\'')
                            .and_then(|s| s.strip_suffix('\''))
                    })
                    .unwrap_or(raw_key);
                if !unquoted.is_empty() {
                    return Some(unquoted);
                }
            }
        }
    }
    None
}

fn yaml_key_to_string(key: Yaml) -> Result<String, YamlError> {
    match key {
        Yaml::String(s) => Ok(s),
        _ => Err(YamlError::NonStringKey),
    }
}

fn convert_value(yaml: Yaml) -> Result<Value, YamlError> {
    match yaml {
        Yaml::Null | Yaml::BadValue | Yaml::Alias(_) => Ok(Value::Null),
        Yaml::Boolean(b) => Ok(Value::Bool(b)),
        Yaml::Integer(i) => Ok(Value::Number(i.to_string())),
        Yaml::Real(s) => Ok(Value::Number(s)),
        Yaml::String(s) => Ok(Value::String(s)),
        Yaml::Array(items) => {
            let mut list = Vec::with_capacity(items.len());
            for item in items {
                list.push(convert_value(item)?);
            }
            Ok(Value::List(list))
        }
        Yaml::Hash(map) => {
            let mut entries = Vec::with_capacity(map.len());
            for (k, v) in map {
                entries.push((yaml_key_to_string(k)?, convert_value(v)?));
            }
            Ok(Value::Map(entries))
        }
    }
}
