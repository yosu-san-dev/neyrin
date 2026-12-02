//! Compares a single [`Note`] against a [`Schema`] and reports all issues
//! along with a primary [`NoteState`] for UI tree views.

use schema_engine::{FieldKind, NoteType, Schema, TagRule};

use crate::note::{Note, SplitKind, same_tag};
use crate::yaml::{Frontmatter, Value};

/// Severity of a classification issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Informational finding (e.g. an extra key not listed in the schema).
    Info,
    /// Non-blocking warning (e.g. an undefined tag or empty optional value).
    Warning,
    /// Blocking schema or structural violation.
    Error,
}

/// Specific kind of issue found on a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IssueCode {
    /// File has no frontmatter block at all.
    NoFrontmatter,
    /// One or more blank lines appear before the opening `---`.
    BlankLineBefore,
    /// Opening `---` was never closed.
    Unclosed,
    /// Frontmatter YAML failed to parse (syntax error or duplicate key).
    InvalidYaml,
    /// Frontmatter is missing `type` or names a `type` not defined in the schema.
    UnknownType,
    /// A key listed in `required_keys` is missing, or a key whose
    /// `required_when` condition holds is missing.
    MissingKey,
    /// A field's value is not in its `allowed_values` list.
    InvalidValue,
    /// A field's value does not match its expected `FieldKind`.
    WrongKind,
    /// A field was left empty when `allow_empty` is `false`.
    EmptyValue,
    /// A conditional field is present although its `required_when` condition
    /// does not hold (warning). A missing one is reported as [`IssueCode::MissingKey`].
    RequiredWhen,
    /// A note's `tags` violated its type's `tag_rule`.
    InvalidTag,
    /// A note used a tag listed in `tags.forbidden_tags`.
    ForbiddenTag,
    /// A note used a topical tag missing from `tags.topical_tags`.
    UndefinedTag,
    /// A frontmatter key is neither `type`, required, nor optional for this type.
    UnknownKey,
}

/// One problem found while classifying a [`Note`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    /// Machine-readable issue category.
    pub code: IssueCode,
    /// Severity level.
    pub severity: Severity,
    /// Frontmatter key involved, if applicable.
    pub key: Option<String>,
    /// Human-readable explanation.
    pub message: String,
}

impl Issue {
    fn new(
        code: IssueCode,
        severity: Severity,
        key: Option<&str>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            severity,
            key: key.map(str::to_owned),
            message: message.into(),
        }
    }
}

/// Primary summary state for displaying a note in a tree view or report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteState {
    /// No issues found.
    Ok,
    /// Protected (read-only folder, excluded path, or plugin-managed note).
    Protected,
    /// Missing frontmatter block.
    NoFrontmatter,
    /// Blank line(s) before opening `---`.
    BlankLineBefore,
    /// Unclosed frontmatter block.
    Unclosed,
    /// Frontmatter YAML failed to parse.
    InvalidYaml,
    /// Missing or unrecognized `type`.
    UnknownType,
    /// One or more required keys are missing.
    MissingKeys,
    /// One or more field values/kinds/conditions are invalid.
    InvalidValues,
    /// One or more tag rule or taxonomy issues were found.
    TagIssues,
    /// Only informational findings (such as unknown extra keys).
    InfoOnly,
}

/// Full result of classifying a single [`Note`] against a [`Schema`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    /// Highest-priority summary state for tree views.
    pub state: NoteState,
    /// All issues discovered on this note.
    pub issues: Vec<Issue>,
}

