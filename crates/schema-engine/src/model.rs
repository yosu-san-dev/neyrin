use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Top-level vault schema loaded from '.neyrin/schema.json'.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Schema {
    pub version: u32,
    pub types: BTreeMap<String, NoteType>, // NoteType

    #[serde(default)]
    pub tags: TagTaxonomy, // TagTaxonomy

    #[serde(default)]
    pub folders: BTreeMap<String, FolderRule>, // FolderRule

    #[serde(default)]
    pub excluded_paths: Vec<String>,

    #[serde(default)]
    pub plugin_keys: Vec<String>,
}

/// Schema definition for a single 'type' value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoteType {
    pub color: String,
    pub description: String,
    pub required_keys: Vec<String>,

    #[serde(default)]
    pub optional_keys: Vec<String>,

    #[serde(default)]
    pub fields: BTreeMap<String, FieldDef>, // FieldDef

    #[serde(default)]
    pub tag_rule: TagRule, // TagRule

    #[serde(default)]
    pub folders: Vec<String>,
}

/// Validation rule for a single frontmatter key within a [`NoteType`].
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldDef {
    #[serde(default)]
    pub kind: FieldKind, // FieldKind

    #[serde(default)]
    pub allowed_values: Vec<String>,

    #[serde(default)]
    pub allow_empty: bool,

    #[serde(default)]
    pub required_when: Option<FieldCondition>, // FieldCondition
}

/// Expected data type or vault-specific format for a frontmatter field.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FieldKind {
    #[default]
    Any,
    String,
    StringList,
    Date,
    Year,
    WeekCode,
    MonthCode,
    QuarterCode,
    ScenarioRef,
    Url,
}

/// Condition tying one field's validity to another field's value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldCondition {
    pub field: String,
    pub equals: String,
}

/// How `tags` should be validated for a given [`NoteType`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TagRule {
    #[default]
    Topical,
    ExactlyOneFolderTag,
    RoleOnly,
    Empty,
}

/// Vault-wide tag taxonomy from §3 of the Tag Legend.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TagTaxonomy {
    #[serde(default)]
    pub folder_tags: Vec<String>,

    #[serde(default)]
    pub topical_tags: BTreeMap<String, TagDef>, // TagDef

    #[serde(default)]
    pub role_tags: Vec<String>,

    #[serde(default)]
    pub forbidden_tags: Vec<String>,
}

/// Metadata for a single topical tag in the taxonomy.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TagDef {
    #[serde(default)]
    pub category: String,

    #[serde(default)]
    pub description: String,
}

/// Protection and visibility mode for a vault folder.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FolderMode {
    #[default]
    Normal,
    ReadOnly,
    Hidden,
}

/// Per-folder settings stored in the vault schema.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FolderRule {
    #[serde(default)]
    pub mode: FolderMode, // FolderMode

    #[serde(default)]
    pub color: Option<String>,

    #[serde(default)]
    pub generate_index: bool,
}
