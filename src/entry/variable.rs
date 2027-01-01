use nom::combinator::all_consuming;
use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{alphanumeric1, one_of},
    combinator::{map, map_parser, recognize},
    multi::many1,
    IResult, Parser,
};
#[cfg(feature = "deserialize")]
use serde::Deserialize;
#[cfg(feature = "serialize")]
use serde::Serialize;

use crate::attribute::parse_function_call;
use crate::{
    attribute::{
        function::{parse_expression_token_variable_parameter, ExpressionToken},
        FunctionCall,
    },
    expand::{expand_text, take_logical_line},
    string::parse_string,
    util::{parse_until_eol, ws},
    KconfigInput,
};

#[derive(Debug, PartialEq, Clone)]
#[cfg_attr(feature = "hash", derive(Hash))]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "deserialize", derive(Deserialize))]
pub struct VariableAssignment {
    pub identifier: VariableIdentifier,
    pub operator: String,
    pub right: Value,
}

impl VariableIdentifier {
    fn raw(&self) -> String {
        match self {
            VariableIdentifier::Identifier(s) => s.clone(),
            VariableIdentifier::VariableRef(reff) => reff
                .iter()
                .map(|e| e.to_string())
                .collect::<Vec<_>>()
                .join(" "),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
#[cfg_attr(feature = "hash", derive(Hash))]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "deserialize", derive(Deserialize))]
pub enum VariableIdentifier {
    Identifier(String),
    VariableRef(Vec<ExpressionToken>),
}

#[derive(Debug, PartialEq, Clone)]
#[cfg_attr(feature = "hash", derive(Hash))]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "deserialize", derive(Deserialize))]
pub enum Value {
    Literal(String),
    ExpandedVariable(String),
    FunctionCall(FunctionCall),
}

impl Value {
    fn raw(&self) -> String {
        match self {
            Value::Literal(s) => s.clone(),
            Value::ExpandedVariable(s) => s.clone(),
            Value::FunctionCall(function_call) => function_call.to_string(),
        }
    }
}

pub fn parse_value(input: KconfigInput) -> IResult<KconfigInput, Value> {
    alt((
        map(map_parser(parse_until_eol, parse_string), |s| {
            Value::Literal(s)
        }),
        map(
            all_consuming(map_parser(parse_until_eol, ws(parse_function_call))),
            Value::FunctionCall,
        ),
        map(parse_until_eol, |s| {
            Value::Literal(s.fragment().to_string())
        }),
    ))
    .parse(input)
}

pub fn parse_variable_identifier(input: KconfigInput) -> IResult<KconfigInput, VariableIdentifier> {
    alt((
        map(
            recognize(ws(many1(alt((alphanumeric1, recognize(one_of("-_"))))))),
            |l: KconfigInput| VariableIdentifier::Identifier(l.trim().to_string()),
        ),
        map(many1(parse_expression_token_variable_parameter), |v| {
            VariableIdentifier::VariableRef(v)
        }),
    ))
    .parse(input)
}

/// `:=` expands the value immediately, whereas `=` keeps it as is until the variable is used.
/// `+=` appends to an existing variable, or behaves like `=`.
pub fn parse_variable_assignment(input: KconfigInput) -> IResult<KconfigInput, VariableAssignment> {
    let (input, identifier) = ws(parse_variable_identifier).parse(input)?;
    let (input, operator) = ws(parse_assign).parse(input)?;
    // The value is on the same line, and it can be empty.
    let (mut remaining, line) = take_logical_line(&input);

    let name = identifier.raw();
    let previous = match operator {
        "+=" => input.extra.var(&name),
        _ => None,
    };
    let text = if operator == ":=" || previous.is_some() {
        expand_text(&input, line.trim(), false)?
    } else {
        line.trim().to_string()
    };
    let right = match parse_value(KconfigInput::new_extra(&text, input.extra.clone())) {
        Ok((_, value)) => value,
        Err(_) => Value::Literal(text.clone()),
    };

    // The original text of a function call matters, spaces are part of the arguments.
    let value = match &right {
        Value::FunctionCall(_) => text.clone(),
        value => value.raw(),
    };
    let value = match previous {
        Some(previous) => format!("{previous} {value}"),
        None => value,
    };
    remaining.extra.add_local_var(name, value);
    Ok((
        remaining,
        VariableAssignment {
            identifier,
            operator: operator.to_string(),
            right,
        },
    ))
}

pub fn parse_assign(input: KconfigInput<'_>) -> IResult<KconfigInput<'_>, &str> {
    map(alt((tag("="), tag(":="), tag("+="))), |d: KconfigInput| {
        d.fragment().to_owned()
    })
    .parse(input)
}

#[test]
#[ignore]
fn test_parse_value() {
    assert_eq!(
        parse_value(KconfigInput::new_extra("hello world", Default::default())),
        Ok((
            KconfigInput::new_extra("", Default::default()),
            Value::Literal("hello world".to_string())
        ))
    );

    assert_eq!(
        parse_value(KconfigInput::new_extra(
            r#""hello world""#,
            Default::default()
        )),
        Ok((
            KconfigInput::new_extra("", Default::default()),
            Value::Literal("hello world".to_string())
        ))
    );
}

#[test]
fn test_value_raw() {
    assert_eq!(Value::Literal("hello".to_string()).raw(), "hello");
    assert_eq!(
        Value::ExpandedVariable("$(BOARD)".to_string()).raw(),
        "$(BOARD)"
    );
    assert_eq!(
        Value::FunctionCall(FunctionCall {
            name: "shell".to_string(),
            parameters: vec![],
        })
        .raw(),
        "$(shell)"
    );
}
