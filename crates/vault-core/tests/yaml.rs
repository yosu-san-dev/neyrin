use vault_core::{Frontmatter, Split, Value, YamlError, parse_yaml, split_frontmatter};

const GOOD_PROJECT: &str = include_str!("../../../samples/vault/01 Projects/Good Project.md");
const WRONG_STATUS: &str = include_str!("../../../samples/vault/01 Projects/Wrong Status.md");
const MISSING_KEYS: &str = include_str!("../../../samples/vault/01 Projects/Missing Keys.md");
const INVALID_YAML: &str = include_str!("../../../samples/vault/02 Notes/Invalid Yaml.md");
const UNKNOWN_TYPE: &str = include_str!("../../../samples/vault/02 Notes/Unknown Type.md");
const WINDOWS_ENDINGS: &str = include_str!("../../../samples/vault/02 Notes/Windows Endings.md");
const ISIK_NOTU: &str = include_str!("../../../samples/vault/02 Notes/Işık Notu.md");
const EMPTY_FRONTMATTER: &str =
    include_str!("../../../samples/vault/02 Notes/Empty Frontmatter.md");
const CLOSING_AT_EOF: &str = include_str!("../../../samples/vault/02 Notes/Closing At Eof.md");
const BOM_NOTE: &str = include_str!("../../../samples/vault/02 Notes/Bom Note.md");
const DUPLICATE_KEYS: &str = include_str!("../../../samples/vault/02 Notes/Duplicate Keys.md");
const BLOCK_LIST_TAGS: &str = include_str!("../../../samples/vault/02 Notes/Block List Tags.md");
const EXCALIDRAW: &str = include_str!("../../../samples/vault/03 Drawings/Sketch.excalidraw.md");

fn split_and_parse(note: &str) -> Result<Frontmatter, YamlError> {
    let Split::Valid { frontmatter, .. } = split_frontmatter(note) else {
        panic!("expected note to have valid frontmatter delimiters");
    };
    parse_yaml(frontmatter)
}

#[test]
fn parses_all_valid_sample_notes_and_preserves_key_order() {
    let good = split_and_parse(GOOD_PROJECT).expect("Good Project.md should parse");
    assert_eq!(
        good.keys().collect::<Vec<_>>(),
        vec!["type", "status", "tags", "stack"]
    );
    assert_eq!(good.get_str("type"), Some("project"));
    assert_eq!(good.get_str("status"), Some("active"));
    assert_eq!(
        good.get_list("tags"),
        Some(&[Value::String("code".to_owned())][..])
    );

    for note in [
        WRONG_STATUS,
        MISSING_KEYS,
        UNKNOWN_TYPE,
        WINDOWS_ENDINGS,
        CLOSING_AT_EOF,
        BOM_NOTE,
        EXCALIDRAW,
    ] {
        let fm = split_and_parse(note).expect("valid sample note should parse");
        assert!(!fm.is_empty());
    }
}

#[test]
fn empty_frontmatter_parses_as_empty() {
    let fm = split_and_parse(EMPTY_FRONTMATTER).expect("empty frontmatter should parse");
    assert_eq!(fm.len(), 0);
    assert!(fm.is_empty());
}

#[test]
fn preserves_turkish_utf8_values() {
    let fm = split_and_parse(ISIK_NOTU).expect("Işık Notu.md should parse");
    assert_eq!(fm.get_str("title"), Some("Işık ve Gölge Çalışması"));
    assert_eq!(
        fm.get_list("tags"),
        Some(
            &[
                Value::String("writing".to_owned()),
                Value::String("öğrenme".to_owned()),
            ][..]
        )
    );
}

#[test]
fn parses_block_lists_numbers_booleans_and_nested_maps() {
    let fm = split_and_parse(BLOCK_LIST_TAGS).expect("Block List Tags.md should parse");
    assert_eq!(fm.get("year"), Some(&Value::Number("2026".to_owned())));
    assert_eq!(fm.get("published"), Some(&Value::Bool(false)));
    assert_eq!(
        fm.get_list("tags"),
        Some(
            &[
                Value::String("writing".to_owned()),
                Value::String("craft".to_owned()),
            ][..]
        )
    );
    assert_eq!(
        fm.get("meta"),
        Some(&Value::Map(vec![(
            "author".to_owned(),
            Value::String("Yosu".to_owned()),
        )]))
    );
}

#[test]
fn reports_syntax_error_with_line_number_on_invalid_yaml() {
    let err = split_and_parse(INVALID_YAML).expect_err("Invalid Yaml.md must fail");
    match err {
        YamlError::Syntax { line, column, .. } => {
            assert!(line >= 1);
            assert!(column >= 1);
        }
        other => panic!("expected YamlError::Syntax, got {other:?}"),
    }
}

#[test]
fn reports_duplicate_top_level_key() {
    let err = split_and_parse(DUPLICATE_KEYS).expect_err("Duplicate Keys.md must fail");
    assert_eq!(
        err,
        YamlError::DuplicateKey {
            key: "status".to_owned(),
            line: 4,
        }
    );
}
