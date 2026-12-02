//! Validation of the schema rulebook itself (not individual notes).
//!
//! Every rule is checked in a single pass so callers receive the full list of
//! issues rather than fixing one error at a time.

use std::collections::BTreeSet;

use crate::error::{SchemaError, SchemaIssue};
use crate::model::{FieldDef, FolderMode, NoteType, Schema};

/// Schema format version supported by this build of `schema-engine`.
pub const CURRENT_VERSION: u32 = 1;

/// Validates a loaded [`Schema`] for version compatibility and internal consistency.
///
/// # Errors
///
/// Returns [`SchemaError::UnsupportedVersion`] if `schema.version` does not match
/// [`CURRENT_VERSION`], or [`SchemaError::InvalidSchema`] containing every problem
/// found across types, fields, tags, folders, and exclusions.
pub fn validate_schema(schema: &Schema) -> Result<(), SchemaError> {
    if schema.version != CURRENT_VERSION {
        return Err(SchemaError::UnsupportedVersion {
            found: schema.version,
            expected: CURRENT_VERSION,
        });
    }

    let mut issues = Vec::new();

    validate_types(schema, &mut issues);
    validate_tags(schema, &mut issues);
    validate_folders(schema, &mut issues);
    validate_lists(schema, &mut issues);

    if issues.is_empty() {
        Ok(())
    } else {
        Err(SchemaError::InvalidSchema(issues))
    }
}

/// Checks whether `color` is a valid `#RGB` or `#RRGGBB` hex color.
#[must_use]
pub fn is_valid_hex_color(color: &str) -> bool {
    let Some(hex) = color.strip_prefix('#') else {
        return false;
    };
    (hex.len() == 3 || hex.len() == 6) && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

fn validate_types(schema: &Schema, issues: &mut Vec<SchemaIssue>) {
    for (type_name, note_type) in &schema.types {
        if type_name.trim().is_empty() {
            issues.push(SchemaIssue::new("types", "type name must not be empty"));
            continue;
        }

        validate_note_type(type_name, note_type, issues);
    }
}

fn validate_note_type(type_name: &str, note_type: &NoteType, issues: &mut Vec<SchemaIssue>) {
    if !is_valid_hex_color(&note_type.color) {
        issues.push(SchemaIssue::new(
            format!("types.{type_name}.color"),
            format!(
                "invalid hex color {:?} (expected #RGB or #RRGGBB)",
                note_type.color
            ),
        ));
    }

    let required = collect_unique_keys(
        &note_type.required_keys,
        &format!("types.{type_name}.required_keys"),
        issues,
    );
    let optional = collect_unique_keys(
        &note_type.optional_keys,
        &format!("types.{type_name}.optional_keys"),
        issues,
    );

    for key in required.intersection(&optional) {
        issues.push(SchemaIssue::new(
            format!("types.{type_name}.optional_keys"),
            format!("key {key:?} cannot be both required and optional"),
        ));
    }

    let declared_keys: BTreeSet<&str> = required.union(&optional).copied().collect();

    for (field_name, field_def) in &note_type.fields {
        validate_field_def(
            type_name,
            field_name,
            field_def,
            note_type,
            &declared_keys,
            issues,
        );
    }

    for folder in &note_type.folders {
        if folder.trim().is_empty() {
            issues.push(SchemaIssue::new(
                format!("types.{type_name}.folders"),
                "folder entry must not be empty",
            ));
        }
    }
}

fn collect_unique_keys<'a>(
    keys: &'a [String],
    path: &str,
    issues: &mut Vec<SchemaIssue>,
) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    for key in keys {
        if key.trim().is_empty() {
            issues.push(SchemaIssue::new(path, "key name must not be empty"));
        } else if !seen.insert(key.as_str()) {
            issues.push(SchemaIssue::new(path, format!("duplicate key {key:?}")));
        }
    }
    seen
}

