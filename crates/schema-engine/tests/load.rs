use std::path::Path;

use schema_engine::{
    SchemaError, TagTaxonomy, default_schema, load_from_path, load_from_str, load_from_vault,
    to_pretty_json,
};

const SAMPLE: &str = include_str!("../../../samples/vault/.neyrin/schema.json");

#[test]
fn sample_loads() {
    let schema = load_from_str(SAMPLE).expect("sample should load");

    // Check that `project` has 5 allowed_values for `status`
    let project = &schema.types["project"];
    let status_field = &project.fields["status"];
    assert_eq!(status_field.allowed_values.len(), 5);
}

#[test]
fn index_lists_generated_as_optional_key() {
    let schema = load_from_str(SAMPLE).expect("sample should load");

    // Generated index notes carry `generated: true`, so it must be a known key.
    let index = &schema.types["index"];
    assert_eq!(index.optional_keys, vec!["generated".to_owned()]);
}

#[test]
fn misspelled_key_rejected() {
    let bad_json = r##"{
        "version": 1,
        "types": {
            "note": {
                "color": "#112233",
                "description": "Notes",
                "required_keys": ["tags"],
                "optional_key": ["date"]
            }
        }
    }"##;

    let err = load_from_str(bad_json).expect_err("misspelled key should be rejected");
    assert!(matches!(err, SchemaError::Json(_)));
}

#[test]
fn default_schema_round_trips_through_pretty_json() {
    let original = default_schema();
    let json = to_pretty_json(&original).expect("default schema should serialize");
    let reloaded = load_from_str(&json).expect("serialized default schema should load");
    assert_eq!(original, reloaded);
}

#[test]
fn loads_schema_from_sample_vault_on_disk() {
    let vault_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/vault");
    let schema = load_from_vault(&vault_root).expect("samples/vault/.neyrin/schema.json loads");
    assert!(schema.types.contains_key("project"));
    assert!(schema.types.contains_key("index"));
}

#[test]
fn minimal_default_has_no_types_or_tags_and_hides_dot_folders() {
    let schema = default_schema();
    assert!(schema.types.is_empty());
    assert_eq!(schema.tags, TagTaxonomy::default());
    assert!(schema.folders.contains_key(".obsidian"));
    assert!(schema.folders.contains_key(".neyrin"));
}

#[test]
fn full_schema_fixture_loads_from_path() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/full_schema.json");
    let schema = load_from_path(&path).expect("samples/full_schema.json should load from disk");
    assert!(
        schema.types["index"]
            .optional_keys
            .contains(&"generated".to_owned())
    );
}

#[test]
fn missing_file_returns_io_error() {
    let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("does-not-exist.json");
    let err = load_from_path(&missing).expect_err("missing file should fail");
    assert!(matches!(err, SchemaError::Io { .. }));
}
