use crate::{
    assert_parsing_eq,
    attribute::{
        r#macro::Macro,
        r#type::{parse_type, ConfigType, Type},
        AndExpression, Atom, Expression, ExpressionToken, FunctionCall, Parameter, Term,
    },
    symbol::{ConstantSymbol, Symbol},
    tristate::Tristate,
    Attribute,
};

#[test]
fn test_parse_type() {
    let input = " string";
    assert_parsing_eq!(
        parse_type,
        input,
        Ok((
            "",
            Attribute::Type(ConfigType {
                r#type: Type::String(None),
                r#if: None
            },)
        ))
    )
}

// 3.0.18/arch/arm/plat-tcc/Kconfig
#[test]
fn test_parse_type_with_weird_prompt() {
    let input = "bool TCC8000";
    assert_parsing_eq!(
        parse_type,
        input,
        Ok((
            "",
            Attribute::Type(ConfigType {
                r#type: Type::Bool(Some("TCC8000".to_string())),
                r#if: None
            },)
        ))
    )
}

// 3.0.18/arch/powerpc/kvm/Kconfig
#[test]
fn test_parse_type_bool() {
    let input = "bool";
    assert_parsing_eq!(
        parse_type,
        input,
        Ok((
            "",
            Attribute::Type(ConfigType {
                r#type: Type::Bool(None),
                r#if: None
            },)
        ))
    )
}

// 2.6.25/kernel/power/Kconfig
#[test]
fn test_parse_type_backslash() {
    let input = r#"bool "Enable freezer for suspend to RAM/standby" \
    if ARCH_WANTS_FREEZER_CONTROL || BROKEN"#;
    assert_parsing_eq!(
        parse_type,
        input,
        Ok((
            "",
            Attribute::Type(ConfigType {
                r#type: Type::Bool(Some(
                    "Enable freezer for suspend to RAM/standby".to_string()
                )),
                r#if: Some(Expression::Expression(vec!(
                    AndExpression::Term(Term::Atom(Atom::Symbol(Symbol::NonConstant(
                        "ARCH_WANTS_FREEZER_CONTROL".to_string()
                    )))),
                    AndExpression::Term(Term::Atom(Atom::Symbol(Symbol::NonConstant(
                        "BROKEN".to_string()
                    ))),)
                )))
            },)
        ))
    )
}

#[test]
fn test_parse_def_bool() {
    assert_parsing_eq!(
        parse_type,
        "def_bool     !PCI ",
        Ok((
            " ",
            Attribute::Type(ConfigType {
                r#type: Type::DefBool(Expression::Term(AndExpression::Term(Term::Not(
                    Atom::Symbol(Symbol::NonConstant("PCI".to_string()))
                )))),
                r#if: None
            })
        ))
    )
}

#[test]
fn test_parse_type_if() {
    assert_parsing_eq!(
        parse_type,
        r#"def_bool     !PCI  if NET"#,
        Ok((
            "",
            Attribute::Type(ConfigType {
                r#type: Type::DefBool(Expression::Term(AndExpression::Term(Term::Not(
                    Atom::Symbol(Symbol::NonConstant("PCI".to_string()))
                )))),
                r#if: Some(Expression::Term(AndExpression::Term(Term::Atom(
                    Atom::Symbol(Symbol::NonConstant("NET".to_string()))
                ))))
            })
        ))
    )
}

// 5.19.7/arch/x86/Kconfig.assembler
#[test]
fn test_parse_def_bool_function() {
    assert_parsing_eq!(
        parse_type,
        "def_bool $(as-instr,vpmovm2b %k1$(comma)%zmm5)",
        Ok((
            "",
            Attribute::Type(ConfigType {
                r#type: Type::DefBool(Expression::Term(AndExpression::Term(Term::Atom(
                    Atom::Macro(Macro::FunctionCall(FunctionCall {
                        name: "as-instr".to_string(),
                        parameters: vec!(Parameter {
                            tokens: vec!(
                                ExpressionToken::Literal("vpmovm2b".to_string()),
                                ExpressionToken::Space,
                                ExpressionToken::Literal("%k1".to_string()),
                                ExpressionToken::Variable("comma".to_string()),
                                ExpressionToken::Literal("%zmm5".to_string())
                            )
                        })
                    }))
                )))),
                r#if: None,
            })
        ))
    )
}

#[test]
fn test_parse_def_tristate() {
    assert_parsing_eq!(
        parse_type,
        "def_tristate m",
        Ok((
            "",
            Attribute::Type(ConfigType {
                r#type: Type::DefTristate(Expression::Term(AndExpression::Term(Term::Atom(
                    Atom::Symbol(Symbol::Constant(ConstantSymbol::Tristate(Tristate::Module)))
                )))),
                r#if: None
            })
        ))
    )
}

#[cfg(feature = "display")]
#[test]
fn test_type_to_string() {
    assert_eq!(
        "bool \"Support of rust\"",
        Type::Bool(Some("Support of rust".to_string())).to_string()
    );
    assert_eq!("tristate", Type::Tristate(None).to_string());
    assert_eq!("hex", Type::Hex(None).to_string());
    assert_eq!("int", Type::Int(None).to_string());
    assert_eq!("string", Type::String(None).to_string());
    assert_eq!(
        "def_bool y",
        Type::DefBool(Expression::Term(AndExpression::Term(Term::Atom(
            Atom::Symbol(Symbol::Constant(ConstantSymbol::Boolean(true)))
        ))))
        .to_string()
    );
    assert_eq!(
        "def_tristate m",
        Type::DefTristate(Expression::Term(AndExpression::Term(Term::Atom(
            Atom::Symbol(Symbol::Constant(ConstantSymbol::Tristate(Tristate::Module)))
        ))))
        .to_string()
    );
}

