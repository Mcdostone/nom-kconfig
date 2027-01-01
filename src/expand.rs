//! Expands the macros (variables and external functions) of the lines being parsed.
//!
//! This is done during the parsing, because the value of a variable depends on the position in the file.
//! What cannot be computed is left as is.

use nom::{
    error::{Error, ErrorKind},
    IResult, Input,
};

use crate::{
    attribute::parse_function_call,
    entry::{parse_entry, Entry},
    util::ws_comment,
    KconfigFile, KconfigInput,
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
    match expand(&input)? {
        Some((remaining, text)) => parse_expanded(input, remaining, &text, parser),
        None => parser(input),
    }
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
    let start = skip_comments(input.fragment());
    let is_keyword = |c: char| c.is_ascii_alphanumeric() || "-_".contains(c);
    let after_keyword = start.trim_start_matches(is_keyword);
    let is_assignment = ["=", ":=", "+="]
        .iter()
        .any(|operator| after_keyword.trim_start().starts_with(operator));
    if is_assignment || after_keyword.len() == start.len() {
        return parser(input);
    }
    expand_line(input, parser)
}

/// Runs a function call that is alone on its line. If it returns nothing, like `$(info,...)`, the call remains in the
/// result of the parsing. Otherwise the returned text is parsed as an entry.
pub(crate) fn parse_function_call_entry(input: KconfigInput) -> IResult<KconfigInput, Entry> {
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
#[allow(clippy::type_complexity)]
fn expand<'a>(
    input: &KconfigInput<'a>,
) -> Result<Option<(KconfigInput<'a>, String)>, nom::Err<Error<KconfigInput<'a>>>> {
    // Most of the lines have no macro: nothing is allocated for them.
    let content = *input.fragment();
    let start = skip_comments(content);
    if !start[..logical_line_end(start)].contains('$') {
        return Ok(None);
    }
    let start = input.take_from(content.len() - start.len());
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

/// The text after the spaces, the empty lines and the comments.
fn skip_comments(text: &str) -> &str {
    ws_comment::<&str, ()>(text).map_or(text, |(rest, _)| rest)
}

/// Position of the end of the line. A line ending with a backslash continues on the next one.
fn logical_line_end(content: &str) -> usize {
    let is_end = |index: &usize| {
        let line = &content[..*index];
        !line.strip_suffix('\r').unwrap_or(line).ends_with('\\')
    };
    let mut newlines = content.match_indices('\n').map(|(index, _)| index);
    newlines.find(is_end).unwrap_or(content.len())
}

/// Returns the input after the line, and the line where the lines ending with a backslash are joined.
pub(crate) fn take_logical_line<'a>(input: &KconfigInput<'a>) -> (KconfigInput<'a>, String) {
    let content = *input.fragment();
    let end = logical_line_end(content);
    (
        input.take_from(end),
        content[..end].replace("\\\r\n", "").replace("\\\n", ""),
    )
}

/// Expands `text`. The error of an external function is stored in the input of the returned nom error.
pub(crate) fn expand_text<'a>(
    input: &KconfigInput<'a>,
    text: &str,
    is_statement: bool,
) -> Result<String, nom::Err<Error<KconfigInput<'a>>>> {
    expand_macros(&input.extra, text, is_statement).map_err(|message| {
        nom::Err::Failure(Error::new(
            with_function_error(input, Some(message)),
            ErrorKind::Fail,
        ))
    })
}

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
        #[cfg(feature = "external-functions")]
        let message = e.input.extra.external_functions.error;
        #[cfg(not(feature = "external-functions"))]
        let message = None;
        Error::new(with_function_error(&input, message), e.code)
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

/// A copy of the input which carries the error of an external function. Without the feature, there is no such error.
#[cfg_attr(
    not(feature = "external-functions"),
    allow(unused_mut, unused_variables)
)]
fn with_function_error<'a>(input: &KconfigInput<'a>, message: Option<String>) -> KconfigInput<'a> {
    let mut input = input.clone();
    #[cfg(feature = "external-functions")]
    {
        input.extra.external_functions.error = message;
    }
    input
}

/// Expands the macros of `text`. What cannot be computed is left as is.
/// When `is_statement` is true, a trailing comment is not expanded.
pub(crate) fn expand_macros(
    file: &KconfigFile,
    text: &str,
    is_statement: bool,
) -> Result<String, String> {
    let mut expander = Expander {
        file,
        expanding: vec![],
    };
    Ok(expander.expand(text, None, is_statement)?.text)
}

struct Expansion {
    text: String,
    /// false when a part of the text could not be computed.
    resolved: bool,
}

impl Expansion {
    fn unresolved(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            resolved: false,
        }
    }
}

