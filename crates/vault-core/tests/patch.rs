use std::fs;
use std::path::{Path, PathBuf};

use schema_engine::load_from_vault;
use tempfile::TempDir;
use vault_core::{
    LineEnding, NoteState, Split, SplitKind, WriteOutcome, add_key, classify_note, read_note,
    remove_blank_lines_before, set_value, split_frontmatter, write_note,
};

fn sample_vault() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/vault")
}

fn copy_sample_to_temp(rel_path: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new().expect("create temp dir");
    let src = sample_vault().join(rel_path);
    let dst = dir.path().join(rel_path);
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    fs::copy(&src, &dst).expect("copy sample note to temp vault");
    (dir, dst)
}

fn extract_body(text: &str) -> &str {
    match split_frontmatter(text) {
        Split::Valid { body, .. } => body,
        other => panic!("expected Split::Valid, got {other:?}"),
    }
}

#[test]
fn patches_blank_line_before_keeps_body_and_resolves_issue() {
    let rel = "02 Notes/Blank Line Before.md";
    let (dir, dst) = copy_sample_to_temp(rel);
    let schema = load_from_vault(sample_vault()).unwrap();

    let before_text = fs::read_to_string(&dst).unwrap();
    let note_before = read_note(dir.path(), &dst).unwrap();
    assert_eq!(note_before.split_kind, SplitKind::BlankLineBefore);

    let after_text = remove_blank_lines_before(&before_text);
    let outcome = write_note(dir.path(), &note_before, &after_text, &schema).unwrap();
    assert_eq!(outcome, WriteOutcome::Written);

    let note_after = read_note(dir.path(), &dst).unwrap();
    assert_eq!(note_after.split_kind, SplitKind::Valid);
    assert_eq!(note_after.note_type.as_deref(), Some("project"));
    assert_eq!(classify_note(&note_after, &schema).state, NoteState::Ok);
    assert!(extract_body(&after_text).contains("# Blank Line Before"));
}

#[test]
fn patches_missing_keys_keeps_body_and_resolves_issue() {
    let rel = "01 Projects/Missing Keys.md";
    let (dir, dst) = copy_sample_to_temp(rel);
    let schema = load_from_vault(sample_vault()).unwrap();

    let before_text = fs::read_to_string(&dst).unwrap();
    let body_before = extract_body(&before_text).to_owned();
    let note_before = read_note(dir.path(), &dst).unwrap();
    assert_eq!(
        classify_note(&note_before, &schema).state,
        NoteState::MissingKeys
    );

    let after_text = add_key(&before_text, "status", "idea");
    assert_eq!(extract_body(&after_text), body_before);

    let outcome = write_note(dir.path(), &note_before, &after_text, &schema).unwrap();
    assert_eq!(outcome, WriteOutcome::Written);

    let note_after = read_note(dir.path(), &dst).unwrap();
    assert_eq!(classify_note(&note_after, &schema).state, NoteState::Ok);
    assert_eq!(
        note_after
            .frontmatter
            .as_ref()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        vec!["type", "tags", "status"]
    );
}

#[test]
fn patches_wrong_status_keeps_body_and_resolves_issue() {
    let rel = "01 Projects/Wrong Status.md";
    let (dir, dst) = copy_sample_to_temp(rel);
    let schema = load_from_vault(sample_vault()).unwrap();

    let before_text = fs::read_to_string(&dst).unwrap();
    let body_before = extract_body(&before_text).to_owned();
    let note_before = read_note(dir.path(), &dst).unwrap();
    assert_eq!(
        classify_note(&note_before, &schema).state,
        NoteState::InvalidValues
    );

    let after_text = set_value(&before_text, "status", "active");
    assert_eq!(extract_body(&after_text), body_before);

    let outcome = write_note(dir.path(), &note_before, &after_text, &schema).unwrap();
    assert_eq!(outcome, WriteOutcome::Written);

    let note_after = read_note(dir.path(), &dst).unwrap();
    assert_eq!(classify_note(&note_after, &schema).state, NoteState::Ok);
}

#[test]
fn patches_windows_endings_and_preserves_crlf_and_body_byte_for_byte() {
    let rel = "02 Notes/Windows Endings.md";
    let (dir, dst) = copy_sample_to_temp(rel);
    let schema = load_from_vault(sample_vault()).unwrap();

    let before_text = fs::read_to_string(&dst).unwrap();
    let body_before = extract_body(&before_text).to_owned();
    let note_before = read_note(dir.path(), &dst).unwrap();
    assert_eq!(note_before.line_ending, LineEnding::CrLf);

    let updated = set_value(&before_text, "status", "done");
    let updated = add_key(&updated, "completed", "2026-12-02");

    // Body untouched byte-for-byte
    assert_eq!(extract_body(&updated), body_before);
    // Every `\n` must be preceded by `\r` (CRLF preserved throughout)
    let bytes = updated.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'\n' {
            assert!(i > 0 && bytes[i - 1] == b'\r', "found bare LF at byte {i}");
        }
    }

    let outcome = write_note(dir.path(), &note_before, &updated, &schema).unwrap();
    assert_eq!(outcome, WriteOutcome::Written);

    let note_after = read_note(dir.path(), &dst).unwrap();
    assert_eq!(note_after.line_ending, LineEnding::CrLf);
    assert_eq!(classify_note(&note_after, &schema).state, NoteState::Ok);
    assert_eq!(
        note_after.frontmatter.as_ref().unwrap().get_str("status"),
        Some("done")
    );
    assert_eq!(
        note_after
            .frontmatter
            .as_ref()
            .unwrap()
            .get_str("completed"),
        Some("2026-12-02")
    );
}
