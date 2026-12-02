//! Line-based frontmatter patching that preserves key order, quoting,
//! line endings, UTF-8 BOM, unknown keys, and body bytes untouched.

use crate::doctor::Fix;
use crate::frontmatter::{Split, split_frontmatter};

/// Removes leading blank (whitespace-only) lines before the start of a note,
/// preserving a leading UTF-8 BOM (`\u{FEFF}`) if present.
#[must_use]
pub fn remove_blank_lines_before(text: &str) -> String {
    let (bom, rest) = match text.strip_prefix('\u{FEFF}') {
        Some(stripped) => ("\u{FEFF}", stripped),
        None => ("", text),
    };

    let mut pos = 0;
    while pos < rest.len() {
        let slice = &rest[pos..];
        let (line, step) = match slice.find('\n') {
            Some(idx) => {
                let raw = &slice[..idx];
                (raw.strip_suffix('\r').unwrap_or(raw), idx + 1)
            }
            None => (slice.strip_suffix('\r').unwrap_or(slice), slice.len()),
        };

        if line.trim().is_empty() {
            pos += step;
        } else {
            break;
        }
    }

    if pos == 0 {
        return text.to_owned();
    }

    let mut out = String::with_capacity(text.len() - pos);
    out.push_str(bom);
    out.push_str(&rest[pos..]);
    out
}

/// Inserts `key: value` as a new line just before the closing `---` delimiter,
/// using the note's own detected line ending (`\n` or `\r\n`).
///
/// If the note does not have a valid frontmatter block, returns `text` unchanged.
///
/// `value` is inserted as raw YAML, without quoting. That is safe for the values
/// the Doctor suggests today (empty or `[]`), but a value containing `: `, `#`,
/// or a leading `[`/`{` would change the YAML's meaning. Quote it before calling.
#[must_use]
pub fn add_key(text: &str, key: &str, value: &str) -> String {
    let Split::Valid {
        fm_end,
        line_ending,
        ..
    } = split_frontmatter(text)
    else {
        return text.to_owned();
    };

    let eol = line_ending.as_str();
    let line = if value.is_empty() {
        format!("{key}:{eol}")
    } else {
        format!("{key}: {value}{eol}")
    };

    let mut out = String::with_capacity(text.len() + line.len());
    out.push_str(&text[..fm_end]);
    out.push_str(&line);
    out.push_str(&text[fm_end..]);
    out
}

/// Replaces the scalar value of an existing top-level `key:` line in the
/// frontmatter, keeping all other frontmatter lines, line endings, and body
/// bytes completely untouched.
///
/// If the note has no valid frontmatter or `key` is not found at column 0,
/// returns `text` unchanged.
#[must_use]
pub fn set_value(text: &str, key: &str, value: &str) -> String {
    let Split::Valid {
        frontmatter,
        fm_start,
        ..
    } = split_frontmatter(text)
    else {
        return text.to_owned();
    };

    let mut pos = 0;
    while pos < frontmatter.len() {
        let slice = &frontmatter[pos..];
        let (raw_line, step) = match slice.find('\n') {
            Some(idx) => (&slice[..idx], idx + 1),
            None => (slice, slice.len()),
        };

        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if matches_top_level_key(line, key) {
            let line_start = fm_start + pos;
            let line_content_end = line_start + line.len();
            let replacement = if value.is_empty() {
                format!("{key}:")
            } else {
                format!("{key}: {value}")
            };

            let mut out = String::with_capacity(text.len() + replacement.len());
            out.push_str(&text[..line_start]);
            out.push_str(&replacement);
            out.push_str(&text[line_content_end..]);
            return out;
        }

        pos += step;
    }

    text.to_owned()
}

/// Applies a single [`Fix`] suggested by [`crate::doctor::diagnose`] to `text`.
#[must_use]
pub fn apply_fix(text: &str, fix: &Fix) -> String {
    match fix {
        Fix::RemoveBlankLinesBefore => remove_blank_lines_before(text),
        Fix::AddKey { key, value } => add_key(text, key, value),
    }
}

fn matches_top_level_key(line: &str, target_key: &str) -> bool {
    if line.is_empty() || line.starts_with([' ', '\t', '#', '-']) {
        return false;
    }

    let Some(rest) = line.strip_prefix(target_key) else {
        return false;
    };
    let Some(after_colon) = rest.strip_prefix(':') else {
        return false;
    };
    after_colon.is_empty() || after_colon.starts_with([' ', '\t'])
}
