use std::{io, path::PathBuf};

use crate::{error::ErrorKind, Entry, Kconfig, Parser};

fn parser() -> Parser {
    Parser::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests"))
}

fn symbols(kconfig: &Kconfig) -> Vec<&str> {
    kconfig
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Config(config) => Some(config.symbol.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn test_parse_file() {
    let kconfig = parser().parse_file("Kconfig.simple").unwrap();
    assert_eq!(kconfig.file, "Kconfig.simple");
    assert_eq!(symbols(&kconfig), ["KVM"]);
}

#[test]
fn test_parse_file_that_does_not_exist() {
    let error = parser().parse_file("does-not-exist").unwrap_err();
    assert_eq!(error.kind, ErrorKind::Io(io::ErrorKind::NotFound));
    assert_eq!(error.filename, PathBuf::from("does-not-exist"));
    assert_eq!(
        error.resolved_path,
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("does-not-exist")
    );
    assert!(error.to_string().starts_with("error[entity not found]"));
}

#[test]
fn test_parse_str() {
    let kconfig = parser().parse_str("config KVM\n\tbool\n").unwrap();
    assert_eq!(kconfig.file, "Kconfig");
    assert_eq!(symbols(&kconfig), ["KVM"]);
}

#[test]
fn test_parse_str_with_invalid_content() {
    let error = parser().parse_str("not a kconfig").unwrap_err();
    assert!(matches!(error.kind, ErrorKind::Nom(_)));
}

#[test]
fn test_macro_with_expanded_comma() {
    use crate::{
        attribute::{
            r#macro::Macro,
            r#type::{ConfigType, Type},
            AndExpression, Atom, Expression, ExpressionToken, FunctionCall, Parameter, Term,
        },
        entry::Config,
        Attribute,
    };

    let kconfig = parser()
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
fn test_parse_str_sources_files_from_the_root_directory() {
    let kconfig = parser()
        .var("NAME", "simple")
        .parse_str("source \"Kconfig.$(NAME)\"\n")
        .unwrap();
    let [Entry::Source(source)] = &kconfig.entries[..] else {
        panic!("expected a source, got {:?}", kconfig.entries);
    };
    assert_eq!(symbols(&source.kconfigs[0]), ["KVM"]);
}

#[test]
fn test_vars_are_added_to_the_previous_ones() {
    let kconfig = parser()
        .var("A", "1")
        .var("B", "2")
        .vars([("B", "3"), ("C", "4")])
        .parse_str("config X_$(A)_$(B)_$(C)\n\tbool\n")
        .unwrap();
    assert_eq!(symbols(&kconfig), ["X_1_3_4"]);
}

#[test]
fn test_changing_a_clone_keeps_the_original() {
    let original = parser().var("A", "1");
    let _ = original.clone().var("A", "2");
    let kconfig = original.parse_str("config X_$(A)\n\tbool\n").unwrap();
    assert_eq!(symbols(&kconfig), ["X_1"]);
}

#[test]
#[cfg(feature = "external-functions")]
fn test_functions() {
    let kconfig = parser()
        .function("upper", |args| Ok(args[0].to_uppercase()))
        .function("lower", |args| Ok(args[0].to_lowercase()))
        .parse_str("config $(upper,a)_$(lower,B)\n\tbool\n")
        .unwrap();
    assert_eq!(symbols(&kconfig), ["A_b"]);
}

#[test]
#[cfg(feature = "external-functions")]
fn test_local_variables_are_not_kept_between_calls() {
    let parser = parser().function("id", |args| Ok(args[0].clone()));
    let kconfig = parser
        .parse_str("LOCAL := FOO\nconfig $(id,$(LOCAL))\n\tbool\n")
        .unwrap();
    assert_eq!(symbols(&kconfig), ["FOO"]);

    // Nothing defines LOCAL anymore: the macro is left as is, which is not a valid symbol.
    let second = parser.parse_str("config $(id,$(LOCAL))\n\tbool\n");
    assert!(!matches!(&second, Ok(kconfig) if symbols(kconfig) == ["FOO"]));
}

/// Both contents must give the same entries, once the variable assignments are removed.
fn assert_expanded(content: &str, expected: &str) {
    let parse = |content| {
        let mut entries = parser().parse_str(content).unwrap().entries;
        entries.retain(|entry| !matches!(entry, Entry::VariableAssignment(_)));
        entries
    };
    assert_eq!(parse(content), parse(expected), "{content}");
}

#[test]
fn test_variables_are_expanded_without_external_functions() {
    for (content, expected) in [
        (
            "module = MY_DRIVER\nconfig $(module)_LOG\n\tbool \"Debug\"\n",
            "config MY_DRIVER_LOG\n\tbool \"Debug\"\n",
        ),
        (
            "m = A\nmenuconfig $(m)_X\n\tbool\n",
            "menuconfig A_X\n\tbool\n",
        ),
        (
            "name = Net\nconfig A\n\tbool \"Enable $(name)\"\n",
            "config A\n\tbool \"Enable Net\"\n",
        ),
        (
            "d = B\nconfig A\n\tbool\n\tdepends on $(d)\n",
            "config A\n\tbool\n\tdepends on B\n",
        ),
        (
            "suffix = simple\nsource \"Kconfig.$(suffix)\"\n",
            "source \"Kconfig.simple\"\n",
        ),
        // the value depends on the position in the file
        (
            "m = A\nconfig $(m)_X\n\tbool\nm = B\nconfig $(m)_X\n\tbool\n",
            "config A_X\n\tbool\nconfig B_X\n\tbool\n",
        ),
        // macros are not expanded in help texts
        (
            "n = X\nconfig A\n\tbool\n\thelp\n\t  text $(n)\n",
            "config A\n\tbool\n\thelp\n\t  text $(n)\n",
        ),
        // Linux, scripts/Kconfig.include
        (
            "empty :=\nspace := $(empty) $(empty)\nconfig A\n\tbool \"[$(empty)][$(space)]\"\n",
            "config A\n\tbool \"[][ ]\"\n",
        ),
    ] {
        assert_expanded(content, expected);
    }
}

#[test]
fn test_undefined_variables_are_kept_in_names() {
    for name in ["$(UNDEFINED)", "A_$(UNDEFINED)_B", "$($(UNDEFINED)_X)"] {
        let kconfig = parser()
            .parse_str(&format!("config {name}\n\tbool\n"))
            .unwrap();
        assert_eq!(symbols(&kconfig), [name]);
    }
    assert!(parser().parse_str("config $(UNCLOSED\n\tbool\n").is_err());
}