/// Classifies `note` against `schema`, following the staged check order:
/// 1. protected → stop (`Protected`)
/// 2. non-valid split kind → structural issue, stop
/// 3. YAML error → `InvalidYaml`, stop
/// 4. missing/unknown `type` → `UnknownType`, stop
/// 5. required keys, field kinds, `allowed_values`, `allow_empty`, `required_when`
/// 6. tags against `tag_rule` and `schema.tags`
/// 7. unknown extra keys at `Severity::Info`
#[must_use]
pub fn classify_note(note: &Note, schema: &Schema) -> Classification {
    if note.protected {
        return Classification {
            state: NoteState::Protected,
            issues: Vec::new(),
        };
    }

    match note.split_kind {
        SplitKind::Missing => {
            return single_issue(
                NoteState::NoFrontmatter,
                Issue::new(
                    IssueCode::NoFrontmatter,
                    Severity::Error,
                    None,
                    "note has no frontmatter block",
                ),
            );
        }
        SplitKind::BlankLineBefore => {
            return single_issue(
                NoteState::BlankLineBefore,
                Issue::new(
                    IssueCode::BlankLineBefore,
                    Severity::Error,
                    None,
                    "blank line(s) appear before the opening `---`",
                ),
            );
        }
        SplitKind::Unclosed => {
            return single_issue(
                NoteState::Unclosed,
                Issue::new(
                    IssueCode::Unclosed,
                    Severity::Error,
                    None,
                    "frontmatter block has no closing `---`",
                ),
            );
        }
        SplitKind::Valid => {}
    }

    if let Some(err) = &note.yaml_error {
        return single_issue(
            NoteState::InvalidYaml,
            Issue::new(IssueCode::InvalidYaml, Severity::Error, None, err.clone()),
        );
    }

    let Some(fm) = &note.frontmatter else {
        return single_issue(
            NoteState::InvalidYaml,
            Issue::new(
                IssueCode::InvalidYaml,
                Severity::Error,
                None,
                "frontmatter could not be parsed",
            ),
        );
    };

    let Some(type_name) = note.note_type.as_deref() else {
        return single_issue(
            NoteState::UnknownType,
            Issue::new(
                IssueCode::UnknownType,
                Severity::Error,
                Some("type"),
                "missing frontmatter `type` key",
            ),
        );
    };

    let Some(note_type) = schema.types.get(type_name) else {
        return single_issue(
            NoteState::UnknownType,
            Issue::new(
                IssueCode::UnknownType,
                Severity::Error,
                Some("type"),
                format!("unknown note type {type_name:?}"),
            ),
        );
    };

    let mut issues = Vec::new();
    check_fields(fm, note_type, &mut issues);
    check_tags(note, note_type, schema, &mut issues);
    check_unknown_keys(fm, note_type, &mut issues);

    let state = primary_state(&issues);
    Classification { state, issues }
}

fn single_issue(state: NoteState, issue: Issue) -> Classification {
    Classification {
        state,
        issues: vec![issue],
    }
}

fn check_fields(fm: &Frontmatter, note_type: &NoteType, issues: &mut Vec<Issue>) {
    for req in &note_type.required_keys {
        if fm.get(req).is_none() {
            issues.push(Issue::new(
                IssueCode::MissingKey,
                Severity::Error,
                Some(req),
                format!("missing required key {req:?}"),
            ));
        }
    }

    for (key, value) in &fm.entries {
        let Some(field_def) = note_type.fields.get(key) else {
            continue;
        };

        // Empty `tags: []` is normal in Obsidian and governed by `tag_rule` instead.
        if key != "tags" && !field_def.allow_empty && is_empty_value(value) {
            issues.push(Issue::new(
                IssueCode::EmptyValue,
                Severity::Warning,
                Some(key),
                format!("key {key:?} should not be left empty"),
            ));
            continue;
        }

        if !matches_kind(value, field_def.kind) {
            issues.push(Issue::new(
                IssueCode::WrongKind,
                Severity::Error,
                Some(key),
                format!(
                    "key {key:?} does not match expected kind {:?}",
                    field_def.kind
                ),
            ));
            continue;
        }

        if !field_def.allowed_values.is_empty()
            && let Some(scalar) = scalar_str(value)
            && !field_def.allowed_values.iter().any(|v| v == scalar)
        {
            issues.push(Issue::new(
                IssueCode::InvalidValue,
                Severity::Error,
                Some(key),
                format!(
                    "value {scalar:?} is not allowed for {key:?} (allowed: {:?})",
                    field_def.allowed_values
                ),
            ));
        }

        // Reverse direction of `required_when`: the key is present although its
        // condition does not hold (e.g. `completed` on a project that isn't done).
        if let Some(cond) = &field_def.required_when
            && !condition_holds(fm, &cond.field, &cond.equals)
        {
            issues.push(Issue::new(
                IssueCode::RequiredWhen,
                Severity::Warning,
                Some(key),
                format!(
                    "key {key:?} is only expected when {:?} is {:?}",
                    cond.field, cond.equals
                ),
            ));
        }
    }

    // Main direction of `required_when`: the condition holds, so the key is
    // required (e.g. `status: done` requires `completed`). Keys already in
    // `required_keys` were reported above.
    for (key, field_def) in &note_type.fields {
        if let Some(cond) = &field_def.required_when
            && fm.get(key).is_none()
            && !note_type.required_keys.contains(key)
            && condition_holds(fm, &cond.field, &cond.equals)
        {
            issues.push(Issue::new(
                IssueCode::MissingKey,
                Severity::Error,
                Some(key),
                format!(
                    "missing key {key:?} (required when {:?} is {:?})",
                    cond.field, cond.equals
                ),
            ));
        }
    }
}

