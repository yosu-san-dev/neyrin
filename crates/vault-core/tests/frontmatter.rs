use vault_core::{LineEnding, Split, split_frontmatter};

const GOOD_PROJECT: &str = include_str!("../../../samples/vault/01 Projects/Good Project.md");
const BLANK_LINE_BEFORE: &str =
    include_str!("../../../samples/vault/02 Notes/Blank Line Before.md");
const UNCLOSED: &str = include_str!("../../../samples/vault/02 Notes/Unclosed.md");
const NO_FRONTMATTER: &str = include_str!("../../../samples/vault/02 Notes/No Frontmatter.md");
const WINDOWS_ENDINGS: &str = include_str!("../../../samples/vault/02 Notes/Windows Endings.md");
const ISIK_NOTU: &str = include_str!("../../../samples/vault/02 Notes/Işık Notu.md");
const EMPTY_FRONTMATTER: &str =
    include_str!("../../../samples/vault/02 Notes/Empty Frontmatter.md");
const CLOSING_AT_EOF: &str = include_str!("../../../samples/vault/02 Notes/Closing At Eof.md");
const FOUR_DASHES: &str = include_str!("../../../samples/vault/02 Notes/Four Dashes.md");
const TRAILING_SPACE: &str =
    include_str!("../../../samples/vault/02 Notes/Trailing Space Delimiter.md");
const BOM_NOTE: &str = include_str!("../../../samples/vault/02 Notes/Bom Note.md");

fn assert_valid(note: &str) -> (&str, &str, LineEnding, bool) {
    let split = split_frontmatter(note);
    let Split::Valid {
        frontmatter,
        body,
        fm_start,
        fm_end,
        body_start,
        line_ending,
        has_bom,
    } = split
    else {
        panic!("expected Split::Valid, got {split:?}");
    };

    assert_eq!(&note[fm_start..fm_end], frontmatter);
    assert_eq!(&note[body_start..], body);
    (frontmatter, body, line_ending, has_bom)
}

#[test]
fn good_project() {
    let (fm, body, line_ending, has_bom) = assert_valid(GOOD_PROJECT);
    assert_eq!(line_ending, LineEnding::Lf);
    assert!(!has_bom);
    assert!(fm.contains("status: active"));
    assert!(body.contains("# Good Project"));
}

#[test]
fn no_frontmatter() {
    assert_eq!(split_frontmatter(NO_FRONTMATTER), Split::Missing);
}

#[test]
fn blank_line_before() {
    assert_eq!(split_frontmatter(BLANK_LINE_BEFORE), Split::BlankLineBefore);
}

#[test]
fn unclosed() {
    assert_eq!(split_frontmatter(UNCLOSED), Split::Unclosed);
}

#[test]
fn windows_crlf_endings() {
    let (fm, body, line_ending, has_bom) = assert_valid(WINDOWS_ENDINGS);
    assert_eq!(line_ending, LineEnding::CrLf);
    assert!(!has_bom);
    assert!(fm.contains("type: project"));
    assert!(body.contains("# Windows Endings"));
}

#[test]
fn turkish_characters() {
    let (fm, body, line_ending, has_bom) = assert_valid(ISIK_NOTU);
    assert_eq!(line_ending, LineEnding::Lf);
    assert!(!has_bom);
    assert!(fm.contains("Işık ve Gölge Çalışması"));
    assert!(body.contains("Türkçe karakter testi"));
}

#[test]
fn empty_frontmatter() {
    let (fm, body, line_ending, has_bom) = assert_valid(EMPTY_FRONTMATTER);
    assert_eq!(line_ending, LineEnding::Lf);
    assert!(!has_bom);
    assert_eq!(fm, "");
    assert!(body.starts_with("Body right after empty frontmatter."));
}

#[test]
fn closing_delimiter_at_eof_without_trailing_newline() {
    let (fm, body, line_ending, has_bom) = assert_valid(CLOSING_AT_EOF);
    assert_eq!(line_ending, LineEnding::Lf);
    assert!(!has_bom);
    assert_eq!(fm, "type: note\ntags: []\n");
    assert_eq!(body, "");
}

#[test]
fn four_dashes_do_not_close_and_body_hr_stays_in_body() {
    let (fm, body, line_ending, has_bom) = assert_valid(FOUR_DASHES);
    assert_eq!(line_ending, LineEnding::Lf);
    assert!(!has_bom);
    assert!(fm.contains("----"));
    assert!(fm.contains("tags: []"));
    assert!(body.contains("\n---\n"));
}

#[test]
fn trailing_space_on_delimiter_is_rejected() {
    assert_eq!(split_frontmatter(TRAILING_SPACE), Split::Unclosed);
    assert_eq!(split_frontmatter("--- \ntype: note\n---\n"), Split::Missing);
}

#[test]
fn utf8_bom_is_skipped_with_original_offsets() {
    let (fm, body, line_ending, has_bom) = assert_valid(BOM_NOTE);
    assert_eq!(line_ending, LineEnding::Lf);
    assert!(has_bom);
    assert_eq!(fm, "type: note\ntags: []\n");
    assert!(body.contains("# BOM Note"));
}
