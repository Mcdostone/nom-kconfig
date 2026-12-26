use nom::IResult;

use crate::{
    assert_parsing_eq, assert_parsing_fail,
    string::{parse_first_word, parse_string},
    KconfigInput,
};

#[test]
fn test_parse_string_not_closed() {
    assert_parsing_fail!(parse_string, r#""hello"#);
    assert_parsing_fail!(parse_string, "'hello");
}

#[test]
fn test_parse_first_word_not_closed() {
    assert_parsing_eq!(
        parse_first_word_text,
        r#""hello world"#,
        Ok((" world", r#""hello"#.to_string()))
    );
}

fn parse_first_word_text(input: KconfigInput) -> IResult<KconfigInput, String> {
    parse_first_word(input).map(|(remaining, word)| (remaining, word.to_string()))
}
