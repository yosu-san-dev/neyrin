use std::fs;
use std::path::{Path, PathBuf};

use schema_engine::{FolderMode, FolderRule, default_schema, load_from_vault};
use tempfile::TempDir;
use vault_core::{
    Catalog, VaultError, WriteOutcome, generate_folder_index, natural_cmp, render_folder_index,
    scan_vault,
};

fn sample_vault() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/vault")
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

    let mut schema = default_schema();
    schema.folders.insert(
        "01 Projects".to_owned(),
        FolderRule {
            mode: FolderMode::Normal,
            color: None,
            generate_index: true,
        },
    );

    // First run writes the index note
    let scan1 = scan_vault(vault, &schema).unwrap();
    let catalog1 = Catalog::from_scan(scan1);
    let first = generate_folder_index(vault, "01 Projects", &catalog1, &schema)
        .expect("first index generation should succeed");

    assert_eq!(first.rel_path, "01 Projects/00 01 Projects Index.md");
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
