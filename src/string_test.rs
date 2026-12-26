use crate::{assert_parsing_fail, string::parse_string};

#[test]
fn test_parse_string_not_closed() {
    assert_parsing_fail!(parse_string, r#""hello"#);
    assert_parsing_fail!(parse_string, "'hello");
}
