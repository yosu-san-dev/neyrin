use std::path::{Path, PathBuf};

use schema_engine::{FolderMode, FolderRule, load_from_vault};
use vault_core::{SplitKind, scan_vault};

fn sample_vault() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/vault")
}

#[test]
fn scans_sample_vault_skips_hidden_protects_excalidraw_and_counts_other_files() {
    let vault = sample_vault();
    let schema = load_from_vault(&vault).expect("sample vault schema should load");
    let scan = scan_vault(&vault, &schema).expect("scan should succeed");

    assert!(
        scan.failures.is_empty(),
        "unexpected failures: {:?}",
        scan.failures
    );
    // `image.png` is the only non-.md file outside hidden folders (.neyrin is hidden)
    assert_eq!(scan.other_files, 1);

    // No note from `.obsidian/` or `.neyrin/` may appear
    assert!(
        scan.notes
            .iter()
            .all(|n| !n.rel_path.starts_with(".obsidian/") && !n.rel_path.starts_with(".neyrin/"))
    );

    // Every expected sample note is found (3 in 01 Projects + 15 in 02 Notes + 1 in 03 Drawings = 19)
    assert_eq!(scan.notes.len(), 19);

    let excalidraw = scan
        .notes
        .iter()
        .find(|n| n.rel_path == "03 Drawings/Sketch.excalidraw.md")
        .expect("Sketch.excalidraw.md should be scanned");
    assert!(excalidraw.protected);

    let good = scan
        .notes
        .iter()
        .find(|n| n.rel_path == "01 Projects/Good Project.md")
        .expect("Good Project.md should be scanned");
    assert!(!good.protected);
    assert_eq!(good.split_kind, SplitKind::Valid);
}

#[test]
fn marks_read_only_and_excluded_notes_as_protected() {
    let vault = sample_vault();
    let mut schema = load_from_vault(&vault).expect("sample vault schema should load");
    schema.folders.insert(
        "01 Projects".to_owned(),
        FolderRule {
            mode: FolderMode::ReadOnly,
            color: None,
            generate_index: false,
        },
    );
    schema
        .excluded_paths
        .push("02 Notes/No Frontmatter.md".to_owned());

    let scan = scan_vault(&vault, &schema).expect("scan should succeed");

    let good = scan
        .notes
        .iter()
        .find(|n| n.rel_path == "01 Projects/Good Project.md")
        .unwrap();
    assert!(good.protected);

    let excluded = scan
        .notes
        .iter()
        .find(|n| n.rel_path == "02 Notes/No Frontmatter.md")
        .unwrap();
    assert!(excluded.protected);

    let normal = scan
        .notes
        .iter()
        .find(|n| n.rel_path == "02 Notes/Işık Notu.md")
        .unwrap();
    assert!(!normal.protected);
}

#[test]
fn skips_dot_folders_not_listed_in_the_schema() {
    let dir = tempfile::TempDir::new().unwrap();
    let vault = dir.path();
    for rel in [
        "Note.md",
        ".trash/Deleted.md",
        ".git/notes.md",
        "01 Projects/.cache/x.md",
    ] {
        let path = vault.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "---\ntype: note\n---\n").unwrap();
    }

    let mut schema = schema_engine::default_schema();
    schema.folders.clear();
    let scan = scan_vault(vault, &schema).unwrap();

    let paths: Vec<&str> = scan.notes.iter().map(|n| n.rel_path.as_str()).collect();
    assert_eq!(paths, vec!["Note.md"]);
    assert_eq!(scan.other_files, 0);
}

#[test]
fn records_symlinks_instead_of_dropping_them_silently() {
    let dir = tempfile::TempDir::new().unwrap();
    let vault = dir.path();
    std::fs::write(vault.join("Real.md"), "---\ntype: note\n---\n").unwrap();

    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(vault.join("Real.md"), vault.join("Link.md"));
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_file(vault.join("Real.md"), vault.join("Link.md"));

    // Creating symlinks on Windows needs Developer Mode or admin rights.
    if linked.is_err() {
        eprintln!("skipping: cannot create symlinks on this machine");
        return;
    }

    let scan = scan_vault(vault, &schema_engine::default_schema()).unwrap();
    assert_eq!(scan.notes.len(), 1);
    assert_eq!(scan.skipped_symlinks, vec!["Link.md".to_owned()]);
}
