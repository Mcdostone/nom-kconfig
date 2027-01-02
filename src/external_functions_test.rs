use std::{collections::HashMap, path::PathBuf};

use crate::{
    attribute::{
        r#macro::Macro,
        r#type::{ConfigType, Type},
        AndExpression, Atom, Attribute, Expression, ExpressionToken, FunctionCall, Parameter, Term,
    },
    entry::{Config, Value, VariableAssignment},
    error::{Error, ErrorKind},
    expand::{expand_line, expand_macros},
    external_functions::ExternalFunctions,
    parse_kconfig, Entry, Kconfig, KconfigFile, KconfigInput, Parser,
};

fn normalize_upper(args: &[String]) -> Result<String, String> {
    let [value] = args else {
        return Err(format!("expected 1 argument, got {}", args.len()));
    };
    Ok(value
        .replace(|c: char| !c.is_ascii_alphanumeric(), "_")
        .to_uppercase())
}

fn functions() -> ExternalFunctions {
    ExternalFunctions::new()
        .with("normalize_upper", normalize_upper)
        .with("yes", |_| Ok("y".to_string()))
        .with("nothing", |_| Ok(String::new()))
        .with("entry", |_| Ok("comment \"generated\"".to_string()))
        .with("count", |args| Ok(args.len().to_string()))
        .with("show", |args| Ok(format!("\"{}\"", args.join("|"))))
}

fn file(vars: &[(&str, &str)]) -> KconfigFile {
    KconfigFile::new_with_vars(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/external-functions"),
        PathBuf::from("Kconfig"),
        &vars.iter().copied().collect::<HashMap<_, _>>(),
        &HashMap::default(),
    )
    .with_external_functions(functions())
}

fn try_parse(content: &str) -> Result<Kconfig, Error> {
    parse_kconfig(KconfigInput::new_extra(content, file(&[]))).map(|(_, kconfig)| kconfig)
}

fn parse(content: &str) -> Vec<Entry> {
    try_parse(content).unwrap().entries
}

#[cfg(any(feature = "display", feature = "kconfiglib"))]
fn symbols(entries: &[Entry]) -> Vec<&str> {
    entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Config(config) => Some(config.symbol.as_str()),
            _ => None,
        })
        .collect()
}

/// Both contents must give the same configs, whatever the variables are.
fn assert_same(content: &str, expected: &str) {
    let without_variables = |content| {
        let mut entries = parse(content);
        entries.retain(|e| !matches!(e, Entry::VariableAssignment(_)));
        entries
    };
    assert_eq!(without_variables(content), without_variables(expected));
}

fn assert_prompt(content: &str, expected: &str) {
    assert_same(
        &format!("{content}\n"),
        &format!("config A\n\tbool \"{expected}\"\n"),
    );
}

#[test]
#[cfg(feature = "kconfiglib")]
/// https://github.com/zephyrproject-rtos/zephyr/blob/main/boards/Kconfig.v2
fn test_zephyr_boards() {
    let file = file(&[
        ("BOARD", "nrf5340dk"),
        ("BOARD_QUALIFIERS", "nrf5340/cpuapp"),
        ("KCONFIG_BOARD_DIR", "board"),
    ]);
    let content = file.read_to_string().unwrap();
    let (_, kconfig) = parse_kconfig(KconfigInput::new_extra(&content, file)).unwrap();

    assert_eq!(
        symbols(&kconfig.entries),
        vec![
            "BOARD_NRF5340DK",
            "BOARD_NRF5340DK_NRF5340_CPUAPP",
            "BOARD_QUALIFIERS"
        ]
    );
    // variables are propagated to the source files
    match kconfig.entries.last() {
        Some(Entry::OSource(source)) => assert_eq!(
            symbols(&source.kconfigs[0].entries),
            vec!["FROM_NRF5340DK", "REDEFINED_NEW"]
        ),
        entry => panic!("unexpected entry {entry:?}"),
    }
}

