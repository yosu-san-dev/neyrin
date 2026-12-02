use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use vault_core::{LineEnding, SplitKind, VaultError, read_note};

fn sample_vault() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/vault")
}

#[test]
fn reads_good_project_note() {
    let vault = sample_vault();
    let path = vault.join("01 Projects").join("Good Project.md");
    let note = read_note(&vault, &path).expect("Good Project.md should read");

    assert_eq!(note.rel_path, "01 Projects/Good Project.md");
    assert_eq!(note.name, "Good Project");
    assert!(note.size > 0);
    assert!(note.modified.is_some());
    assert_eq!(note.line_ending, LineEnding::Lf);
    assert!(!note.has_bom);
    assert_eq!(note.split_kind, SplitKind::Valid);
    assert!(note.frontmatter.is_some());
    assert_eq!(note.yaml_error, None);
    assert_eq!(note.note_type.as_deref(), Some("project"));
    assert_eq!(note.tags, vec!["code"]);
    assert_eq!(note.description, None);
}

#[test]
fn normalizes_hash_tags_and_reads_description() {
    let vault = sample_vault();
    let path = vault.join("02 Notes").join("Described Note.md");
    let note = read_note(&vault, &path).expect("Described Note.md should read");

    assert_eq!(note.rel_path, "02 Notes/Described Note.md");
    assert_eq!(note.name, "Described Note");
    assert_eq!(note.note_type.as_deref(), Some("note"));
    assert_eq!(
        note.description.as_deref(),
        Some("A sample note with a description and hash-prefixed tags")
    );
    assert_eq!(note.tags, vec!["Rust", "Vault-Core"]);
}

#[test]
fn reads_block_list_tags_and_turkish_and_bom_and_crlf_notes() {
    let vault = sample_vault();

    let block = read_note(&vault, &vault.join("02 Notes/Block List Tags.md"))
        .expect("Block List Tags.md should read");
    assert_eq!(block.tags, vec!["writing", "craft"]);

    let turkish =
        read_note(&vault, &vault.join("02 Notes/Işık Notu.md")).expect("Işık Notu.md should read");
    assert_eq!(turkish.name, "Işık Notu");
    assert_eq!(turkish.tags, vec!["writing", "öğrenme"]);

    let crlf = read_note(&vault, &vault.join("02 Notes/Windows Endings.md"))
        .expect("Windows Endings.md should read");
    assert_eq!(crlf.line_ending, LineEnding::CrLf);

    let bom =
        read_note(&vault, &vault.join("02 Notes/Bom Note.md")).expect("Bom Note.md should read");
    assert!(bom.has_bom);
    assert_eq!(bom.split_kind, SplitKind::Valid);
}

#[test]
fn captures_split_kinds_and_yaml_errors_without_failing_read() {
    let vault = sample_vault();

    let missing = read_note(&vault, &vault.join("02 Notes/No Frontmatter.md")).unwrap();
    assert_eq!(missing.split_kind, SplitKind::Missing);
    assert!(missing.frontmatter.is_none());
    assert!(missing.yaml_error.is_none());

    let blank = read_note(&vault, &vault.join("02 Notes/Blank Line Before.md")).unwrap();
    assert_eq!(blank.split_kind, SplitKind::BlankLineBefore);

    let unclosed = read_note(&vault, &vault.join("02 Notes/Unclosed.md")).unwrap();
    assert_eq!(unclosed.split_kind, SplitKind::Unclosed);

    let bad_yaml = read_note(&vault, &vault.join("02 Notes/Invalid Yaml.md")).unwrap();
    assert_eq!(bad_yaml.split_kind, SplitKind::Valid);
    assert!(bad_yaml.frontmatter.is_none());
    assert!(bad_yaml.yaml_error.is_some());

    let dup = read_note(&vault, &vault.join("02 Notes/Duplicate Keys.md")).unwrap();
    assert_eq!(dup.split_kind, SplitKind::Valid);
    assert!(dup.frontmatter.is_none());
    assert!(
        dup.yaml_error
            .as_deref()
            .is_some_and(|msg| msg.contains("duplicate"))
    );
}

#[test]
fn returns_errors_for_missing_file_outside_vault_and_invalid_utf8() {
    let vault = sample_vault();

    let missing_err = read_note(&vault, &vault.join("02 Notes/Does Not Exist.md"))
        .expect_err("missing file must error");
    assert!(matches!(missing_err, VaultError::Io { .. }));

    let outside_err =
        read_note(&vault, Path::new("Cargo.toml")).expect_err("path outside vault root must error");
    assert!(matches!(outside_err, VaultError::PathOutsideVault { .. }));

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let temp_dir = std::env::temp_dir().join(format!("neyrin-utf8-test-{unique}"));
    fs::create_dir_all(&temp_dir).expect("create temp dir");
    let bad_file = temp_dir.join("Invalid.md");
    fs::write(&bad_file, [0xFF, 0xFE, 0x00]).expect("write invalid utf-8 bytes");

    let utf8_err = read_note(&temp_dir, &bad_file).expect_err("invalid UTF-8 must error");
    assert!(matches!(utf8_err, VaultError::InvalidUtf8 { .. }));

    let _ = fs::remove_dir_all(&temp_dir);
}
