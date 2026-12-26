use crate::{assert_parsing_eq, assert_parsing_fail, attribute::string::parse_string};

#[test]
fn test_parse_string() {
    assert_parsing_eq!(
        parse_string,
        r#""hello "world"" if NET"#,
        Ok((" if NET", r#"hello "world""#.to_string()))
    );
}

#[test]
fn test_parse_string_unbalanced_quotes() {
    assert_parsing_fail!(parse_string, r#""hello "world""#);
}

#[test]
fn test_parse_string_not_closed() {
    assert_parsing_fail!(parse_string, r#""hello"#);
}
