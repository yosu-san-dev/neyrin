//! Splits a Markdown note into its YAML frontmatter block and body.
//!
//! Delimiter rules:
//! - Opening `---` must be the very first line of the file (after an optional UTF-8 BOM `\u{FEFF}`).
//! - Closing `---` must appear on its own line.
//! - Delimiters are matched **strictly**: `"---"` only (after stripping `\r` on CRLF files).
//!   Trailing spaces (`"--- "`) and extra dashes (`"----"`) are **not** accepted as delimiters.
//! - Byte offsets (`fm_start`, `fm_end`, `body_start`) are always indices into the original
//!   input `&str`, so `&content[fm_start..fm_end] == frontmatter` and `&content[body_start..] == body`
//!   even when a leading BOM is present.

/// Line ending style detected in a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    /// Unix line endings (`\n`).
    Lf,
    /// Windows line endings (`\r\n`).
    CrLf,
}

impl LineEnding {
    /// Returns the raw line ending string (`"\n"` or `"\r\n"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
        }
    }
}

/// Result of splitting a Markdown note's frontmatter from its body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Split<'a> {
    /// A valid frontmatter block was found at the start of the file.
    Valid {
        /// Raw YAML text between the opening and closing `---` lines.
        frontmatter: &'a str,
        /// Note body after the closing `---` line (and its newline, if any).
        body: &'a str,
        /// Byte offset in the original input where `frontmatter` begins.
        fm_start: usize,
        /// Byte offset in the original input where `frontmatter` ends.
        fm_end: usize,
        /// Byte offset in the original input where `body` begins.
        body_start: usize,
        /// Detected line ending style (`Lf` or `CrLf`).
        line_ending: LineEnding,
        /// Whether the file started with a UTF-8 BOM (`\u{FEFF}`).
        has_bom: bool,
    },
    /// No frontmatter block was present at the start of the file.
    Missing,
    /// One or more blank lines appeared before an otherwise valid frontmatter block.
    BlankLineBefore,
    /// An opening `---` line was found at the start of the file, but no closing `---` was found.
    Unclosed,
}

/// Splits a note's text into frontmatter and body, reporting why frontmatter is
/// missing or invalid when no valid block is found at the start of the file.
#[must_use]
pub fn split_frontmatter(content: &str) -> Split<'_> {
    let (has_bom, base_offset, text) = match content.strip_prefix('\u{FEFF}') {
        Some(stripped) => (true, '\u{FEFF}'.len_utf8(), stripped),
        None => (false, 0, content),
    };

    let line_ending = detect_line_ending(text);

    match split_at_start(content, text, base_offset, line_ending, has_bom) {
        Split::Missing => {
            if has_valid_block_after_blank_lines(content, text, base_offset, line_ending, has_bom) {
                Split::BlankLineBefore
            } else {
                Split::Missing
            }
        }
        other => other,
    }
}

/// Detects whether `text` uses CRLF (`\r\n`) or LF (`\n`) based on its first newline.
#[must_use]
pub fn detect_line_ending(text: &str) -> LineEnding {
    match text.find('\n') {
        Some(idx) if idx > 0 && text.as_bytes()[idx - 1] == b'\r' => LineEnding::CrLf,
        _ => LineEnding::Lf,
    }
}

fn split_at_start<'a>(
    original: &'a str,
    text: &'a str,
    base_offset: usize,
    line_ending: LineEnding,
    has_bom: bool,
) -> Split<'a> {
    let Some((first_line, rest)) = text.split_once('\n') else {
        return Split::Missing;
    };

    if strip_cr(first_line) != "---" {
        return Split::Missing;
    }

    let fm_start = base_offset + first_line.len() + 1;
    let mut pos = 0;

    while pos < rest.len() {
        let (line, step) = next_line(&rest[pos..]);
        if line == "---" {
            let fm_end = fm_start + pos;
            let body_start = fm_end + step;
            return Split::Valid {
                frontmatter: &original[fm_start..fm_end],
                body: &original[body_start..],
                fm_start,
                fm_end,
                body_start,
                line_ending,
                has_bom,
            };
        }
        pos += step;
    }

    Split::Unclosed
}

fn has_valid_block_after_blank_lines(
    original: &str,
    text: &str,
    base_offset: usize,
    line_ending: LineEnding,
    has_bom: bool,
) -> bool {
    let mut pos = 0;
    let mut skipped_blank = false;

    while pos < text.len() {
        let (line, step) = next_line(&text[pos..]);
        if line.trim().is_empty() {
            skipped_blank = true;
            pos += step;
        } else {
            break;
        }
    }

    if !skipped_blank || pos >= text.len() {
        return false;
    }

    matches!(
        split_at_start(
            original,
            &text[pos..],
            base_offset + pos,
            line_ending,
            has_bom
        ),
        Split::Valid { .. }
    )
}

/// Returns `(line_without_line_ending, bytes_consumed_including_newline)`.
fn next_line(s: &str) -> (&str, usize) {
    match s.find('\n') {
        Some(idx) => (strip_cr(&s[..idx]), idx + 1),
        None => (strip_cr(s), s.len()),
    }
}

fn strip_cr(line: &str) -> &str {
    line.strip_suffix('\r').unwrap_or(line)
}
