//! Applies the external functions to the lines being parsed.
//! Without the `external-functions` feature, or without any function, parsers run on the original input.

use nom::IResult;

use crate::KconfigInput;

#[cfg(feature = "external-functions")]
use {
    crate::util::ws_comment,
    nom::{
        error::{Error, ErrorKind},
        Input,
    },
};

/// Expands the macros until the end of the line, then runs `parser` on the result.
/// `parser` must consume the whole line if there is something to expand.
pub(crate) fn expand_line<'a, O, P>(
    input: KconfigInput<'a>,
    parser: P,
) -> IResult<KconfigInput<'a>, O>
where
    P: for<'b> Fn(KconfigInput<'b>) -> IResult<KconfigInput<'b>, O>,
{
    #[cfg(feature = "external-functions")]
    if let Some((remaining, text)) = expand(&input)? {
        return parse_expanded(input, remaining, &text, parser);
    }
    parser(input)
}

/// Same as [expand_line], for parsers that are tried on every line following an entry.
/// Variable assignments are ignored: they must be expanded when the variable is used.
pub(crate) fn expand_attribute<'a, O, P>(
    input: KconfigInput<'a>,
    parser: P,
) -> IResult<KconfigInput<'a>, O>
where
    P: for<'b> Fn(KconfigInput<'b>) -> IResult<KconfigInput<'b>, O>,
{
    #[cfg(feature = "external-functions")]
    if !input.extra.external_functions.is_empty() {
        let (start, _) = ws_comment(input.clone())?;
        let is_keyword = |c: char| c.is_ascii_alphanumeric() || "-_".contains(c);
        let after_keyword = start.trim_start_matches(is_keyword);
        let is_assignment = ["=", ":=", "+="]
            .iter()
            .any(|operator| after_keyword.trim_start().starts_with(operator));
        if is_assignment || after_keyword.len() == start.len() {
            return parser(input);
        }
    }
    expand_line(input, parser)
}

/// Runs a function call that is alone on its line. If it returns nothing, like `$(info,...)`, the call remains in the
/// result of the parsing. Otherwise the returned text is parsed as an entry.
#[cfg(feature = "external-functions")]
pub(crate) fn parse_function_call_entry(
    input: KconfigInput,
) -> IResult<KconfigInput, crate::Entry> {
    use crate::{attribute::parse_function_call, entry::parse_entry, Entry};

    let (start, _) = ws_comment(input)?;
    if start.starts_with("$(") {
        match expand(&start)? {
            Some((remaining, text)) if !text.trim().is_empty() => {
                return parse_expanded(start, remaining, &text, parse_entry)
            }
            _ => (),
        }
    }
    let (input, call) = parse_function_call(start)?;
    Ok((input, Entry::FunctionCall(call)))
}

/// Returns the input after the line and the expanded line, or `None` if the expansion doesn't change anything.
#[cfg(feature = "external-functions")]
#[allow(clippy::type_complexity)]
fn expand<'a>(
    input: &KconfigInput<'a>,
) -> Result<Option<(KconfigInput<'a>, String)>, nom::Err<Error<KconfigInput<'a>>>> {
    if input.extra.external_functions.is_empty() {
        return Ok(None);
    }
    let (start, _) = ws_comment(input.clone())?;
    let (remaining, line) = take_logical_line(&start);
    if !line.contains("$(") && !line.contains("${") {
        return Ok(None);
    }

    let text = expand_text(&start, &line, true)?;
    if text == line {
        return Ok(None);
    }
    Ok(Some((remaining, text)))
}

/// Returns the input after the line, and the line where the lines ending with a backslash are joined.
#[cfg(feature = "external-functions")]
pub(crate) fn take_logical_line<'a>(input: &KconfigInput<'a>) -> (KconfigInput<'a>, String) {
    let content = *input.fragment();
    let is_end = |index: &usize| {
        let line = &content[..*index];
        !line.strip_suffix('\r').unwrap_or(line).ends_with('\\')
    };
    let mut newlines = content.match_indices('\n').map(|(index, _)| index);
    let end = newlines.find(is_end).unwrap_or(content.len());
    (
        input.take_from(end),
        content[..end].replace("\\\r\n", "").replace("\\\n", ""),
    )
}

/// Expands `text`. The error of an external function is stored in the input of the returned nom error.
#[cfg(feature = "external-functions")]
pub(crate) fn expand_text<'a>(
    input: &KconfigInput<'a>,
    text: &str,
    is_statement: bool,
) -> Result<String, nom::Err<Error<KconfigInput<'a>>>> {
    crate::external_functions::expand(&input.extra, text, is_statement).map_err(|message| {
        let mut input = input.clone();
        input.extra.external_functions.error = Some(message);
        nom::Err::Failure(Error::new(input, ErrorKind::Fail))
    })
}

#[cfg(feature = "external-functions")]
fn parse_expanded<'a, O, P>(
    input: KconfigInput<'a>,
    remaining: KconfigInput<'a>,
    text: &str,
    parser: P,
) -> IResult<KconfigInput<'a>, O>
where
    P: for<'b> Fn(KconfigInput<'b>) -> IResult<KconfigInput<'b>, O>,
{
    let expanded = KconfigInput::new_extra(text, input.extra.clone());
    // Errors can't reference the expanded text, so they point to the original line.
    let to_original_line = |e: Error<KconfigInput>| {
        let mut input = input.clone();
        input.extra.external_functions.error = e.input.extra.external_functions.error;
        Error::new(input, e.code)
    };
    match parser(expanded) {
        Ok((rest, output)) => match ws_comment::<_, Error<KconfigInput>>(rest) {
            Ok((rest, _)) if rest.is_empty() => Ok((remaining, output)),
            _ => Err(nom::Err::Error(Error::new(input, ErrorKind::Eof))),
        },
        Err(nom::Err::Incomplete(needed)) => Err(nom::Err::Incomplete(needed)),
        Err(nom::Err::Error(e)) => Err(nom::Err::Error(to_original_line(e))),
        Err(nom::Err::Failure(e)) => Err(nom::Err::Failure(to_original_line(e))),
    }
}
