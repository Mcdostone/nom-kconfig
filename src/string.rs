use crate::{util::ws, KconfigInput};
use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{alphanumeric1, one_of},
    combinator::{map, recognize},
    error::{Error, ErrorKind, ParseError},
    multi::many1,
    sequence::delimited,
    IResult, Input, Parser,
};

pub fn parse_string(input: KconfigInput) -> IResult<KconfigInput, String> {
    map(
        alt((
            delimited(tag("'"), take_until_unbalanced('\''), tag("'")),
            delimited(tag("\""), take_until_unbalanced('"'), tag("\"")),
        )),
        |d| join_continued_lines(d.fragment()),
    )
    .parse(input)
}

/// Removes each backslash + newline, as kconfiglib does. The indentation of the next line is kept.
fn join_continued_lines(text: &str) -> String {
    text.replace("\\\r\n", "").replace("\\\n", "")
}

/// Returns the index of the end of the line where the string is closed.
/// The search only goes on to the next line when the current one ends with a backslash.
fn find_end_of_string_line(input: &str, delimiter: char) -> usize {
    let mut start = 0;
    while let Some(offset) = input[start..].find('\n') {
        let end = start + offset;
        let line = &input[start..end];
        let is_continued = line.strip_suffix('\r').unwrap_or(line).ends_with('\\');
        if line.contains(delimiter) || !is_continued {
            return end;
        }
        start = end + 1;
    }
    input.len()
}

pub fn take_until_unbalanced(
    delimiter: char,
) -> impl Fn(KconfigInput) -> IResult<KconfigInput, KconfigInput> {
    move |i: KconfigInput| {
        let mut index: usize = 0;
        let mut delimiter_counter = 0;

        let end_of_line = find_end_of_string_line(i.fragment(), delimiter);

        while let Some(n) = &i[index..end_of_line].find(delimiter) {
            delimiter_counter += 1;
            index += n + 1;
        }

        // we split just before the last double quote
        match index.checked_sub(1) {
            Some(i) => index = i,
            None => {
                return Err(nom::Err::Error(Error::from_error_kind(
                    i,
                    ErrorKind::TakeUntil,
                )))
            }
        }
        // Last delimiter is the string delimiter
        delimiter_counter -= 1;

        match delimiter_counter % 2 == 0 {
            true => Ok(i.take_split(index)),
            false => Err(nom::Err::Error(Error::from_error_kind(
                i,
                ErrorKind::TakeUntil,
            ))),
        }
    }
}

/// A first word is `'something here'` or `"something here"` or just a normal word without spaces.
/// It is used in places where Kconfig allows either a string or a symbol, such as in `default` attributes.
pub fn parse_first_word(input: KconfigInput) -> IResult<KconfigInput, KconfigInput> {
    alt((
        recognize((tag("'"), take_until_first_word_end('\''), tag("'"))),
        recognize((tag("\""), take_until_first_word_end('"'), tag("\""))),
        recognize(ws(many1(alt((alphanumeric1, recognize(one_of("-._'\""))))))),
    ))
    .parse(input)
}

fn take_until_first_word_end(
    delimiter: char,
) -> impl Fn(KconfigInput) -> IResult<KconfigInput, KconfigInput> {
    move |i: KconfigInput| {
        let input = *i.fragment();
        let end_of_line = find_end_of_string_line(input, delimiter);

        if let Some(index) = input[..end_of_line].find(delimiter) {
            return Ok(i.take_split(index));
        }

        Err(nom::Err::Error(Error::from_error_kind(
            i,
            ErrorKind::TakeUntil,
        )))
    }
}