#[test]
fn test_calls_are_replaced_everywhere() {
    assert_same(
        r#"
mainmenu "$(normalize_upper,main)"
menu "$(normalize_upper,a menu)"
	depends on $(normalize_upper,foo)
	visible if $(normalize_upper,bar)
comment "$(normalize_upper,a comment)"
	depends on $(yes,1)
endmenu
if $(yes,1) && $(normalize_upper,foo)
menuconfig $(normalize_upper,menu)
	bool "$(normalize_upper,prompt)" if $(yes)
endif
config B
	def_bool $(yes)
	default $(count,a,b) if $(normalize_upper,foo)
	select $(normalize_upper,foo)
	range $(count,a) $(count,a,b)
	depends on A || \
		$(normalize_upper,foo)
	help
	  $(normalize_upper,help) is a text
"#,
        r#"
mainmenu "MAIN"
menu "A_MENU"
	depends on FOO
	visible if BAR
comment "A_COMMENT"
	depends on y
endmenu
if y && FOO
menuconfig MENU
	bool "PROMPT" if y
endif
config B
	def_bool y
	default 2 if FOO
	select FOO
	range 1 2
	depends on A || \
		FOO
	help
	  $(normalize_upper,help) is a text
"#,
    );
}

#[test]
fn test_arguments() {
    let show = |call: &str| match &parse(&format!("config A\n\tstring {call}\n"))[..] {
        [Entry::Config(config)] => match &config.attributes[..] {
            [Attribute::Type(t)] => match &t.r#type {
                Type::String(Some(s)) => s.clone(),
                t => panic!("unexpected type {t:?}"),
            },
            a => panic!("unexpected attributes {a:?}"),
        },
        e => panic!("unexpected entries {e:?}"),
    };
    assert_eq!(show("$(show,a, b,)"), "a| b|");
    assert_eq!(show("$(show,(a,b),c)"), "(a,b)|c");
    assert_eq!(show("$(show,É,$(normalize_upper,b))"), "É|B");
}

// https://github.com/Mcdostone/nom-kconfig/issues/219
#[test]
fn test_macro_with_expanded_comma() {
    let kconfig = Parser::default()
        .var("comma", ",")
        .parse_str(
            r#"config AS_WRUSS
	def_bool $(as-instr64,wrussq %rax$(comma)(%rbx))
"#,
        )
        .unwrap();

    // Both operands belong to a single assembler instruction.
    let call = FunctionCall {
        name: "as-instr64".to_string(),
        parameters: vec![Parameter {
            tokens: vec![
                ExpressionToken::Literal("wrussq".to_string()),
                ExpressionToken::Space,
                ExpressionToken::Literal("%rax".to_string()),
                ExpressionToken::Variable("comma".to_string()),
                ExpressionToken::Literal("(%rbx)".to_string()),
            ],
        }],
    };
    let expression = Expression::Term(AndExpression::Term(Term::Atom(Atom::Macro(
        Macro::FunctionCall(call),
    ))));

    assert_eq!(
        kconfig.entries,
        [Entry::Config(Config {
            symbol: "AS_WRUSS".to_string(),
            attributes: vec![Attribute::Type(ConfigType {
                r#type: Type::DefBool(expression),
                r#if: None,
            })],
        })]
    );
}

#[test]
fn test_function_receives_an_expanded_comma_in_a_single_argument() {
    let kconfig = Parser::default()
        .var("comma", ",")
        .function("as-instr64", |args| {
            assert_eq!(args, ["wrussq %rax,(%rbx)"]);
            Ok("y".to_string())
        })
        .parse_str("config AS_WRUSS\n\tdef_bool $(as-instr64,wrussq %rax$(comma)(%rbx))\n")
        .unwrap();
    assert_eq!(kconfig.entries, parse("config AS_WRUSS\n\tdef_bool y\n"));
}

#[test]
fn test_simple_and_recursive_variables() {
    let variables = "X = old\nSIMPLE := $(normalize_upper,$(X))\nRECURSIVE = $(normalize_upper,$(X))\nX = new\n";
    assert_prompt(&format!("{variables}config A\n\tbool \"$(SIMPLE)\""), "OLD");
    assert_prompt(
        &format!("{variables}config A\n\tbool \"$(RECURSIVE)\""),
        "NEW",
    );
    assert_prompt("X = a\nX += b\nconfig A\n\tbool \"$(X)\"", "a b");
    assert_prompt(
        "greet = $(normalize_upper,$(1) $(2))\nconfig A\n\tbool \"$(greet,hello,you)\"",
        "HELLO_YOU",
    );

    let entries = parse("X := $(normalize_upper,a)\nY = $(normalize_upper,a)\n");
    assert!(matches!(
        &entries[0],
        Entry::VariableAssignment(VariableAssignment { right: Value::Literal(v), .. }) if v == "A"
    ));
    assert!(matches!(
        &entries[1],
        Entry::VariableAssignment(VariableAssignment {
            right: Value::FunctionCall(_),
            ..
        })
    ));
}

