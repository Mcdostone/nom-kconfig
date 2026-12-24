//! Property-based tests: each test states a rule that must hold for every generated input.
//!
//! When a property fails, proptest prints the smallest failing input it found and saves its seed
//! in `tests/properties.proptest-regressions`. Commit that file so the case is always replayed.

use nom_kconfig::{attribute::parse_help, parse_kconfig, KconfigInput};
use proptest::prelude::*;

fn input(content: &str) -> KconfigInput<'_> {
    KconfigInput::new_extra(content, Default::default())
}

/// Random sequences of Kconfig tokens: mostly invalid files, but close enough to reach deep parsers.
/// `source` is left out because it reads files from the disk.
/// `choice` is left out until the bug below on unclosed quotes is fixed.
fn kconfig_tokens() -> impl Strategy<Value = String> {
    let token = prop::sample::select(vec![
        "config",
        "menuconfig",
        "menu",
        "endmenu",
        "if",
        "endif",
        "comment",
        "mainmenu",
        "bool",
        "tristate",
        "string",
        "int",
        "hex",
        "default",
        "depends on",
        "select",
        "imply",
        "range",
        "prompt",
        "help",
        "A",
        "B",
        "y",
        "42",
        "0x1F",
        "\"",
        "'",
        "$(",
        "(",
        ")",
        ",",
        ":=",
        "=",
        "!=",
        "&&",
        "||",
        "!",
        "#",
        "\\",
        "\n",
        "\n\t",
        " ",
        "é",
    ]);
    prop::collection::vec(token, 0..40).prop_map(|tokens| tokens.join(" "))
}

/// A help text whose first line is never blank, since that line sets the indentation.
fn help_lines() -> impl Strategy<Value = Vec<String>> {
    let first_line = "[a-z]{1,10}";
    let other_lines = prop::collection::vec("|[a-z]{1,10}| {1,4}[a-z]{1,10}", 0..6);
    (first_line, other_lines).prop_map(|(first, others)| {
        let mut lines = vec![first];
        lines.extend(others);
        lines
    })
}

proptest! {
    #[test]
    fn any_text_never_panics(content in "\\PC*") {
        let _ = parse_kconfig(input(&content));
    }

    #[test]
    fn kconfig_tokens_never_panic(content in kconfig_tokens()) {
        let _ = parse_kconfig(input(&content));
    }

    #[test]
    fn choice_with_an_unclosed_quote_never_panics(name in "[a-z]{0,8}") {
        let _ = parse_kconfig(input(&format!("choice \"{name}")));
    }

    #[test]
    fn help_keeps_the_text_without_its_indentation(lines in help_lines(), indent in "[ \t]{1,8}") {
        let mut content = String::from("help\n");
        for line in &lines {
            if !line.is_empty() {
                content.push_str(&indent);
                content.push_str(line);
            }
            content.push('\n');
        }

        let (_, text) = parse_help(input(&content)).unwrap();

        let expected = lines.join("\n");
        prop_assert_eq!(text, expected.trim_end());
    }
}

/// These properties print the parsed value, which needs the `display` feature.
#[cfg(feature = "display")]
mod round_trip {
    use super::*;
    use nom_kconfig::attribute::{parse_expression, parse_range, range::RangeBound, Expression};

    /// Builds valid expressions, from a single symbol up to nested `&&`, `||`, `!` and parentheses.
    fn expression() -> impl Strategy<Value = String> {
        let leaf = prop_oneof![
            "[A-Z][A-Z0-9_]{0,8}",
            "\"[a-z ]{0,8}\"",
            ("[A-Z]{1,5}", "=|!=|<|<=|>|>=", "[A-Z]{1,5}")
                .prop_map(|(left, operator, right)| format!("{left} {operator} {right}")),
        ];
        leaf.prop_recursive(4, 32, 2, |inner| {
            prop_oneof![
                (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("{a} && {b}")),
                (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("{a} || {b}")),
                inner.clone().prop_map(|e| format!("({e})")),
                inner.prop_map(|e| format!("!({e})")),
            ]
        })
    }

    /// Parses an expression and checks that nothing is left over.
    fn parse_all(content: &str) -> Expression {
        let (remaining, expression) = parse_expression(input(content)).unwrap();
        assert_eq!(*remaining.fragment(), "", "unparsed input in {content:?}");
        expression
    }

    proptest! {
        #[test]
        fn expression_survives_printing(content in expression()) {
            let parsed = parse_all(&content);
            prop_assert_eq!(parse_all(&parsed.to_string()), parsed);
        }

        #[test]
        fn single_quoted_string_survives_printing(content in "'[a-z\" ]{0,8}'") {
            let parsed = parse_all(&content);
            prop_assert_eq!(parse_all(&parsed.to_string()), parsed);
        }

        #[test]
        fn range_keeps_its_bounds(a in any::<i64>(), b in any::<i64>()) {
            let text = format!("range {a} {b}");
            let (_, range) = parse_range(KconfigInput::new_extra(&text, Default::default())).unwrap();
            prop_assert_eq!(range.lower_bound, RangeBound::Number(a));
            prop_assert_eq!(range.upper_bound, RangeBound::Number(b));
        }
    }
}
