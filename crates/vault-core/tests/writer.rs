use std::fs;
use std::thread;
use std::time::Duration;

use schema_engine::{FolderMode, FolderRule, default_schema};
use tempfile::TempDir;
use vault_core::{VaultError, WriteOutcome, read_note, write_generated_file, write_note};

#[test]
fn atomic_write_replaces_existing_file_and_leaves_no_temp_file() {
    let dir = TempDir::new().expect("create temp vault");
    let vault = dir.path();
    let folder = vault.join("01 Projects");
    fs::create_dir_all(&folder).unwrap();

    let note_path = folder.join("Good Project.md");
    let original = "---\ntype: project\nstatus: idea\ntags: [code]\n---\n\nBody.\n";
    fs::write(&note_path, original).unwrap();

    let schema = default_schema();
    let note = read_note(vault, &note_path).unwrap();

    let updated = "---\ntype: project\nstatus: active\ntags: [code]\n---\n\nBody.\n";
    let outcome = write_note(vault, &note, updated, &schema).expect("write should succeed");

    assert_eq!(outcome, WriteOutcome::Written);
    assert_eq!(fs::read_to_string(&note_path).unwrap(), updated);
    assert!(!folder.join("Good Project.md.neyrin-tmp").exists());
}

#[test]
fn refuses_write_to_read_only_folder_hidden_folder_and_protected_note() {
    let dir = TempDir::new().expect("create temp vault");
    let vault = dir.path();
    let ro_dir = vault.join("09 Attachments");
    fs::create_dir_all(&ro_dir).unwrap();

    let note_path = ro_dir.join("Protected.md");
    let original = "---\ntype: note\ntags: []\n---\nBody.\n";
    fs::write(&note_path, original).unwrap();

    let mut schema = default_schema();
    schema.folders.insert(
        "09 Attachments".to_owned(),
        FolderRule {
            mode: FolderMode::ReadOnly,
            color: None,
            generate_index: false,
        },
    );

    let note = read_note(vault, &note_path).unwrap();
    let err = write_note(vault, &note, "changed", &schema).expect_err("read-only must fail");
    assert!(matches!(err, VaultError::ProtectedPath { .. }));
    assert_eq!(fs::read_to_string(&note_path).unwrap(), original);

    // Also refuse when `note.protected` flag is set directly (e.g. plugin-owned note)
    let normal_path = vault.join("Sketch.excalidraw.md");
    fs::write(&normal_path, original).unwrap();
    let mut protected_note = read_note(vault, &normal_path).unwrap();
    protected_note.protected = true;

    let err = write_note(vault, &protected_note, "changed", &schema)
        .expect_err("protected note must fail");
    assert!(matches!(err, VaultError::ProtectedPath { .. }));
}

#[test]
fn detects_concurrent_edit_conflict() {
    let dir = TempDir::new().expect("create temp vault");
    let vault = dir.path();
    let note_path = vault.join("Conflict.md");
    fs::write(&note_path, "---\ntype: note\ntags: []\n---\nV1\n").unwrap();

    let schema = default_schema();
    let note = read_note(vault, &note_path).unwrap();

    // Simulate Obsidian editing the file after Neyrin read it.
    fs::write(
        &note_path,
        "---\ntype: note\ntags: []\n---\nV2 from Obsidian!\n",
    )
    .unwrap();

    let err = write_note(
        vault,
        &note,
        "---\ntype: note\ntags: []\n---\nV3\n",
        &schema,
    )
    .expect_err("concurrent change must produce conflict");
    assert!(matches!(err, VaultError::WriteConflict { .. }));
}

#[test]
fn identical_content_does_not_rewrite_or_change_mtime() {
    let dir = TempDir::new().expect("create temp vault");
    let vault = dir.path();
    let note_path = vault.join("Unchanged.md");
    let content = "---\ntype: note\ntags: []\n---\nSame bytes.\n";
    fs::write(&note_path, content).unwrap();

    let schema = default_schema();
    let note = read_note(vault, &note_path).unwrap();
    let mtime_before = fs::metadata(&note_path).unwrap().modified().unwrap();

    thread::sleep(Duration::from_millis(50));

    let outcome = write_note(vault, &note, content, &schema).expect("no-op write should succeed");
    let mtime_after = fs::metadata(&note_path).unwrap().modified().unwrap();

    assert_eq!(outcome, WriteOutcome::Unchanged);
    assert_eq!(mtime_before, mtime_after);
}

#[test]
fn write_generated_file_creates_new_file_and_skips_when_unchanged() {
    let dir = TempDir::new().expect("create temp vault");
    let vault = dir.path();
    let folder = vault.join("01 Projects");
    fs::create_dir_all(&folder).unwrap();

    let schema = default_schema();
    let index_content = "---\ntype: index\n---\n";

    let first = write_generated_file(
        vault,
        "01 Projects/00 Projects Index.md",
        index_content,
        &schema,
    )
    .expect("first write should create file");
    assert_eq!(first, WriteOutcome::Written);

    let second = write_generated_file(
        vault,
        "01 Projects/00 Projects Index.md",
        index_content,
        &schema,
    )
    .expect("second write should be unchanged");
    assert_eq!(second, WriteOutcome::Unchanged);
}

#[test]
fn write_generated_file_replaces_generated_files_but_never_hand_written_ones() {
    let dir = TempDir::new().expect("create temp vault");
    let vault = dir.path();
    fs::create_dir_all(vault.join("01 Projects")).unwrap();
    let schema = default_schema();
    let rel_path = "01 Projects/00 Projects Index.md";
    let full_path = vault.join(rel_path);

    // A previously generated file is replaced.
    fs::write(&full_path, "---\ntype: index\ngenerated: true\n---\nold\n").unwrap();
    let new_content = "---\ntype: index\ngenerated: true\n---\nnew\n";
    let outcome = write_generated_file(vault, rel_path, new_content, &schema).unwrap();
    assert_eq!(outcome, WriteOutcome::Written);
    assert_eq!(fs::read_to_string(&full_path).unwrap(), new_content);

    // Hand-written files are refused: no frontmatter, `generated: false`, or quoted "true".
    for hand_written in [
        "Just my notes.\n",
        "---\ntype: index\ngenerated: false\n---\n",
        "---\ntype: index\ngenerated: \"true\"\n---\n",
    ] {
        fs::write(&full_path, hand_written).unwrap();
        let err = write_generated_file(vault, rel_path, new_content, &schema)
            .expect_err("hand-written file must not be overwritten");
        assert!(matches!(err, VaultError::NotGenerated { .. }));
        assert_eq!(fs::read_to_string(&full_path).unwrap(), hand_written);
    }
}

#[test]
fn write_generated_file_refuses_dot_folders() {
    let dir = TempDir::new().expect("create temp vault");
    let vault = dir.path();
    fs::create_dir_all(vault.join(".trash")).unwrap();

    let err = write_generated_file(vault, ".trash/00 Index.md", "x", &default_schema())
        .expect_err("dot-folders are hidden and never written");
    assert!(matches!(err, VaultError::ProtectedPath { .. }));
}