#[test]
/// https://github.com/zephyrproject-rtos/zephyr/blob/main/drivers/timer/Kconfig.stm32_lptim
fn test_multiline_macros() {
    assert_prompt(
        "X := \\\n\t$(normalize_upper,a)\nconfig A\n\tbool \"$(X)\"",
        "A",
    );
    assert_prompt("config A\n\tbool \"$(normalize_upper,\\\na)\"", "A");
    assert_prompt("config A\r\n\tbool \"$(normalize_upper,\\\r\na)\"", "A");
}

#[test]
#[cfg(feature = "display")]
fn test_unknown_functions_are_left_untouched() {
    let content =
        "config A\n\tdef_bool $(dt_compat_enabled,foo)\n\tdefault y if $(normalize,$(shell,ls))\n";
    let without_functions = parse_kconfig(KconfigInput::new_extra(
        content,
        KconfigFile::new(PathBuf::new(), PathBuf::from("Kconfig")),
    ))
    .unwrap()
    .1;
    assert_eq!(try_parse(content).unwrap(), without_functions);

    // a function is not called when one of its arguments is unknown
    match &parse("config A\n\tdef_bool $(normalize_upper,$(shell,ls))\n")[..] {
        [Entry::Config(config)] => assert!(matches!(
            &config.attributes[..],
            [Attribute::Type(t)] if matches!(&t.r#type, Type::DefBool(Expression::Term(_)))
                && t.to_string().contains("normalize_upper")
        )),
        entries => panic!("unexpected entries {entries:?}"),
    }
    assert_eq!(
        symbols(&parse("config BOARD_$(dt_compat_enabled,foo)\n\tbool\n")),
        ["BOARD_$(dt_compat_enabled,foo)"]
    );
}

#[test]
#[cfg(feature = "display")]
/// https://github.com/zephyrproject-rtos/zephyr/blob/main/drivers/ethernet/Kconfig.sam_gmac
fn test_variables_using_unknown_functions_are_left_untouched() {
    let content = "QUEUES := $(dt_node_int_prop_int,$(PATH),num-queues)\nconfig A\n\tint\n\trange 1 $(QUEUES)\n";
    match &parse(content)[..] {
        [_, Entry::Config(config)] => assert!(matches!(
            &config.attributes[..],
            [_, Attribute::Range(range)] if range.to_string().contains("QUEUES")
        )),
        entries => panic!("unexpected entries {entries:?}"),
    }
}

#[test]
fn test_recursive_definition_does_not_hang() {
    assert!(try_parse("X = $(X)$(Y)\nY = $(X)$(Y)\nconfig A\n\tbool \"$(X)\"\n").is_ok());
}

#[test]
fn test_function_call_alone() {
    assert!(matches!(
        &parse("$(nothing,a)\nconfig A\n\tbool\n")[..],
        [Entry::FunctionCall(_), Entry::Config(_)]
    ));
    assert_same("$(entry)\n", "comment \"generated\"\n");
}

#[test]
fn test_function_error() {
    let error = try_parse("config A\n\tbool\nconfig $(normalize_upper,a,b)\n\tbool\n").unwrap_err();
    assert_eq!(
        error.kind,
        ErrorKind::ExternalFunction("normalize_upper: expected 1 argument, got 2".to_string())
    );
    assert_eq!(error.line, 3);
    assert_eq!(
        error.to_string(),
        format!(
            r#"error[normalize_upper: expected 1 argument, got 2]: Something went wrong while parsing at the following location:
    Input file: Kconfig:3:15
 Resolved path: {}:3:15
   Parent file: 

The parser failed at the following input:
config $(normalize_upper,a,b)
	bool"#,
            file(&[]).full_path().display()
        )
    );
}

#[test]
fn test_function_error_in_expanded_text() {
    let functions = functions().with(
        "nested",
        |_| Ok("config $(normalize_upper,a,b)".to_string()),
    );
    let file = file(&[]).with_external_functions(functions);
    let resolved_path = file.full_path();
    let content = "config A\n\tbool\n$(nested)\n";
    let error = parse_kconfig(KconfigInput::new_extra(content, file)).unwrap_err();
    assert_eq!(
        error.kind,
        ErrorKind::ExternalFunction("normalize_upper: expected 1 argument, got 2".to_string())
    );
    assert_eq!(error.line, 3);
    assert_eq!(
        error.to_string(),
        format!(
            r#"error[normalize_upper: expected 1 argument, got 2]: Something went wrong while parsing at the following location:
    Input file: Kconfig:3:15
 Resolved path: {}:3:15
   Parent file: 

The parser failed at the following input:
$(nested)"#,
            resolved_path.display()
        )
    );
}

#[test]
fn test_expand_text() {
    let file = file(&[
        ("X", "a"),
        ("UNRESOLVED", "$(shell,ls)"),
        ("second", "$(2)"),
    ]);
    for (text, expected) in [
        ("${X} $(X)", "a a"),
        ("$(normalize_upper,${X})", "A"),
        // missing arguments of a macro are empty
        ("[$(second,1)]", "[]"),
        // unknown variables and functions
        ("${UNKNOWN} $(X)", "${UNKNOWN} a"),
        ("${UNRESOLVED} $(X)", "${UNRESOLVED} a"),
        ("$($(shell,ls),1) $(X)", "$($(shell,ls),1) a"),
        // not macros
        ("$(X) $ $X", "a $ $X"),
        ("$(X) $(X", "a $(X"),
        ("$(X) $((X)", "a $((X)"),
        ("$(X) ${X", "a ${X"),
        // escaped characters
        (r"\$(X) $(X)", r"\$(X) a"),
        (r"\É $(X)", r"\É a"),
        (r"$(X) \", r"a \"),
        (r#""\" # $(X)" # $(X)"#, r#""\" # a" # $(X)"#),
    ] {
        assert_eq!(
            expand_macros(&file, text, true).as_deref(),
            Ok(expected),
            "{text}"
        );
    }
}

#[test]
fn test_errors_in_expanded_text_point_to_the_original_line() {
    let error_line = |content: &str, text: &'static str| {
        let functions = ExternalFunctions::new().with("text", move |_| Ok(text.to_string()));
        let file = file(&[]).with_external_functions(functions);
        parse_kconfig(KconfigInput::new_extra(content, file))
            .unwrap_err()
            .line
    };
    let symbol = "config A\n\tbool\nconfig $(text)\n\tbool\n";
    assert_eq!(error_line(symbol, "B C"), 3);
    assert_eq!(error_line(symbol, "\"B\""), 3);
    let entry = "config A\n\tbool\n$(text)\n";
    assert_eq!(error_line(entry, "not an entry"), 3);
    assert_eq!(error_line(entry, "menu \"unterminated\""), 3);
}

#[test]
fn test_incomplete_is_propagated() {
    let result = expand_line::<(), _>(KconfigInput::new_extra("$(yes)", file(&[])), |_| {
        Err(nom::Err::Incomplete(nom::Needed::Unknown))
    });
    assert_eq!(result, Err(nom::Err::Incomplete(nom::Needed::Unknown)));
}

#[test]
fn test_comments_are_not_expanded() {
    assert_prompt(
        "config A\n\tbool \"$(normalize_upper,a) #1\" # $(normalize_upper,a,b)",
        "A #1",
    );
}

#[test]
fn test_external_functions_equality() {
    let functions = functions();
    assert_eq!(functions, functions.clone());
    assert_eq!(ExternalFunctions::new(), ExternalFunctions::default());
    assert_ne!(functions, ExternalFunctions::new());
    assert_eq!(
        format!(
            "{:?}",
            ExternalFunctions::new().with("yes", |_| Ok("y".to_string()))
        ),
        r#"{"yes"}"#
    );
}
