use schema_engine::{FolderMode, FolderRule, default_schema};
use vault_core::{is_excluded, mode_for, normalize_path};

#[test]
fn normalizes_windows_unix_and_leading_slashes() {
    assert_eq!(
        normalize_path(r"\01 Projects\Sub\Good Project.md"),
        "01 Projects/Sub/Good Project.md"
    );
    assert_eq!(normalize_path("./02 Notes/"), "02 Notes");
    assert_eq!(normalize_path("/"), "");
}

#[test]
fn hidden_folder_inherits_to_deep_children_from_default_schema() {
    let schema = default_schema();
    assert_eq!(
        mode_for(".obsidian/plugins/x/data.json", &schema),
        FolderMode::Hidden
    );
    assert_eq!(mode_for(".neyrin/schema.json", &schema), FolderMode::Hidden);
    assert_eq!(
        mode_for("01 Projects/Good Project.md", &schema),
        FolderMode::Normal
    );
}

#[test]
fn subfolder_inherits_read_only_and_child_rule_overrides_parent() {
    let mut schema = default_schema();
    schema.folders.insert(
        "09 Attachments".to_owned(),
        FolderRule {
            mode: FolderMode::ReadOnly,
            color: None,
            generate_index: false,
        },
    );
    schema.folders.insert(
        "09 Attachments/Editable".to_owned(),
        FolderRule {
            mode: FolderMode::Normal,
            color: None,
            generate_index: false,
        },
    );

    assert_eq!(
        mode_for("09 Attachments/2026/diagram.md", &schema),
        FolderMode::ReadOnly
    );
    assert_eq!(
        mode_for("09 Attachments/Editable/note.md", &schema),
        FolderMode::Normal
    );
}

#[test]
fn folder_matching_is_case_insensitive() {
    let mut schema = default_schema();
    schema.folders.insert(
        "01 Projects".to_owned(),
        FolderRule {
            mode: FolderMode::ReadOnly,
            color: None,
            generate_index: false,
        },
    );

    assert_eq!(mode_for("01 projects", &schema), FolderMode::ReadOnly);
    assert_eq!(
        mode_for("01 PROJECTS\\Nested\\Note.md", &schema),
        FolderMode::ReadOnly
    );
}

#[test]
fn excluded_paths_match_prefixes_and_exact_files_without_false_positives() {
    let mut schema = default_schema();
    schema
        .excluded_paths
        .push("08 Echoes of The Torn/Manuscript/*".to_owned());
    schema.excluded_paths.push("AGENTS.md".to_owned());

    // Folder wildcard entry
    assert!(is_excluded(
        "08 Echoes of The Torn/Manuscript/Chapter 1.md",
        &schema
    ));
    assert!(is_excluded(
        r"08 echoes of the torn\manuscript\Act 1\Scene 1.md",
        &schema
    ));

    // Must NOT falsely match a sibling folder sharing the prefix characters
    assert!(!is_excluded(
        "08 Echoes of The Torn/Manuscript Notes/Overview.md",
        &schema
    ));

    // Exact file exclusion (case-insensitive)
    assert!(is_excluded("AGENTS.md", &schema));
    assert!(is_excluded("agents.md", &schema));
    assert!(!is_excluded("01 Projects/Good Project.md", &schema));
}

#[test]
fn every_dot_folder_is_hidden_even_without_a_schema_rule() {
    let mut schema = default_schema();
    schema.folders.clear();

    assert_eq!(mode_for(".trash/old.md", &schema), FolderMode::Hidden);
    assert_eq!(mode_for(".git/config", &schema), FolderMode::Hidden);
    assert_eq!(
        mode_for("01 Projects/.cache/x.md", &schema),
        FolderMode::Hidden
    );
    assert_eq!(mode_for("01 Projects/x.md", &schema), FolderMode::Normal);

    // A schema rule cannot make a dot-folder visible: Obsidian ignores it anyway.
    schema.folders.insert(
        ".trash".to_owned(),
        FolderRule {
            mode: FolderMode::Normal,
            color: None,
            generate_index: false,
        },
    );
    assert_eq!(mode_for(".trash/old.md", &schema), FolderMode::Hidden);
}