fn validate_field_def(
    type_name: &str,
    field_name: &str,
    field_def: &FieldDef,
    note_type: &NoteType,
    declared_keys: &BTreeSet<&str>,
    issues: &mut Vec<SchemaIssue>,
) {
    if field_name.trim().is_empty() {
        issues.push(SchemaIssue::new(
            format!("types.{type_name}.fields"),
            "field name must not be empty",
        ));
        return;
    }

    if !declared_keys.contains(field_name) {
        issues.push(SchemaIssue::new(
            format!("types.{type_name}.fields.{field_name}"),
            "field is defined in `fields` but not listed in `required_keys` or `optional_keys`",
        ));
    }

    let mut seen_values = BTreeSet::new();
    for value in &field_def.allowed_values {
        if value.trim().is_empty() {
            issues.push(SchemaIssue::new(
                format!("types.{type_name}.fields.{field_name}.allowed_values"),
                "allowed_values must not contain blank entries",
            ));
        } else if !seen_values.insert(value.as_str()) {
            issues.push(SchemaIssue::new(
                format!("types.{type_name}.fields.{field_name}.allowed_values"),
                format!("duplicate allowed value {value:?}"),
            ));
        }
    }

    if let Some(cond) = &field_def.required_when {
        let cond_path = format!("types.{type_name}.fields.{field_name}.required_when");
        if cond.field.trim().is_empty() {
            issues.push(SchemaIssue::new(
                &cond_path,
                "condition field must not be empty",
            ));
        } else if cond.field == field_name {
            issues.push(SchemaIssue::new(
                &cond_path,
                "field cannot depend on itself",
            ));
        } else if !declared_keys.contains(cond.field.as_str()) {
            issues.push(SchemaIssue::new(
                &cond_path,
                format!("condition references unknown sibling key {:?}", cond.field),
            ));
        } else if let Some(sibling) = note_type.fields.get(&cond.field)
            && !sibling.allowed_values.is_empty()
            && !sibling.allowed_values.contains(&cond.equals)
        {
            issues.push(SchemaIssue::new(
                &cond_path,
                format!(
                    "condition value {:?} is not in {:?}.allowed_values",
                    cond.equals, cond.field
                ),
            ));
        }
    }
}

fn validate_tags(schema: &Schema, issues: &mut Vec<SchemaIssue>) {
    let folder = collect_valid_tags(&schema.tags.folder_tags, "tags.folder_tags", issues);
    let role = collect_valid_tags(&schema.tags.role_tags, "tags.role_tags", issues);
    let forbidden = collect_valid_tags(&schema.tags.forbidden_tags, "tags.forbidden_tags", issues);

    let mut topical = BTreeSet::new();
    for tag in schema.tags.topical_tags.keys() {
        if tag.trim().is_empty() {
            issues.push(SchemaIssue::new(
                "tags.topical_tags",
                "tag name must not be empty",
            ));
        } else if tag.chars().any(char::is_whitespace) {
            issues.push(SchemaIssue::new(
                format!("tags.topical_tags.{tag}"),
                "tag name must not contain whitespace",
            ));
        } else {
            topical.insert(tag.as_str());
        }
    }

    for tag in folder.intersection(&topical) {
        issues.push(SchemaIssue::new(
            "tags.folder_tags",
            format!("tag {tag:?} cannot be both a folder tag and a topical tag"),
        ));
    }

    for tag in forbidden.intersection(&folder) {
        issues.push(SchemaIssue::new(
            "tags.forbidden_tags",
            format!("tag {tag:?} is listed in both forbidden_tags and folder_tags"),
        ));
    }
    for tag in forbidden.intersection(&topical) {
        issues.push(SchemaIssue::new(
            "tags.forbidden_tags",
            format!("tag {tag:?} is listed in both forbidden_tags and topical_tags"),
        ));
    }
    for tag in forbidden.intersection(&role) {
        issues.push(SchemaIssue::new(
            "tags.forbidden_tags",
            format!("tag {tag:?} is listed in both forbidden_tags and role_tags"),
        ));
    }
}

fn collect_valid_tags<'a>(
    tags: &'a [String],
    path: &str,
    issues: &mut Vec<SchemaIssue>,
) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    for tag in tags {
        if tag.trim().is_empty() {
            issues.push(SchemaIssue::new(path, "tag name must not be empty"));
        } else if tag.chars().any(char::is_whitespace) {
            issues.push(SchemaIssue::new(
                path,
                format!("tag {tag:?} must not contain whitespace"),
            ));
        } else if !seen.insert(tag.as_str()) {
            issues.push(SchemaIssue::new(path, format!("duplicate tag {tag:?}")));
        }
    }
    seen
}

fn validate_folders(schema: &Schema, issues: &mut Vec<SchemaIssue>) {
    for (folder_path, rule) in &schema.folders {
        if folder_path.trim().is_empty() {
            issues.push(SchemaIssue::new("folders", "folder path must not be empty"));
            continue;
        }

        if let Some(color) = &rule.color
            && !is_valid_hex_color(color)
        {
            issues.push(SchemaIssue::new(
                format!("folders.{folder_path}.color"),
                format!("invalid hex color {color:?} (expected #RGB or #RRGGBB)"),
            ));
        }

        if rule.generate_index && rule.mode != FolderMode::Normal {
            issues.push(SchemaIssue::new(
                format!("folders.{folder_path}.generate_index"),
                "cannot generate an index in a read-only or hidden folder",
            ));
        }
    }
}

fn validate_lists(schema: &Schema, issues: &mut Vec<SchemaIssue>) {
    for path in &schema.excluded_paths {
        if path.trim().is_empty() {
            issues.push(SchemaIssue::new(
                "excluded_paths",
                "excluded path must not be empty",
            ));
        }
    }

    for key in &schema.plugin_keys {
        if key.trim().is_empty() {
            issues.push(SchemaIssue::new(
                "plugin_keys",
                "plugin key must not be empty",
            ));
        }
    }
}
