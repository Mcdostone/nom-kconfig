//! Rust replacements for the functions that Kconfig files normally delegate to external programs.
//!
//! Projects such as Zephyr extend Kconfig with [python functions](https://docs.zephyrproject.org/latest/build/kconfig/preprocessor-functions.html).
//! This parser cannot run python, but you can provide equivalent rust functions with
//! [`KconfigFile::with_external_functions`](crate::KconfigFile::with_external_functions).
//! Each call is then replaced by its result before being parsed.

use std::{collections::HashMap, fmt, rc::Rc};

use crate::KconfigFile;

type ExternalFunction = Rc<dyn Fn(&[String]) -> Result<String, String>>;

/// A set of rust functions callable from Kconfig files.
///
/// - Arguments are passed as they are written, leading spaces included: `$(add, 1)` gives `" 1"`.
/// - Returning an error stops the parsing.
/// - A function may be called several times for the same line, so it should not have side effects.
/// - Calls to functions that are not in the set are left untouched.
///
/// # Example
/// ```
/// use nom_kconfig::{external_functions::ExternalFunctions, parse_kconfig, Entry, KconfigFile, KconfigInput};
///
/// fn upper(args: &[String]) -> Result<String, String> {
///     match args {
///         [value] => Ok(value.to_uppercase()),
///         _ => Err(format!("expected 1 argument, got {}", args.len())),
///     }
/// }
///
/// let file = KconfigFile::default()
///     .with_external_functions(ExternalFunctions::new().with("upper", upper));
/// let input = KconfigInput::new_extra("config BOARD_$(upper,qemu)\n\tdef_bool y\n", file);
/// let (_, kconfig) = parse_kconfig(input).unwrap();
///
/// assert!(matches!(&kconfig.entries[0], Entry::Config(c) if c.symbol == "BOARD_QEMU"));
/// ```
#[derive(Clone, Default)]
pub struct ExternalFunctions {
    functions: Rc<HashMap<String, ExternalFunction>>,
    /// Message of the function that stopped the parsing. nom errors only carry the input, and the input carries this.
    pub(crate) error: Option<String>,
}

impl ExternalFunctions {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a function, or replaces the one already registered with this name.
    pub fn with<F>(mut self, name: impl Into<String>, function: F) -> Self
    where
        F: Fn(&[String]) -> Result<String, String> + 'static,
    {
        Rc::make_mut(&mut self.functions).insert(name.into(), Rc::new(function));
        self
    }

    pub fn is_empty(&self) -> bool {
        self.functions.is_empty()
    }
}

impl fmt::Debug for ExternalFunctions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut names: Vec<_> = self.functions.keys().collect();
        names.sort();
        f.debug_set().entries(names).finish()
    }
}

/// Functions cannot be compared: two sets are equal when they are both empty or clones of each other.
impl PartialEq for ExternalFunctions {
    fn eq(&self, other: &Self) -> bool {
        self.error == other.error
            && (Rc::ptr_eq(&self.functions, &other.functions)
                || (self.is_empty() && other.is_empty()))
    }
}

impl Eq for ExternalFunctions {}

/// Expands the macros of `text`. What cannot be computed is left as is.
/// When `is_statement` is true, a trailing comment is not expanded.
pub(crate) fn expand(file: &KconfigFile, text: &str, is_statement: bool) -> Result<String, String> {
    let mut expander = Expander {
        file,
        expanding: vec![],
    };
    Ok(expander.expand(text, None, is_statement)?.text)
}

struct Expansion {
    text: String,
    /// false when a part of the text could not be computed.
    resolved: bool,
}

impl Expansion {
    fn unresolved(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            resolved: false,
        }
    }
}

struct Expander<'a> {
    file: &'a KconfigFile,
    /// Variables being expanded, to stop on recursive definitions.
    expanding: Vec<String>,
}

