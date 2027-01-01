//! Rust replacements for the functions that Kconfig files normally delegate to external programs.
//!
//! Projects such as Zephyr extend Kconfig with [python functions](https://docs.zephyrproject.org/latest/build/kconfig/preprocessor-functions.html).
//! This parser cannot run python, but you can provide equivalent rust functions with
//! [`KconfigFile::with_external_functions`](crate::KconfigFile::with_external_functions).
//! Each call is then replaced by its result before being parsed.

use std::{collections::HashMap, fmt, rc::Rc};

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
    pub(crate) functions: Rc<HashMap<String, ExternalFunction>>,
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
