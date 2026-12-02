use std::path::{Path, PathBuf};

use schema_engine::load_from_vault;
use vault_core::{Catalog, Fix, IssueCode, Severity, diagnose, scan_vault};

fn sample_vault() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/vault")
}

#[test]
fn doctor_report_groups_sorts_errors_first_and_suggests_safe_fixes() {
    let vault = sample_vault();
    let schema = load_from_vault(&vault).expect("sample vault schema should load");
    let scan = scan_vault(&vault, &schema).expect("scan should succeed");
    let catalog = Catalog::from_scan(scan);
    let report = diagnose(&catalog, &schema);

    assert_eq!(report.total_notes, 19);
    assert_eq!(report.protected_notes, 1);
    assert_eq!(report.ok_notes, 2); // Good Project.md + Windows Endings.md
    assert_eq!(report.entries.len(), 16);

    // Entries are sorted highest severity (Error) first down to Info.
    for pair in report.entries.windows(2) {
        assert!(pair[0].max_severity >= pair[1].max_severity);
    }

    // Blank Line Before.md gets RemoveBlankLinesBefore fix
    let blank = report
        .entries
        .iter()
        .find(|e| e.rel_path == "02 Notes/Blank Line Before.md")
        .expect("Blank Line Before.md should be in report");
    assert_eq!(blank.fixes, vec![Fix::RemoveBlankLinesBefore]);

    // Missing Keys.md gets an empty `status:` to fill in, never a guessed value
    let missing_keys = report
        .entries
        .iter()
        .find(|e| e.rel_path == "01 Projects/Missing Keys.md")
        .expect("Missing Keys.md should be in report");
    assert_eq!(
        missing_keys.fixes,
        vec![Fix::AddKey {
            key: "status".to_owned(),
            value: String::new(),
        }]
    );

    // InvalidYaml and Unclosed get explanations and NO automatic fix (VC-95)
    for path in [
        "02 Notes/Invalid Yaml.md",
        "02 Notes/Duplicate Keys.md",
        "02 Notes/Unclosed.md",
    ] {
        let entry = report
            .entries
            .iter()
            .find(|e| e.rel_path == path)
            .unwrap_or_else(|| panic!("{path} should be in report"));
        assert_eq!(entry.fixes, Vec::new());
        assert_ne!(entry.issues.len(), 0);
        assert_eq!(entry.max_severity, Severity::Error);
    }

    // Grouped counts match
    assert_eq!(
        report.counts_by_code.get(&IssueCode::BlankLineBefore),
        Some(&1)
    );
    assert_eq!(report.counts_by_code.get(&IssueCode::MissingKey), Some(&1));
    assert_eq!(
        report.counts_by_code.get(&IssueCode::InvalidValue),
        Some(&1)
    );
    assert!(report.by_folder.contains_key("01 Projects"));
    assert!(report.by_folder.contains_key("02 Notes"));
}