impl Expander<'_> {
    /// `args` holds the values of `$(0)`, `$(1)`, etc. inside the body of a user-defined macro.
    fn expand(
        &mut self,
        text: &str,
        args: Option<&[String]>,
        is_statement: bool,
    ) -> Result<Expansion, String> {
        let mut result = Expansion {
            text: String::with_capacity(text.len()),
            resolved: true,
        };
        let mut quote = None;
        let mut rest = text;

        while let Some(c) = rest.chars().next() {
            let mut consumed = c.len_utf8();
            match c {
                '\\' => consumed += rest[1..].chars().next().map_or(0, char::len_utf8),
                '"' | '\'' if quote == Some(c) => quote = None,
                '"' | '\'' if quote.is_none() => quote = Some(c),
                '#' if is_statement && quote.is_none() => consumed = rest.len(),
                '$' => {
                    let expansion = if let Some(body) = rest.strip_prefix("$(") {
                        match closing_parenthesis(body) {
                            Some(end) => {
                                consumed = end + 3;
                                Some(self.expand_macro(&body[..end], args)?)
                            }
                            None => None,
                        }
                    } else if let Some(body) = rest.strip_prefix("${") {
                        match body.find('}') {
                            Some(end) => {
                                consumed = end + 3;
                                Some(match self.expand_variable(&body[..end], None)? {
                                    Some(expansion) if expansion.resolved => expansion,
                                    _ => Expansion::unresolved(&rest[..consumed]),
                                })
                            }
                            None => None,
                        }
                    } else {
                        None
                    };

                    if let Some(expansion) = expansion {
                        result.text.push_str(&expansion.text);
                        result.resolved &= expansion.resolved;
                        rest = &rest[consumed..];
                        continue;
                    }
                }
                _ => (),
            }
            result.text.push_str(&rest[..consumed]);
            rest = &rest[consumed..];
        }
        Ok(result)
    }

    /// Expands the content of `$(...)`.
    fn expand_macro(&mut self, body: &str, args: Option<&[String]>) -> Result<Expansion, String> {
        let raw = format!("$({body})");
        let mut parts = split_arguments(body).into_iter();
        let name = self.expand(parts.next().unwrap_or_default(), args, false)?;
        if !name.resolved {
            return Ok(Expansion::unresolved(raw));
        }
        let name = name.text.trim().to_string();

        if let (Some(args), Ok(index)) = (args, name.parse::<usize>()) {
            return Ok(Expansion {
                text: args.get(index).cloned().unwrap_or_default(),
                resolved: true,
            });
        }

        let mut call = vec![name.clone()];
        for part in parts {
            let argument = self.expand(part, args, false)?;
            if !argument.resolved {
                return Ok(Expansion::unresolved(raw));
            }
            call.push(argument.text);
        }

        // Same precedence as kconfiglib: variables first, then functions.
        let macro_args = (call.len() > 1).then_some(&call[..]);
        if let Some(expansion) = self.expand_variable(&name, macro_args)? {
            return Ok(if expansion.resolved {
                expansion
            } else {
                Expansion::unresolved(raw)
            });
        }
        match self.file.external_functions.functions.get(&name) {
            Some(function) => match function(&call[1..]) {
                Ok(text) => Ok(Expansion {
                    text,
                    resolved: true,
                }),
                Err(message) => Err(format!("{name}: {message}")),
            },
            None => Ok(Expansion::unresolved(raw)),
        }
    }

    /// Returns `None` when the variable is not defined, or is defined by itself.
    fn expand_variable(
        &mut self,
        name: &str,
        args: Option<&[String]>,
    ) -> Result<Option<Expansion>, String> {
        let value = match self.file.var(name) {
            Some(value) if !self.expanding.iter().any(|n| n == name) => value,
            _ => return Ok(None),
        };
        self.expanding.push(name.to_string());
        let expansion = self.expand(value, args, false);
        self.expanding.pop();
        expansion.map(Some)
    }
}

/// Position of the parenthesis closing a macro, `text` being what follows `$(`.
fn closing_parenthesis(text: &str) -> Option<usize> {
    let mut depth = 0;
    for (index, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' if depth == 0 => return Some(index),
            ')' => depth -= 1,
            _ => (),
        }
    }
    None
}

/// Splits on the commas that are not nested in parentheses.
fn split_arguments(text: &str) -> Vec<&str> {
    let mut depth = 0;
    text.split(|c| {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => (),
        }
        c == ',' && depth == 0
    })
    .collect()
}
