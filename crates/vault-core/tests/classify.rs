use std::path::{Path, PathBuf};

use schema_engine::{default_schema, load_from_vault};
use vault_core::classify::{
    is_valid_date, is_valid_month_code, is_valid_quarter_code, is_valid_scenario_ref, is_valid_url,
    is_valid_week_code, is_valid_year,
};
use vault_core::{Catalog, IssueCode, NoteState, Severity, classify_note, scan_vault};

fn sample_vault() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/vault")
}

fn scan_with_sample_schema() -> (schema_engine::Schema, Catalog) {
    let vault = sample_vault();
    let schema = load_from_vault(&vault).expect("sample vault schema should load");
    let scan = scan_vault(&vault, &schema).expect("scan should succeed");
    (schema, Catalog::from_scan(scan))
}

fn issue_codes(
    note_path: &str,
    catalog: &Catalog,
    schema: &schema_engine::Schema,
) -> (NoteState, Vec<IssueCode>) {
    let note = catalog
        .by_path(note_path)
        .unwrap_or_else(|| panic!("missing sample note {note_path}"));
    let result = classify_note(note, schema);
    let codes = result.issues.iter().map(|i| i.code).collect();
    (result.state, codes)
}

#[test]
fn classifies_every_sample_note_with_sample_schema() {
    let (schema, catalog) = scan_with_sample_schema();

    assert_eq!(
        issue_codes("01 Projects/Good Project.md", &catalog, &schema),
        (NoteState::Ok, vec![])
    );
    assert_eq!(
        issue_codes("01 Projects/Wrong Status.md", &catalog, &schema),
        (NoteState::InvalidValues, vec![IssueCode::InvalidValue])
    );
    assert_eq!(
        issue_codes("01 Projects/Missing Keys.md", &catalog, &schema),
        (NoteState::MissingKeys, vec![IssueCode::MissingKey])
    );
    assert_eq!(
        issue_codes("02 Notes/No Frontmatter.md", &catalog, &schema),
        (NoteState::NoFrontmatter, vec![IssueCode::NoFrontmatter])
    );
    assert_eq!(
        issue_codes("02 Notes/Blank Line Before.md", &catalog, &schema),
        (NoteState::BlankLineBefore, vec![IssueCode::BlankLineBefore])
    );
    assert_eq!(
        issue_codes("02 Notes/Unclosed.md", &catalog, &schema),
        (NoteState::Unclosed, vec![IssueCode::Unclosed])
    );
    assert_eq!(
        issue_codes("02 Notes/Invalid Yaml.md", &catalog, &schema),
        (NoteState::InvalidYaml, vec![IssueCode::InvalidYaml])
    );
    assert_eq!(
        issue_codes("02 Notes/Duplicate Keys.md", &catalog, &schema),
        (NoteState::InvalidYaml, vec![IssueCode::InvalidYaml])
    );
    assert_eq!(
        issue_codes("02 Notes/Unknown Type.md", &catalog, &schema),
        (NoteState::UnknownType, vec![IssueCode::UnknownType])
    );
    assert_eq!(
        issue_codes("02 Notes/Windows Endings.md", &catalog, &schema),
        (NoteState::Ok, vec![])
    );
    assert_eq!(
        issue_codes("02 Notes/Empty Frontmatter.md", &catalog, &schema),
        (NoteState::UnknownType, vec![IssueCode::UnknownType])
    );
    assert_eq!(
        issue_codes("03 Drawings/Sketch.excalidraw.md", &catalog, &schema),
        (NoteState::Protected, vec![])
    );

    // `Işık Notu.md` is a valid project with an extra `title` key -> InfoOnly
    let isik = catalog.by_path("02 Notes/Işık Notu.md").unwrap();
    let isik_res = classify_note(isik, &schema);
    assert_eq!(isik_res.state, NoteState::InfoOnly);
    assert_eq!(isik_res.issues.len(), 1);
    assert_eq!(isik_res.issues[0].code, IssueCode::UnknownKey);
    assert_eq!(isik_res.issues[0].severity, Severity::Info);
    assert_eq!(isik_res.issues[0].key.as_deref(), Some("title"));
}

#[test]
fn classifies_tags_and_unknown_keys_against_full_default_schema() {
    let vault = sample_vault();
    let schema = default_schema();
    let scan = scan_vault(&vault, &schema).expect("scan with default_schema should succeed");
    let catalog = Catalog::from_scan(scan);

    // `Described Note.md` has `tags: ["#Rust", "#Vault-Core"]` (not in legend) + extra `description` key
    let (state, codes) = issue_codes("02 Notes/Described Note.md", &catalog, &schema);
    assert_eq!(state, NoteState::TagIssues);
    assert!(codes.contains(&IssueCode::UndefinedTag));
    assert!(codes.contains(&IssueCode::UnknownKey));

    // `Block List Tags.md` has valid topical tags (`writing`, `craft`) + extra keys (`year`, `published`, `meta`)
    let (state, codes) = issue_codes("02 Notes/Block List Tags.md", &catalog, &schema);
    assert_eq!(state, NoteState::InfoOnly);
    assert!(codes.iter().all(|c| *c == IssueCode::UnknownKey));
}

#[test]
fn field_kind_format_validators_work_for_valid_and_invalid_inputs() {
    assert!(is_valid_date("2026-07-07"));
    assert!(!is_valid_date("2026-13-07"));
    assert!(!is_valid_date("2026/07/07"));

    assert!(is_valid_year("2026"));
    assert!(!is_valid_year("26"));

    assert!(is_valid_week_code("W28"));
    assert!(!is_valid_week_code("2026-W28"));
    assert!(!is_valid_week_code("W00"));

    assert!(is_valid_month_code("M07"));
    assert!(!is_valid_month_code("M13"));

    assert!(is_valid_quarter_code("Q3"));
    assert!(!is_valid_quarter_code("Q5"));

    assert!(is_valid_scenario_ref("S72 Name"));
    assert!(!is_valid_scenario_ref("S72"));
    assert!(!is_valid_scenario_ref("Name"));

    assert!(is_valid_url("https://github.com/user/repo"));
    assert!(!is_valid_url("github.com/user/repo"));
}
