//! Bindings between the playground and the parser.
//!
//! A panic leaves the WebAssembly instance unusable: the page has to create a new one.

use std::collections::HashMap;

use nom_kconfig::Parser;
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Response {
    Ast(Ast),
    Error(ParsingError),
}

/// The parsed file, in each of the formats shown as text.
#[derive(Debug, PartialEq, Serialize)]
pub struct Ast {
    /// Already serialized: JavaScript would round the 64-bit integers.
    pub json: String,
    /// What `{:#?}` prints.
    pub debug: String,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct ParsingError {
    pub message: String,
    pub line: u32,
    /// What was left to parse.
    pub remaining: String,
}

pub fn parse_source(source: &str, variables: HashMap<String, String>) -> Response {
    let result = Parser::default().vars(variables).parse_str(source);
    match result {
        Ok(kconfig) => Response::Ast(Ast {
            json: serde_json::to_string_pretty(&kconfig).expect("the AST is always serializable"),
            debug: format!("{kconfig:#?}"),
        }),
        Err(error) => Response::Error(ParsingError {
            message: error.kind.to_string(),
            line: error.line,
            remaining: error.input,
        }),
    }
}

/// Called by the page. Returns a [Response]; a panic is thrown as a JavaScript error.
#[wasm_bindgen]
pub fn parse(source: &str, variables: JsValue) -> Result<JsValue, JsValue> {
    let variables = serde_wasm_bindgen::from_value(variables)?;
    let response = parse_source(source, variables);
    Ok(serde_wasm_bindgen::to_value(&response)?)
}

/// Runs once, when the module is instantiated.
#[wasm_bindgen(start)]
fn start() {
    std::panic::set_hook(Box::new(|info| wasm_bindgen::throw_str(&info.to_string())));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(source: &str, variables: &[(&str, &str)]) -> Response {
        let variables = variables
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect();
        parse_source(source, variables)
    }

    #[test]
    fn test_ast() {
        let Response::Ast(ast) = parse("config $(NAME)\n\tbool\n", &[("NAME", "KVM")]) else {
            panic!("should be parsed");
        };
        assert!(ast.json.contains(r#""symbol": "KVM""#));
        assert!(ast.debug.starts_with("Kconfig {\n"));
        assert!(ast.debug.contains(r#"symbol: "KVM","#));
    }

    #[test]
    fn test_error_position() {
        let response = parse("config KVM\n\tbool\n\n  é oops\n", &[]);
        let Response::Error(error) = response else {
            panic!("should not be parsed: {response:?}");
        };
        assert_eq!(error.line, 4);
        assert_eq!(error.remaining, "é oops\n");
    }
}
