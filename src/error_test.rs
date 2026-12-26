use std::path::PathBuf;

use nom::Needed;

use crate::{
    error::{Error, ErrorKind},
    parse_kconfig, KconfigFile, KconfigInput,
};

fn error(parent_file: Option<PathBuf>, input: &str) -> Error {
    Error {
        filename: PathBuf::from("drivers/Kconfig"),
        resolved_path: PathBuf::from("/linux/drivers/Kconfig"),
        parent_file,
        line: 3,
        column: 7,
        kind: ErrorKind::Nom(nom::error::ErrorKind::Eof),
        input: input.to_string(),
    }
}

#[test]
fn test_error_kind_to_string() {
    assert_eq!(
        ErrorKind::Nom(nom::error::ErrorKind::Eof).to_string(),
        "End of file"
    );
    assert_eq!(ErrorKind::Unknown.to_string(), "unknown");
    assert_eq!(ErrorKind::Incomplete.to_string(), "incomplete");
}

#[test]
fn test_error_to_string() {
    assert_eq!(
        error(Some(PathBuf::from("Kconfig")), "oops").to_string(),
        r#"error[End of file]: Something went wrong while parsing at the following location:
    Input file: drivers/Kconfig:3:7
 Resolved path: /linux/drivers/Kconfig:3:7
   Parent file: Kconfig

The parser failed at the following input:
oops"#
    );
}

#[test]
fn test_error_to_string_shows_only_the_first_ten_lines() {
    let input = (1..=11)
        .map(|n| format!("line {n}"))
        .collect::<Vec<_>>()
        .join("\n");
    let message = error(None, &input).to_string();

    assert!(message.ends_with("line 10"), "{message}");
}

#[test]
fn test_error_from_incomplete() {
    for needed in [Needed::Unknown, Needed::new(1)] {
        let error = Error::from(nom::Err::Incomplete(needed));
        assert_eq!(error.kind, ErrorKind::Incomplete);
        assert_eq!(error.input, "Input is not available");
    }
}

#[test]
fn test_error_from_parsing_failure() {
    let file = KconfigFile::new(PathBuf::from("/linux"), PathBuf::from("Kconfig"));
    let error = parse_kconfig(KconfigInput::new_extra("oops", file)).unwrap_err();

    assert_eq!(error.filename, PathBuf::from("Kconfig"));
    assert_eq!(error.resolved_path, PathBuf::from("/linux/Kconfig"));
    assert_eq!(error.parent_file, None);
    assert_eq!(error.line, 1);
    assert_eq!(error.input, "oops");
}
