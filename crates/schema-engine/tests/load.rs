use std::path::Path;

use schema_engine::{
    SchemaError, default_schema, load_from_path, load_from_str, load_from_vault, to_pretty_json,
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
fn index_without_optional_keys() {
    let schema = load_from_str(SAMPLE).expect("sample should load");

    // Check that `index` has an empty `optional_keys`
    let index = &schema.types["index"];
    assert_eq!(index.optional_keys, Vec::<String>::new());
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
fn loads_default_json_from_path_and_matches_default_schema() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/default.json");
    let from_disk = load_from_path(&path).expect("samples/default.json should load from disk");
    assert_eq!(from_disk, default_schema());
}

#[test]
fn missing_file_returns_io_error() {
    let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("does-not-exist.json");
    let err = load_from_path(&missing).expect_err("missing file should fail");
    assert!(matches!(err, SchemaError::Io { .. }));
}
