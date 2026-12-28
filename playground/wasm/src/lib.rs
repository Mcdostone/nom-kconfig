//! Bindings between the playground and the parser.
//!
//! The page creates a new WebAssembly instance for each parsing, so nothing is ever freed here
//! and a panic cannot affect the next parsing.

use std::{collections::HashMap, path::PathBuf};

use nom_kconfig::{error::Error, parse_kconfig, KconfigFile, KconfigInput};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct Request {
    pub source: String,
    #[serde(default)]
    pub variables: HashMap<String, String>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Response {
    /// The parsed file, already serialized: JavaScript would round the 64-bit integers.
    Ast(String),
    Error(ParsingError),
}

#[derive(Debug, PartialEq, Serialize)]
pub struct ParsingError {
    pub message: String,
    pub line: u32,
    /// Starts at 1, once the variables are replaced by their values.
    pub column: Option<usize>,
    /// What was left to parse.
    pub remaining: String,
}

pub fn parse_source(request: &Request) -> Response {
    let file = KconfigFile::new_with_vars(
        PathBuf::new(),
        PathBuf::from("Kconfig"),
        &request.variables,
        &HashMap::new(),
    );
    let content = file.preprocess_content(request.source.clone());
    let result = parse_kconfig(KconfigInput::new_extra(&content, file));
    match result {
        Ok((_, kconfig)) => Response::Ast(
            serde_json::to_string_pretty(&kconfig).expect("the AST is always serializable"),
        ),
        Err(error) => Response::Error(ParsingError {
            message: error.kind.to_string(),
            line: error.line,
            column: column(&content, &error),
            remaining: error.input,
        }),
    }
}

/// [Error::column] is an offset from the beginning of the file.
fn column(content: &str, error: &Error) -> Option<usize> {
    let before = content.get(..error.column)?;
    let line_start = before.rfind('\n').map_or(0, |newline| newline + 1);
    Some(before[line_start..].chars().count() + 1)
}

#[cfg(target_arch = "wasm32")]
mod ffi {
    use super::{parse_source, Request};

    #[link(wasm_import_module = "playground")]
    extern "C" {
        fn report_panic(message: *const u8, len: usize);
    }

    /// Reserves the memory where the page writes the request.
    #[no_mangle]
    pub extern "C" fn allocate(len: usize) -> *mut u8 {
        Box::leak(vec![0; len].into_boxed_slice()).as_mut_ptr()
    }

    /// Parses a JSON request and returns a JSON response: its address in the 32 high bits, its length in the low ones.
    ///
    /// # Safety
    /// `request` must come from [allocate], called with the same `len`.
    #[no_mangle]
    pub unsafe extern "C" fn parse(request: *const u8, len: usize) -> u64 {
        std::panic::set_hook(Box::new(|info| {
            let message = info.to_string();
            unsafe { report_panic(message.as_ptr(), message.len()) }
        }));

        let request = unsafe { std::slice::from_raw_parts(request, len) };
        let request: Request = serde_json::from_slice(request).expect("invalid request");
        let response = serde_json::to_vec(&parse_source(&request)).expect("invalid response");
        let response = Box::leak(response.into_boxed_slice());
        ((response.as_ptr() as u64) << 32) | response.len() as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(source: &str, variables: &[(&str, &str)]) -> Response {
        parse_source(&Request {
            source: source.to_string(),
            variables: variables
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
        })
    }

    #[test]
    fn test_ast() {
        let Response::Ast(ast) = parse("config $(NAME)\n\tbool\n", &[("NAME", "KVM")]) else {
            panic!("should be parsed");
        };
        assert!(ast.contains(r#""symbol": "KVM""#));
    }

    #[test]
    fn test_error_position() {
        let response = parse("config KVM\n\tbool\n\n  é oops\n", &[]);
        let Response::Error(error) = response else {
            panic!("should not be parsed: {response:?}");
        };
        assert_eq!((error.line, error.column), (4, Some(3)));
        assert_eq!(error.remaining, "é oops\n");
    }
}