fn condition_holds(fm: &Frontmatter, field: &str, equals: &str) -> bool {
    fm.get(field)
        .and_then(scalar_str)
        .is_some_and(|v| v == equals)
}

fn check_tags(note: &Note, note_type: &NoteType, schema: &Schema, issues: &mut Vec<Issue>) {
    let mut forbidden_set = Vec::new();
    for tag in &note.tags {
        if schema.tags.forbidden_tags.iter().any(|f| same_tag(f, tag)) {
            forbidden_set.push(tag.as_str());
            issues.push(Issue::new(
                IssueCode::ForbiddenTag,
                Severity::Error,
                Some("tags"),
                format!("tag {tag:?} is forbidden by the tag legend"),
            ));
        }
    }

    match note_type.tag_rule {
        TagRule::Empty => {
            if !note.tags.is_empty() {
                issues.push(Issue::new(
                    IssueCode::InvalidTag,
                    Severity::Error,
                    Some("tags"),
                    "tags must be empty (`[]`) for this note type",
                ));
            }
        }
        TagRule::ExactlyOneFolderTag => {
            if note.tags.len() != 1 {
                issues.push(Issue::new(
                    IssueCode::InvalidTag,
                    Severity::Error,
                    Some("tags"),
                    format!("expected exactly 1 folder tag, found {}", note.tags.len()),
                ));
            } else if !schema.tags.folder_tags.is_empty()
                && !schema
                    .tags
                    .folder_tags
                    .iter()
                    .any(|t| same_tag(t, &note.tags[0]))
            {
                issues.push(Issue::new(
                    IssueCode::InvalidTag,
                    Severity::Error,
                    Some("tags"),
                    format!("tag {:?} is not a valid folder tag", note.tags[0]),
                ));
            }
        }
        TagRule::RoleOnly => {
            if !schema.tags.role_tags.is_empty() {
                for tag in &note.tags {
                    if !forbidden_set.contains(&tag.as_str())
                        && !schema.tags.role_tags.iter().any(|r| same_tag(r, tag))
                    {
                        issues.push(Issue::new(
                            IssueCode::InvalidTag,
                            Severity::Error,
                            Some("tags"),
                            format!("tag {tag:?} is not a valid narrative role tag"),
                        ));
                    }
                }
            }
        }
        TagRule::Topical => {
            for tag in &note.tags {
                if forbidden_set.contains(&tag.as_str()) {
                    continue;
                }
                if schema.tags.folder_tags.iter().any(|f| same_tag(f, tag)) {
                    issues.push(Issue::new(
                        IssueCode::InvalidTag,
                        Severity::Error,
                        Some("tags"),
                        format!("folder tag {tag:?} is only allowed on index notes"),
                    ));
                } else if !schema.tags.topical_tags.is_empty()
                    && !schema.tags.topical_tags.keys().any(|t| same_tag(t, tag))
                {
                    issues.push(Issue::new(
                        IssueCode::UndefinedTag,
                        Severity::Warning,
                        Some("tags"),
                        format!("tag {tag:?} is not defined in the tag legend"),
                    ));
                }
            }
        }
    }
}

fn check_unknown_keys(fm: &Frontmatter, note_type: &NoteType, issues: &mut Vec<Issue>) {
    for (key, _) in &fm.entries {
        if key == "type" {
            continue;
        }
        let known = note_type.required_keys.iter().any(|k| k == key)
            || note_type.optional_keys.iter().any(|k| k == key);
        if !known {
            issues.push(Issue::new(
                IssueCode::UnknownKey,
                Severity::Info,
                Some(key),
                format!("key {key:?} is not defined for this note type"),
            ));
        }
    }
}

fn primary_state(issues: &[Issue]) -> NoteState {
    if issues.is_empty() {
        return NoteState::Ok;
    }
    if issues.iter().any(|i| i.code == IssueCode::MissingKey) {
        return NoteState::MissingKeys;
    }
    if issues.iter().any(|i| {
        matches!(
            i.code,
            IssueCode::InvalidValue
                | IssueCode::WrongKind
                | IssueCode::EmptyValue
                | IssueCode::RequiredWhen
        )
    }) {
        return NoteState::InvalidValues;
    }
    if issues.iter().any(|i| {
        matches!(
            i.code,
            IssueCode::InvalidTag | IssueCode::ForbiddenTag | IssueCode::UndefinedTag
        )
    }) {
        return NoteState::TagIssues;
    }
    NoteState::InfoOnly
}