#[test]
#[cfg(all(feature = "kconfiglib", feature = "display"))]
fn test_kconfiglib_type_to_string() {
    assert_eq!(
        "def_int 34",
        Type::DefInt(Expression::Term(AndExpression::Term(Term::Atom(
            Atom::Symbol(Symbol::Constant(ConstantSymbol::Integer(34)))
        ))))
        .to_string()
    );
    assert_eq!(
        "def_hex 0x23",
        Type::DefHex(Expression::Term(AndExpression::Term(Term::Atom(
            Atom::Symbol(Symbol::Constant(ConstantSymbol::Hex("0x23".to_string())))
        ))))
        .to_string()
    );
    assert_eq!(
        r#"def_string "hello""#,
        Type::DefString(Expression::Term(AndExpression::Term(Term::Atom(
            Atom::Symbol(Symbol::Constant(ConstantSymbol::String(
                "hello".to_string()
            )))
        ))))
        .to_string()
    );
}

#[test]
fn test_type_with_prompt() {
    assert_parsing_eq!(
        parse_type,
        r#"bool "enable it for KVM""#,
        Ok((
            "",
            Attribute::Type(ConfigType {
                r#type: Type::Bool(Some("enable it for KVM".to_string())),
                r#if: None
            })
        ))
    )
}

#[cfg(feature = "display")]
#[test]
fn test_config_type_to_string() {
    assert_eq!(
        ConfigType {
            r#type: Type::Bool(None),
            r#if: None
        }
        .to_string(),
        "bool"
    );

    assert_eq!(
        ConfigType {
            r#type: Type::Bool(None),
            r#if: Some(Expression::Term(AndExpression::Term(Term::Atom(
                Atom::Symbol(Symbol::NonConstant("NET".to_string()))
            ))))
        }
        .to_string(),
        "bool if NET".to_string()
    );
}

/// https://github.com/zephyrproject-rtos/zephyr/blob/e2a556ff64170573f21a7e4d21fcb6286f5fb8eb/modules/hostap/Kconfig#L40
#[test]
#[cfg(feature = "kconfiglib")]
fn test_parse_def_int() {
    assert_parsing_eq!(
        parse_type,
        "def_int 34",
        Ok((
            "",
            Attribute::Type(ConfigType {
                r#type: Type::DefInt(Expression::Term(AndExpression::Term(Term::Atom(
                    Atom::Symbol(Symbol::Constant(ConstantSymbol::Integer(34)))
                )))),
                r#if: None
            })
        ))
    )
}

/// https://github.com/zephyrproject-rtos/zephyr/blob/e2a556ff64170573f21a7e4d21fcb6286f5fb8eb/share/sysbuild/Kconfig#L16
#[test]
#[cfg(feature = "kconfiglib")]
fn test_parse_def_hex() {
    assert_parsing_eq!(
        parse_type,
        "def_hex 0x23",
        Ok((
            "",
            Attribute::Type(ConfigType {
                r#type: Type::DefHex(Expression::Term(AndExpression::Term(Term::Atom(
                    Atom::Symbol(Symbol::Constant(ConstantSymbol::Hex("0x23".to_string())))
                )))),
                r#if: None
            })
        ))
    )
}

/// https://github.com/zephyrproject-rtos/zephyr/blob/e2a556ff64170573f21a7e4d21fcb6286f5fb8eb/share/sysbuild/Kconfig#L16
#[test]
#[cfg(feature = "kconfiglib")]
fn test_parse_def_string() {
    assert_parsing_eq!(
        parse_type,
        "def_string 'hello'",
        Ok((
            "",
            Attribute::Type(ConfigType {
                r#type: Type::DefString(Expression::Term(AndExpression::Term(Term::Atom(
                    Atom::Symbol(Symbol::Constant(ConstantSymbol::String(
                        "hello".to_string()
                    )))
                )))),
                r#if: None
            })
        ))
    )
}

/// https://github.com/zephyrproject-rtos/zephyr/blob/main/subsys/bluetooth/audio/Kconfig.micp#L22-L23
#[test]
fn c() {
    assert_parsing_eq!(
        parse_type,
        "int \"Audio Input Control Service instance count for \
	     Microphone Control Service Microphone Device\"",
        Ok((
            "",
            Attribute::Type(ConfigType {
                r#type: Type::Int(Some(
                    "Audio Input Control Service instance count for \
	     Microphone Control Service Microphone Device"
                        .to_string()
                )),
                r#if: None
            })
        ))
    )
}

/// https://github.com/torvalds/linux/blob/v7.3/sound/soc/codecs/Kconfig
#[test]
fn test_parse_type_followed_by_comment() {
    for (keyword, r#type) in [
        ("bool", Type::Bool(None)),
        ("boolean", Type::Bool(None)),
        ("tristate", Type::Tristate(None)),
        ("int", Type::Int(None)),
        ("hex", Type::Hex(None)),
        ("string", Type::String(None)),
    ] {
        let remaining = " # force RT5514_SPI to be built-in to avoid link errors\n\tdefault y";
        let input = format!("{keyword}{remaining}");
        assert_parsing_eq!(
            parse_type,
            &input,
            Ok((
                remaining,
                Attribute::Type(ConfigType { r#type, r#if: None })
            ))
        )
    }
}