struct Expander<'a> {
    file: &'a KconfigFile,
    /// Variables being expanded, to stop on recursive definitions.
    expanding: Vec<String>,
}

impl Expander<'_> {
    /// `args` holds the values of `$(0)`, `$(1)`, etc. inside the body of a user-defined macro.
    fn expand(
        &mut self,
        text: &str,
        args: Option<&[String]>,
        is_statement: bool,
    ) -> Result<Expansion, String> {
        let mut result = Expansion {
            text: String::with_capacity(text.len()),
            resolved: true,
        };
        let mut quote = None;
        let mut rest = text;

        while let Some(c) = rest.chars().next() {
            let mut consumed = c.len_utf8();
            match c {
                '\\' => consumed += rest[1..].chars().next().map_or(0, char::len_utf8),
                '"' | '\'' if quote == Some(c) => quote = None,
                '"' | '\'' if quote.is_none() => quote = Some(c),
                '#' if is_statement && quote.is_none() => consumed = rest.len(),
                '$' => {
                    let expansion = if let Some(body) = rest.strip_prefix("$(") {
                        match closing_parenthesis(body) {
                            Some(end) => {
                                consumed = end + 3;
                                Some(self.expand_macro(&body[..end], args)?)
                            }
                            None => None,
                        }
                    } else if let Some(body) = rest.strip_prefix("${") {
                        match body.find('}') {
                            Some(end) => {
                                consumed = end + 3;
                                Some(match self.expand_variable(&body[..end], None)? {
                                    Some(expansion) if expansion.resolved => expansion,
                                    _ => Expansion::unresolved(&rest[..consumed]),
                                })
                            }
                            None => None,
                        }
                    } else {
                        None
                    };

                    if let Some(expansion) = expansion {
                        result.text.push_str(&expansion.text);
                        result.resolved &= expansion.resolved;
                        rest = &rest[consumed..];
                        continue;
                    }
                }
                _ => (),
            }
            result.text.push_str(&rest[..consumed]);
            rest = &rest[consumed..];
        }
        Ok(result)
    }

    /// Expands the content of `$(...)`.
    fn expand_macro(&mut self, body: &str, args: Option<&[String]>) -> Result<Expansion, String> {
        let raw = format!("$({body})");
        let mut parts = split_arguments(body).into_iter();
        let name = self.expand(parts.next().unwrap_or_default(), args, false)?;
        if !name.resolved {
            return Ok(Expansion::unresolved(raw));
        }
        let name = name.text.trim().to_string();

        if let (Some(args), Ok(index)) = (args, name.parse::<usize>()) {
            return Ok(Expansion {
                text: args.get(index).cloned().unwrap_or_default(),
                resolved: true,
            });
        }

        let mut call = vec![name.clone()];
        for part in parts {
            let argument = self.expand(part, args, false)?;
            if !argument.resolved {
                return Ok(Expansion::unresolved(raw));
            }
            call.push(argument.text);
        }

        // Same precedence as kconfiglib: variables first, then functions.
        let macro_args = (call.len() > 1).then_some(&call[..]);
        if let Some(expansion) = self.expand_variable(&name, macro_args)? {
            return Ok(if expansion.resolved {
                expansion
            } else {
                Expansion::unresolved(raw)
            });
        }
        #[cfg(feature = "external-functions")]
        if let Some(function) = self.file.external_functions.functions.get(&name) {
            return match function(&call[1..]) {
                Ok(text) => Ok(Expansion {
                    text,
                    resolved: true,
                }),
                Err(message) => Err(format!("{name}: {message}")),
            };
        }
        Ok(Expansion::unresolved(raw))
    }

    /// Returns `None` when the variable is not defined, or is defined by itself.
    fn expand_variable(
        &mut self,
        name: &str,
        args: Option<&[String]>,
    ) -> Result<Option<Expansion>, String> {
        let value = match self.file.var(name) {
            Some(value) if !self.expanding.iter().any(|n| n == name) => value,
            _ => return Ok(None),
        };
        self.expanding.push(name.to_string());
        let expansion = self.expand(value, args, false);
        self.expanding.pop();
        expansion.map(Some)
    }
}

/// Position of the parenthesis closing a macro, `text` being what follows `$(`.
fn closing_parenthesis(text: &str) -> Option<usize> {
    let mut depth = 0;
    for (index, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' if depth == 0 => return Some(index),
            ')' => depth -= 1,
            _ => (),
        }
    }
    None
}

/// Splits on the commas that are not nested in parentheses.
fn split_arguments(text: &str) -> Vec<&str> {
    let mut depth = 0;
    text.split(|c| {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => (),
        }
        c == ',' && depth == 0
    })
    .collect()
}
