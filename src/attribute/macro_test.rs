use crate::{
    assert_parsing_eq,
    attribute::r#macro::{parse_macro, Macro},
};

#[test]
fn test_parse_macro_double_quoted() {
    assert_parsing_eq!(
        parse_macro,
        r#""$(SRCARCH)""#,
        Ok((
            "",
            Macro::DoubleQuoted(Box::new(Macro::Variable("SRCARCH".to_string())))
        ))
    );
}

#[cfg(feature = "display")]
#[test]
fn test_macro_to_string() {
    let variable = Macro::Variable("SRCARCH".to_string());
    assert_eq!(variable.to_string(), "$(SRCARCH)");
    assert_eq!(
        Macro::DoubleQuoted(Box::new(variable)).to_string(),
        r#""$(SRCARCH)""#
    );
}
