use crate::attribute::{FunctionCall, Parameter};
use crate::{
    assert_parsing_eq,
    attribute::ExpressionToken,
    entry::{parse_variable_assignment, Value, VariableAssignment, VariableIdentifier},
};

#[test]
fn test_parse_variable() {
    let input = "hello = world";
    assert_parsing_eq!(
        parse_variable_assignment,
        input,
        Ok((
            "",
            VariableAssignment {
                identifier: VariableIdentifier::Identifier("hello".to_string()),
                operator: "=".to_string(),
                right: Value::Literal("world".to_string())
            }
        ))
    )
}

#[test]
fn test_parse_variable_quoted_string() {
    assert_parsing_eq!(
        parse_variable_assignment,
        r#"hello = "big world""#,
        Ok((
            "",
            VariableAssignment {
                identifier: VariableIdentifier::Identifier("hello".to_string()),
                operator: "=".to_string(),
                right: Value::Literal("big world".to_string())
            }
        ))
    )
}

#[test]
fn test_parse_variable_variables_lefthand_side() {
    let input = "$(X)$(Y) := 5";
    assert_parsing_eq!(
        parse_variable_assignment,
        input,
        Ok((
            "",
            VariableAssignment {
                identifier: VariableIdentifier::VariableRef(vec!(
                    ExpressionToken::Variable("X".to_string()),
                    ExpressionToken::Variable("Y".to_string())
                )),
                operator: ":=".to_string(),
                right: Value::Literal("5".to_string())
            }
        ))
    )
}

// 5.4.231/scripts/Kconfig.include
#[test]
fn test_parse_variable_comma() {
    let input = "comma       := ,";
    assert_parsing_eq!(
        parse_variable_assignment,
        input,
        Ok((
            "",
            VariableAssignment {
                identifier: VariableIdentifier::Identifier("comma".to_string()),
                operator: ":=".to_string(),
                right: Value::Literal(",".to_string())
            }
        ))
    )
}

#[test]
fn test_parse_variable_space() {
    let input = "space       := $(empty) $(empty)";
    assert_parsing_eq!(
        parse_variable_assignment,
        input,
        Ok((
            "",
            VariableAssignment {
                identifier: VariableIdentifier::Identifier("space".to_string()),
                operator: ":=".to_string(),
                right: Value::Literal("$(empty) $(empty)".to_string())
            }
        ))
    )
}

#[test]
fn test_parse_variable_if_success() {
    let input = r#"if-success = $(shell,{ $(1); } >/dev/null 2>&1 && echo "$(2)" || echo "$(3)")"#;
    assert_parsing_eq!(
        parse_variable_assignment,
        input,
        Ok((
            "",
            VariableAssignment {
                identifier: VariableIdentifier::Identifier("if-success".to_string()),
                operator: "=".to_string(),
                right: Value::Literal(
                    r#"$(shell,{ $(1); } >/dev/null 2>&1 && echo "$(2)" || echo "$(3)")"#
                        .to_string()
                )
            }
        ))
    )
}

#[test]
fn test_pouet() {
    let input = r#"module = MCUBOOT_UTIL"#;
    assert_parsing_eq!(
        parse_variable_assignment,
        input,
        Ok((
            "",
            VariableAssignment {
                identifier: VariableIdentifier::Identifier("module".to_string()),
                operator: "=".to_string(),
                right: Value::Literal("MCUBOOT_UTIL".to_string())
            }
        ))
    )
}

#[test]
fn test_variable_with_external_function_call() {
    let input = r#"BOARD_STRING := $(normalize_upper,$(BOARD))"#;
    assert_parsing_eq!(
        parse_variable_assignment,
        input,
        Ok((
            "",
            VariableAssignment {
                identifier: VariableIdentifier::Identifier("BOARD_STRING".to_string()),
                operator: ":=".to_string(),
                right: Value::FunctionCall(FunctionCall {
                    name: "normalize_upper".to_string(),
                    parameters: vec![Parameter {
                        tokens: vec![ExpressionToken::Variable("BOARD".to_string())],
                    }],
                })
            }
        ))
    )
}

#[test]
#[cfg(feature = "external-functions")]
fn test_variable_with_an_unparsable_value_is_a_literal() {
    use crate::{external_functions::ExternalFunctions, KconfigFile, KconfigInput};

    let file = KconfigFile::default()
        .with_external_functions(ExternalFunctions::new().with("yes", |_| Ok("y".to_string())));
    // a carriage return alone is not a line ending
    let (remaining, assignment) =
        parse_variable_assignment(KconfigInput::new_extra("X = a\rb", file)).unwrap();
    assert_eq!(*remaining.fragment(), "");
    assert_eq!(
        assignment,
        VariableAssignment {
            identifier: VariableIdentifier::Identifier("X".to_string()),
            operator: "=".to_string(),
            right: Value::Literal("a\rb".to_string())
        }
    );
}
