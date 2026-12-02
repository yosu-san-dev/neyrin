use std::fs;
use std::path::{Path, PathBuf};

use schema_engine::{
    FolderMode, FolderRule, Schema, default_schema, load_from_path, load_from_vault,
};
use tempfile::TempDir;
use vault_core::{
    Catalog, VaultError, WriteOutcome, generate_folder_index, index_note_name, natural_cmp,
    render_folder_index, scan_vault, strip_number_prefix,
};

fn sample_vault() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/vault")
}

fn full_schema() -> Schema {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/full_schema.json");
    load_from_path(&path).expect("samples/full_schema.json fixture should load")
}

fn folder_rule(mode: FolderMode, generate_index: bool) -> FolderRule {
    FolderRule {
        mode,
        color: None,
        generate_index,
    }
}

fn write_note(vault: &Path, rel_path: &str, content: &str) {
    let path = vault.join(rel_path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn catalog_of(vault: &Path, schema: &Schema) -> Catalog {
    Catalog::from_scan(scan_vault(vault, schema).unwrap())
}

#[test]
fn natural_sort_orders_numbers_numerically() {
    let mut items = vec!["S10", "S2", "S1", "S20", "S3"];
    items.sort_by(|a, b| natural_cmp(a, b));
    assert_eq!(items, vec!["S1", "S2", "S3", "S10", "S20"]);

    let mut chapters = vec!["Chapter 10", "chapter 2", "Chapter 1"];
    chapters.sort_by(|a, b| natural_cmp(a, b));
    assert_eq!(chapters, vec!["Chapter 1", "chapter 2", "Chapter 10"]);
}

#[test]
fn renders_exact_expected_index_for_sample_projects_folder() {
    let vault = sample_vault();
    let schema = load_from_vault(&vault).expect("sample schema should load");
    let scan = scan_vault(&vault, &schema).expect("scan should succeed");
    let catalog = Catalog::from_scan(scan);

    let rendered = render_folder_index("01 Projects", &catalog, &schema);
    let expected = "\
---
type: index
scope: 01 Projects
generated: true
tags: []
---

> Written by Neyrin — do not edit by hand.

- [[Good Project]]
- [[Missing Keys]]
- [[Wrong Status]]
";

    assert_eq!(rendered, expected);
}

#[test]
fn generates_index_with_descriptions_subfolders_skips_self_and_writes_once() {
    let dir = TempDir::new().expect("create temp vault");
    let vault = dir.path();

    let projects = vault.join("01 Projects");
    let sub_a = projects.join("S10 Later");
    let sub_b = projects.join("S2 Early");
    fs::create_dir_all(&sub_a).unwrap();
    fs::create_dir_all(&sub_b).unwrap();

    fs::write(
        projects.join("Alpha.md"),
        "---\ntype: project\nstatus: active\ndescription: First project\ntags: [code]\n---\n",
    )
    .unwrap();
    fs::write(
        projects.join("Beta.md"),
        "---\ntype: project\nstatus: idea\ntags: [code]\n---\n",
    )
    .unwrap();
    fs::write(sub_a.join("Note.md"), "---\ntype: note\ntags: []\n---\n").unwrap();
    fs::write(sub_b.join("Note.md"), "---\ntype: note\ntags: []\n---\n").unwrap();

    // The full fixture lists `projects` as a folder tag, so the index gets `tags: [projects]`.
    let mut schema = full_schema();
    schema.folders.insert(
        "01 Projects".to_owned(),
        folder_rule(FolderMode::Normal, true),
    );

    // First run writes the index note
    let scan1 = scan_vault(vault, &schema).unwrap();
    let catalog1 = Catalog::from_scan(scan1);
    let first = generate_folder_index(vault, "01 Projects", &catalog1, &schema)
        .expect("first index generation should succeed");

    // The number prefix is dropped, matching the vault's `00 Projects Index`.
    assert_eq!(first.rel_path, "01 Projects/00 Projects Index.md");
    assert_eq!(first.outcome, WriteOutcome::Written);

    let expected = "\
---
type: index
scope: 01 Projects
generated: true
tags: [projects]
---

> Written by Neyrin — do not edit by hand.

- [[Alpha]] - First project
- [[Beta]]
- [[00 S2 Early Index]]
- [[00 S10 Later Index]]
";
    assert_eq!(first.content, expected);

    // Second run rescans (now seeing the generated index itself), skips self, and does not rewrite
    let scan2 = scan_vault(vault, &schema).unwrap();
    let catalog2 = Catalog::from_scan(scan2);
    let second = generate_folder_index(vault, "01 Projects", &catalog2, &schema)
        .expect("second index generation should succeed");

    assert_eq!(second.outcome, WriteOutcome::Unchanged);
    assert_eq!(second.content, expected);
}

#[test]
fn refuses_folders_without_generate_index_enabled() {
    let dir = TempDir::new().expect("create temp vault");
    let vault = dir.path();
    fs::create_dir_all(vault.join("02 Notes")).unwrap();

    let schema = default_schema();
    let scan = scan_vault(vault, &schema).unwrap();
    let catalog = Catalog::from_scan(scan);

    let err = generate_folder_index(vault, "02 Notes", &catalog, &schema)
        .expect_err("folder without generate_index: true must be refused");
    assert!(matches!(err, VaultError::ProtectedPath { .. }));
}

#[test]
fn strips_number_prefix_only_when_followed_by_a_separator() {
    assert_eq!(strip_number_prefix("01 Projects"), "Projects");
    assert_eq!(strip_number_prefix("11 Vaults Systems"), "Vaults Systems");
    assert_eq!(strip_number_prefix("11-Vaults"), "Vaults");
    assert_eq!(strip_number_prefix("S2 Early"), "S2 Early");
    assert_eq!(strip_number_prefix("3D Models"), "3D Models");
    assert_eq!(strip_number_prefix("2026"), "2026");
}

#[test]
fn folders_with_the_same_name_get_parent_qualified_unique_index_names() {
    let dir = TempDir::new().unwrap();
    let vault = dir.path();
    write_note(
        vault,
        "01 Projects/Templates/A.md",
        "---\ntype: note\n---\n",
    );
    write_note(
        vault,
        "11 Vaults Systems/Templates/B.md",
        "---\ntype: note\n---\n",
    );
    write_note(vault, "01 Projects/Plans/C.md", "---\ntype: note\n---\n");

    let catalog = catalog_of(vault, &default_schema());

    assert_eq!(
        index_note_name("01 Projects", &catalog),
        "00 Projects Index"
    );
    // `Plans` exists once, so it keeps the short name.
    assert_eq!(
        index_note_name("01 Projects/Plans", &catalog),
        "00 Plans Index"
    );
    // `Templates` exists twice, so both names add their parent folder.
    assert_eq!(
        index_note_name("01 Projects/Templates", &catalog),
        "00 Projects Templates Index"
    );
    assert_eq!(
        index_note_name("11 Vaults Systems/Templates", &catalog),
        "00 Vaults Systems Templates Index"
    );
}

#[test]
fn links_only_subfolders_with_an_index_and_lists_the_rest_as_text() {
    let dir = TempDir::new().unwrap();
    let vault = dir.path();
    write_note(vault, "01 Projects/Alpha.md", "---\ntype: project\n---\n");
    write_note(vault, "01 Projects/Indexed/A.md", "---\ntype: note\n---\n");
    write_note(vault, "01 Projects/Plain/B.md", "---\ntype: note\n---\n");
    write_note(vault, "01 Projects/.trash/C.md", "---\ntype: note\n---\n");

    let mut schema = default_schema();
    schema.folders.insert(
        "01 Projects".to_owned(),
        folder_rule(FolderMode::Normal, true),
    );
    schema.folders.insert(
        "01 Projects/Plain".to_owned(),
        folder_rule(FolderMode::Normal, false),
    );

    let rendered = render_folder_index("01 Projects", &catalog_of(vault, &schema), &schema);

    assert!(rendered.contains("- [[00 Indexed Index]]\n"));
    assert!(rendered.contains("- Plain/\n"));
    assert!(!rendered.contains("[[00 Plain Index]]"));
    // Dot-folders are never listed.
    assert!(!rendered.contains("trash"));
}

#[test]
fn refuses_to_overwrite_a_hand_written_note_at_the_index_path() {
    let dir = TempDir::new().unwrap();
    let vault = dir.path();
    let hand_written = "---\ntype: index\nscope: 01 Projects\ntags: []\n---\n\nMy own notes.\n";
    write_note(vault, "01 Projects/Alpha.md", "---\ntype: project\n---\n");
    write_note(vault, "01 Projects/00 Projects Index.md", hand_written);

    let mut schema = default_schema();
    schema.folders.insert(
        "01 Projects".to_owned(),
        folder_rule(FolderMode::Normal, true),
    );

    let err = generate_folder_index(vault, "01 Projects", &catalog_of(vault, &schema), &schema)
        .expect_err("a note without `generated: true` must not be overwritten");
    assert!(matches!(err, VaultError::NotGenerated { .. }));
    assert_eq!(
        fs::read_to_string(vault.join("01 Projects/00 Projects Index.md")).unwrap(),
        hand_written
    );
}

#[test]
fn refuses_when_another_note_already_uses_the_index_name() {
    let dir = TempDir::new().unwrap();
    let vault = dir.path();
    write_note(vault, "01 Projects/Alpha.md", "---\ntype: project\n---\n");
    write_note(
        vault,
        "02 Notes/00 Projects Index.md",
        "---\ntype: note\n---\n",
    );

    let mut schema = default_schema();
    schema.folders.insert(
        "01 Projects".to_owned(),
        folder_rule(FolderMode::Normal, true),
    );

    let err = generate_folder_index(vault, "01 Projects", &catalog_of(vault, &schema), &schema)
        .expect_err("a duplicate note name must be refused");
    assert!(
        matches!(err, VaultError::NameConflict { ref existing, .. } if existing == "02 Notes/00 Projects Index.md")
    );
    assert!(!vault.join("01 Projects/00 Projects Index.md").exists());
}
