use crate::assert_parsing_eq;
use crate::attribute::parse_prompt_value;
#[cfg(feature = "display")]
use crate::{
    attribute::{AndExpression, Atom, Expression, Prompt, Term},
    Symbol,
};

#[test]
fn test_parse_prompt() {
    let input = "\"scripts/Kconfig.include\"";
    assert_parsing_eq!(
        parse_prompt_value,
        input,
        Ok(("", "scripts/Kconfig.include".to_string()))
    )
}

#[test]
fn test_parse_prompt_1() {
    let input = "\"Support in-kernel module decompression\"";
    assert_parsing_eq!(
        parse_prompt_value,
        input,
        Ok(("", "Support in-kernel module decompression".to_string()))
    )
}

// 3.0.18/arch/arm/plat-tcc/Kconfig
#[test]
fn test_parse_prompt_no_quote() {
    let input = " TCC8000";
    assert_parsing_eq!(parse_prompt_value, input, Ok(("", "TCC8000".to_string())))
}

#[test]
fn test_parse_prompt_no_quote_is_a_single_word() {
    for remaining in [" # a comment", " if ARM", "\n\tdefault y"] {
        let input = format!(" TCC8000{remaining}");
        assert_parsing_eq!(
            parse_prompt_value,
            &input,
            Ok((remaining, "TCC8000".to_string()))
        )
    }
}

#[cfg(feature = "display")]
#[test]
fn test_prompt_to_string() {
    assert_eq!(
        Prompt {
            prompt: "Support of KVM".to_string(),
            r#if: None
        }
        .to_string(),
        r#""Support of KVM""#
    );

    assert_eq!(
        Prompt {
            prompt: "Support of KVM".to_string(),
            r#if: Some(Expression::Term(AndExpression::Term(Term::Atom(
                Atom::Symbol(Symbol::NonConstant("KVM".to_string()))
            ))))
        }
        .to_string(),
        r#""Support of KVM" if KVM"#
    )
}

/// https://github.com/u-boot/u-boot/blob/e2fa3e570f83ab0f9ce667ddaec9dc738bcf05b9/net/Kconfig#L82-L88
#[test]
fn test_prompt_starting_with_hash() {
    let input = "\"# Support in-kernel module decompression\"";
    assert_parsing_eq!(
        parse_prompt_value,
        input,
        Ok(("", "# Support in-kernel module decompression".to_string()))
    )
}

/// https://github.com/torvalds/linux/blob/v7.3/rust/kernel/Kconfig.test
#[test]
fn test_parse_prompt_with_any_character_between_quotes() {
    for prompt in ["the Rust `bitfield!` macro", "é ~ @ \\\"quoted\\\"", ""] {
        let input = format!("\"{prompt}\" if KUNIT");
        assert_parsing_eq!(
            parse_prompt_value,
            &input,
            Ok((" if KUNIT", prompt.to_string()))
        )
    }
}
