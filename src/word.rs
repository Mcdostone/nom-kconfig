use nom::{
    branch::alt,
    bytes::complete::{is_not, tag, take_while1},
    character::complete::{char, line_ending},
    combinator::{map, recognize, value, verify},
    error::{Error, ErrorKind},
    multi::{fold_many1, many0_count},
    sequence::{delimited, pair},
    IResult, Parser,
};

use crate::{expand::expand_text, util::ws, KconfigInput};

/// WORD: parses a word, and replaces its macros by their value. A macro that cannot be computed is left as is.
pub(crate) fn parse_word(input: KconfigInput) -> IResult<KconfigInput, String> {
    let name = map(take_while1(is_word_char), |s: KconfigInput| s.to_string());
    let part = alt((name, parse_macro_value, value(String::new(), continuation)));
    let word = fold_many1(part, String::new, |word, part| word + &part);
    ws(verify(word, |word: &String| !word.is_empty())).parse(input)
}

/// MACRO: `$(name)`, `${name}` or `$(name,arg,...)`, replaced by its value.
fn parse_macro_value(input: KconfigInput) -> IResult<KconfigInput, String> {
    let braces = recognize(delimited(char('{'), is_not("}\r\n"), char('}')));
    let (remaining, raw) =
        recognize(pair(char('$'), alt((parentheses, braces)))).parse(input.clone())?;
    let raw = raw.replace("\\\r\n", "").replace("\\\n", "");
    let text = expand_text(&input, &raw, false)?;
    if text != raw && !text.chars().all(is_word_char) {
        return Err(nom::Err::Error(Error::new(input, ErrorKind::Verify)));
    }
    Ok((remaining, text))
}

/// PAREN: balanced parentheses. The recursion is the stack of the state machine.
fn parentheses(input: KconfigInput) -> IResult<KconfigInput, KconfigInput> {
    let content = alt((is_not("()\\\r\n"), continuation, tag("\\"), parentheses));
    recognize(delimited(char('('), many0_count(content), char(')'))).parse(input)
}

/// A backslash at the end of the line joins it with the next one.
fn continuation(input: KconfigInput) -> IResult<KconfigInput, KconfigInput> {
    recognize(pair(char('\\'), line_ending)).parse(input)
}

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-_".contains(c)
}