fn is_empty_value(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(s) => s.trim().is_empty(),
        Value::List(items) => items.is_empty(),
        Value::Map(entries) => entries.is_empty(),
        Value::Bool(_) | Value::Number(_) => false,
    }
}

fn scalar_str(value: &Value) -> Option<&str> {
    match value {
        Value::String(s) | Value::Number(s) => Some(s.as_str()),
        _ => None,
    }
}

fn matches_kind(value: &Value, kind: FieldKind) -> bool {
    match kind {
        FieldKind::Any => true,
        FieldKind::String => matches!(value, Value::String(_)),
        FieldKind::StringList => matches!(
            value,
            Value::List(items)
                if items
                    .iter()
                    .all(|item| matches!(item, Value::String(_) | Value::Number(_)))
        ),
        FieldKind::Date => matches!(value, Value::String(s) if is_valid_date(s)),
        FieldKind::Year => matches!(value, Value::Number(n) if is_valid_year(n)),
        FieldKind::WeekCode => matches!(value, Value::String(s) if is_valid_week_code(s)),
        FieldKind::MonthCode => matches!(value, Value::String(s) if is_valid_month_code(s)),
        FieldKind::QuarterCode => matches!(value, Value::String(s) if is_valid_quarter_code(s)),
        FieldKind::ScenarioRef => matches!(value, Value::String(s) if is_valid_scenario_ref(s)),
        FieldKind::Url => matches!(value, Value::String(s) if is_valid_url(s)),
    }
}

/// Validates `YYYY-MM-DD` as a real calendar date (`2026-02-31` is rejected,
/// `2028-02-29` is accepted).
#[must_use]
pub fn is_valid_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let all_digits = [&b[0..4], &b[5..7], &b[8..10]]
        .iter()
        .all(|part| part.iter().all(u8::is_ascii_digit));
    if !all_digits {
        return false;
    }

    let (Ok(year), Ok(month), Ok(day)) = (
        s[0..4].parse::<u32>(),
        s[5..7].parse::<u32>(),
        s[8..10].parse::<u32>(),
    ) else {
        return false;
    };
    (1..=days_in_month(year, month)).contains(&day)
}

/// Days in `month` of `year` (Gregorian), or 0 for an invalid month.
const fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        _ => 0,
    }
}

/// Validates an unquoted 4-digit year (`YYYY`).
#[must_use]
pub fn is_valid_year(s: &str) -> bool {
    s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit())
}

/// Validates short week code `W##` (`W01`–`W53`).
#[must_use]
pub fn is_valid_week_code(s: &str) -> bool {
    let Some(rest) = s.strip_prefix('W') else {
        return false;
    };
    rest.len() == 2 && matches!(rest.parse::<u8>(), Ok(1..=53))
}

/// Validates short month code `M##` (`M01`–`M12`).
#[must_use]
pub fn is_valid_month_code(s: &str) -> bool {
    let Some(rest) = s.strip_prefix('M') else {
        return false;
    };
    rest.len() == 2 && matches!(rest.parse::<u8>(), Ok(1..=12))
}

/// Validates short quarter code `Q#` (`Q1`–`Q4`).
#[must_use]
pub fn is_valid_quarter_code(s: &str) -> bool {
    let Some(rest) = s.strip_prefix('Q') else {
        return false;
    };
    rest.len() == 1 && matches!(rest.parse::<u8>(), Ok(1..=4))
}

/// Validates scenario reference `S## Name` (e.g. `S72 Name`).
#[must_use]
pub fn is_valid_scenario_ref(s: &str) -> bool {
    let Some(rest) = s.strip_prefix('S') else {
        return false;
    };
    let Some((num, name)) = rest.split_once(' ') else {
        return false;
    };
    !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) && !name.trim().is_empty()
}

/// Validates an `http://` or `https://` URL with a non-empty host.
#[must_use]
pub fn is_valid_url(s: &str) -> bool {
    let rest = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("http://"));
    rest.is_some_and(|r| !r.is_empty() && !r.chars().any(char::is_whitespace))
}
