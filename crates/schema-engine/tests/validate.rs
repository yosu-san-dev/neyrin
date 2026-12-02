use schema_engine::{
    CURRENT_VERSION, SchemaError, SchemaIssue, default_schema, load_from_str, validate_schema,
};

const FULL_SCHEMA: &str = include_str!("../../../samples/full_schema.json");

fn expect_issues(json: &str) -> Vec<SchemaIssue> {
    let err = load_from_str(json).expect_err("schema should fail validation");
    match err {
        SchemaError::InvalidSchema(issues) => issues,
        other => panic!("expected SchemaError::InvalidSchema, got {other:?}"),
    }
}

#[test]
fn default_schema_is_valid() {
    validate_schema(&default_schema()).expect("default schema must pass validation");
}

#[test]
fn full_schema_fixture_is_valid_and_covers_all_24_legend_types() {
    let schema = load_from_str(FULL_SCHEMA).expect("full schema fixture must load");
    validate_schema(&schema).expect("full schema fixture must pass validation");
    assert_eq!(schema.types.len(), 24);
}

#[test]
fn rejects_unsupported_version() {
    let json = r#"{ "version": 99, "types": {} }"#;
    let err = load_from_str(json).expect_err("unsupported version must fail");
    assert!(matches!(
        err,
        SchemaError::UnsupportedVersion {
            found: 99,
            expected: CURRENT_VERSION
        }
    ));
}

#[test]
fn rejects_invalid_hex_color() {
    let json = r#"{
        "version": 1,
        "types": {
            "note": {
                "color": "blue",
                "description": "Personal notes",
                "required_keys": ["tags"]
            }
        }
    }"#;

    let issues = expect_issues(json);
    assert!(issues.iter().any(|i| i.path == "types.note.color"));
}

#[test]
fn rejects_empty_type_name() {
    let json = r##"{
        "version": 1,
        "types": {
            "   ": {
                "color": "#112233",
                "description": "Blank name",
                "required_keys": ["tags"]
            }
        }
    }"##;

    let issues = expect_issues(json);
    assert!(issues.iter().any(|i| i.path == "types"));
}

#[test]
fn rejects_duplicate_and_blank_required_keys() {
    let json = r##"{
        "version": 1,
        "types": {
            "note": {
                "color": "#112233",
                "description": "Notes",
                "required_keys": ["tags", "tags", ""]
            }
        }
    }"##;

    let issues = expect_issues(json);
    let req_issues: Vec<_> = issues
        .iter()
        .filter(|i| i.path == "types.note.required_keys")
        .collect();
    assert_eq!(req_issues.len(), 2);
}

#[test]
fn rejects_key_in_both_required_and_optional() {
    let json = r##"{
        "version": 1,
        "types": {
            "project": {
                "color": "#4A90D9",
                "description": "Projects",
                "required_keys": ["tags", "status"],
                "optional_keys": ["status", "repo"]
            }
        }
    }"##;

    let issues = expect_issues(json);
    assert!(
        issues
            .iter()
            .any(|i| i.path == "types.project.optional_keys"
                && i.message.contains("both required and optional"))
    );
}

#[test]
fn rejects_field_not_listed_in_required_or_optional_keys() {
    let json = r##"{
        "version": 1,
        "types": {
            "project": {
                "color": "#4A90D9",
                "description": "Projects",
                "required_keys": ["tags"],
                "fields": {
                    "typo_status": {
                        "allowed_values": ["active", "done"]
                    }
                }
            }
        }
    }"##;

    let issues = expect_issues(json);
    assert!(
        issues
            .iter()
            .any(|i| i.path == "types.project.fields.typo_status")
    );
}

#[test]
fn rejects_duplicate_or_blank_allowed_values() {
    let json = r##"{
        "version": 1,
        "types": {
            "project": {
                "color": "#4A90D9",
                "description": "Projects",
                "required_keys": ["status"],
                "fields": {
                    "status": {
                        "allowed_values": ["active", "active", " "]
                    }
                }
            }
        }
    }"##;

    let issues = expect_issues(json);
    let av_issues: Vec<_> = issues
        .iter()
        .filter(|i| i.path == "types.project.fields.status.allowed_values")
        .collect();
    assert_eq!(av_issues.len(), 2);
}

#[test]
fn rejects_invalid_required_when_conditions() {
    let json = r##"{
        "version": 1,
        "types": {
            "project": {
                "color": "#4A90D9",
                "description": "Projects",
                "required_keys": ["status"],
                "optional_keys": ["completed", "self_ref", "bad_target"],
                "fields": {
                    "status": {
                        "allowed_values": ["active", "done"]
                    },
                    "completed": {
                        "required_when": { "field": "status", "equals": "finished" }
                    },
                    "self_ref": {
                        "required_when": { "field": "self_ref", "equals": "yes" }
                    },
                    "bad_target": {
                        "required_when": { "field": "nonexistent", "equals": "yes" }
                    }
                }
            }
        }
    }"##;

    let issues = expect_issues(json);
    let paths: Vec<&str> = issues.iter().map(|i| i.path.as_str()).collect();
    assert!(paths.contains(&"types.project.fields.completed.required_when"));
    assert!(paths.contains(&"types.project.fields.self_ref.required_when"));
    assert!(paths.contains(&"types.project.fields.bad_target.required_when"));
}

#[test]
fn rejects_tag_taxonomy_conflicts_and_whitespace() {
    let json = r#"{
        "version": 1,
        "types": {},
        "tags": {
            "folder_tags": ["projects", "projects", "bad folder"],
            "topical_tags": {
                "projects": { "category": "domain" },
                "bad tag": { "category": "domain" },
                "code": { "category": "code" }
            },
            "role_tags": ["mc"],
            "forbidden_tags": ["code", "mc"]
        }
    }"#;

    let issues = expect_issues(json);
    let paths: Vec<&str> = issues.iter().map(|i| i.path.as_str()).collect();
    assert!(paths.contains(&"tags.folder_tags"));
    assert!(paths.contains(&"tags.topical_tags.bad tag"));
    assert!(paths.contains(&"tags.forbidden_tags"));
}

#[test]
fn rejects_invalid_folder_rules() {
    let json = r##"{
        "version": 1,
        "types": {},
        "folders": {
            "09 Attachments": {
                "mode": "read-only",
                "color": "#ZZZZZZ",
                "generate_index": true
            },
            ".obsidian": {
                "mode": "hidden",
                "generate_index": true
            }
        }
    }"##;

    let issues = expect_issues(json);
    let paths: Vec<&str> = issues.iter().map(|i| i.path.as_str()).collect();
    assert!(paths.contains(&"folders.09 Attachments.color"));
    assert!(paths.contains(&"folders.09 Attachments.generate_index"));
    assert!(paths.contains(&"folders..obsidian.generate_index"));
}

#[test]
fn collects_multiple_issues_in_one_pass() {
    let json = r#"{
        "version": 1,
        "types": {
            "project": {
                "color": "not-hex",
                "description": "Projects",
                "required_keys": ["status"],
                "optional_keys": ["status"]
            }
        },
        "excluded_paths": [""],
        "plugin_keys": [" "]
    }"#;

    let issues = expect_issues(json);
    assert!(issues.len() >= 4);
}
