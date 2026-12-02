//! Read-only vault diagnostics and suggested fixes (never writes to disk).

use std::collections::BTreeMap;

use schema_engine::{FieldKind, Schema};

use crate::catalog::Catalog;
use crate::classify::{Issue, IssueCode, NoteState, Severity, classify_note};
use crate::note::Note;

/// A suggested fix produced by [`diagnose`] as data (not applied automatically).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fix {
    /// Delete leading blank lines before the opening `---` delimiter.
    RemoveBlankLinesBefore,
    /// Insert a missing frontmatter key with a suggested initial value.
    AddKey {
        /// Frontmatter key to add (e.g. `status`, `tags`).
        key: String,
        /// Value to insert as raw YAML: `[]` for list keys, empty otherwise.
        value: String,
    },
}

/// One note that has at least one issue, along with any suggested fixes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorEntry {
    /// Vault-relative path of the note.
    pub rel_path: String,
    /// Parent folder (`""` for vault root).
    pub folder: String,
    /// Primary summary state from [`classify_note`].
    pub state: NoteState,
    /// Highest severity among this note's issues.
    pub max_severity: Severity,
    /// All issues found on this note, ordered errors-first.
    pub issues: Vec<Issue>,
    /// Suggested fixes as data (always empty for `InvalidYaml` and `Unclosed`).
    pub fixes: Vec<Fix>,
}

/// Aggregated read-only diagnostic report for an entire vault.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DoctorReport {
    /// Total notes inspected in the catalog.
    pub total_notes: usize,
    /// Number of notes with no issues (`NoteState::Ok`).
    pub ok_notes: usize,
    /// Number of protected notes skipped by validation (`NoteState::Protected`).
    pub protected_notes: usize,
    /// Notes with at least one issue, sorted errors-first then by `rel_path`.
    pub entries: Vec<DoctorEntry>,
    /// Total issue count grouped by [`IssueCode`].
    pub counts_by_code: BTreeMap<IssueCode, usize>,
    /// Vault-relative note paths grouped by [`IssueCode`].
    pub by_code: BTreeMap<IssueCode, Vec<String>>,
    /// Vault-relative note paths grouped by parent folder (`""` for root).
    pub by_folder: BTreeMap<String, Vec<String>>,
}

/// Runs the classifier across every note in `catalog` and builds a [`DoctorReport`].
#[must_use]
pub fn diagnose(catalog: &Catalog, schema: &Schema) -> DoctorReport {
    let mut report = DoctorReport {
        total_notes: catalog.len(),
        ..DoctorReport::default()
    };

    for note in catalog.notes() {
        let mut classification = classify_note(note, schema);

        match classification.state {
            NoteState::Ok => {
                report.ok_notes += 1;
                continue;
            }
            NoteState::Protected => {
                report.protected_notes += 1;
                continue;
            }
            _ => {}
        }

        // Order issues within a note from highest severity (Error) down to Info.
        classification
            .issues
            .sort_by(|a, b| b.severity.cmp(&a.severity).then(a.code.cmp(&b.code)));

        let max_severity = classification
            .issues
            .iter()
            .map(|i| i.severity)
            .max()
            .unwrap_or(Severity::Info);

        let fixes = suggest_fixes(note, &classification.issues, schema);
        let folder = parent_folder(&note.rel_path).to_owned();

        for issue in &classification.issues {
            *report.counts_by_code.entry(issue.code).or_insert(0) += 1;
            let paths = report.by_code.entry(issue.code).or_default();
            if !paths.contains(&note.rel_path) {
                paths.push(note.rel_path.clone());
            }
        }

        report
            .by_folder
            .entry(folder.clone())
            .or_default()
            .push(note.rel_path.clone());

        report.entries.push(DoctorEntry {
            rel_path: note.rel_path.clone(),
            folder,
            state: classification.state,
            max_severity,
            issues: classification.issues,
            fixes,
        });
    }

    // Sort report entries errors-first, then alphabetically by rel_path.
    report.entries.sort_by(|a, b| {
        b.max_severity
            .cmp(&a.max_severity)
            .then(a.rel_path.cmp(&b.rel_path))
    });

    report
}

fn suggest_fixes(note: &Note, issues: &[Issue], schema: &Schema) -> Vec<Fix> {
    let mut fixes = Vec::new();

    for issue in issues {
        match issue.code {
            IssueCode::BlankLineBefore => fixes.push(Fix::RemoveBlankLinesBefore),
            IssueCode::MissingKey => {
                if let Some(key) = &issue.key {
                    let value = suggested_value_for_key(note, key, schema);
                    fixes.push(Fix::AddKey {
                        key: key.clone(),
                        value,
                    });
                }
            }
            // InvalidYaml, Unclosed, and all other issues get explanations only, no auto-fix.
            _ => {}
        }
    }

    fixes
}

/// Never guesses a value: a missing `status` stays empty (`status:`) for the
/// user to fill in, rather than becoming the first allowed value. Only list
/// keys get `[]`, since an empty list carries no claim.
fn suggested_value_for_key(note: &Note, key: &str, schema: &Schema) -> String {
    if key == "tags" {
        return "[]".to_owned();
    }

    let is_list_field = note
        .note_type
        .as_deref()
        .and_then(|type_name| schema.types.get(type_name))
        .and_then(|note_type| note_type.fields.get(key))
        .is_some_and(|field_def| field_def.kind == FieldKind::StringList);

    if is_list_field {
        "[]".to_owned()
    } else {
        String::new()
    }
}

fn parent_folder(rel_path: &str) -> &str {
    rel_path.rsplit_once('/').map_or("", |(folder, _)| folder)
}
