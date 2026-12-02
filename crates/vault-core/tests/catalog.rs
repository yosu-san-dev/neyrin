use std::path::{Path, PathBuf};

use schema_engine::load_from_vault;
use vault_core::{Catalog, scan_vault};

fn sample_vault() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/vault")
}

fn sample_catalog() -> Catalog {
    let vault = sample_vault();
    let schema = load_from_vault(&vault).expect("sample vault schema should load");
    let scan = scan_vault(&vault, &schema).expect("scan should succeed");
    Catalog::from_scan(scan)
}

#[test]
fn lookups_by_path_name_folder_type_and_tag() {
    let catalog = sample_catalog();
    assert_eq!(catalog.len(), 19);
    assert!(!catalog.is_empty());

    // By path (exact and case-insensitive with Windows backslashes)
    let good = catalog
        .by_path("01 Projects/Good Project.md")
        .expect("Good Project.md should be found");
    assert_eq!(good.name, "Good Project");
    assert_eq!(catalog.by_path(r"01 projects\good project.md"), Some(good));

    // By name (lowercased)
    let by_name = catalog.by_name("good project");
    assert_eq!(by_name.len(), 1);
    assert_eq!(by_name[0].rel_path, "01 Projects/Good Project.md");

    // By folder (direct children)
    assert_eq!(catalog.by_folder("01 Projects").len(), 3);
    assert_eq!(catalog.by_folder("02 Notes").len(), 15);
    assert_eq!(catalog.by_folder("03 Drawings").len(), 1);

    // By type
    assert_eq!(catalog.by_type("project").len(), 5);
    assert_eq!(catalog.by_type("note").len(), 4);
    assert_eq!(catalog.by_type("spaceship").len(), 1);

    // By tag (with and without leading `#`)
    assert_eq!(catalog.by_tag("code").len(), 4);
    assert_eq!(catalog.by_tag("#code").len(), 4);
    assert_eq!(catalog.by_tag("writing").len(), 2);
}

#[test]
fn type_and_tag_usage_counts_match_sample_vault() {
    let catalog = sample_catalog();

    let types = catalog.type_counts();
    assert_eq!(types.get("project"), Some(&5));
    assert_eq!(types.get("note"), Some(&4));
    assert_eq!(types.get("spaceship"), Some(&1));
    assert_eq!(types.len(), 3);

    let tags = catalog.tag_counts();
    assert_eq!(tags.get("code"), Some(&4));
    assert_eq!(tags.get("writing"), Some(&2));
    assert_eq!(tags.get("craft"), Some(&1));
    assert_eq!(tags.get("meta"), Some(&1));
    assert_eq!(tags.get("öğrenme"), Some(&1));
    assert_eq!(tags.get("rust"), Some(&1));
    assert_eq!(tags.get("vault-core"), Some(&1));
    assert_eq!(tags.get("excalidraw"), Some(&1));
}

fn full_schema() -> schema_engine::Schema {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/full_schema.json");
    schema_engine::load_from_path(&path).expect("samples/full_schema.json fixture should load")
}

#[test]
fn undefined_tags_finds_missing_legend_tags_and_skips_protected_notes() {
    let catalog = sample_catalog();
    let legend = full_schema();

    let undefined = catalog.undefined_tags(&legend);
    assert_eq!(undefined.get("öğrenme"), Some(&1));
    assert_eq!(undefined.get("rust"), Some(&1));
    assert_eq!(undefined.get("vault-core"), Some(&1));

    // Defined tags are not flagged
    assert!(!undefined.contains_key("code"));
    assert!(!undefined.contains_key("writing"));
    assert!(!undefined.contains_key("meta"));

    // Protected plugin note tag (`excalidraw`) is skipped
    assert!(!undefined.contains_key("excalidraw"));
}
