#![allow(clippy::result_large_err)]

//! # nom-kconfig
//!
//! A parser for kconfig files. The parsing is done with [nom](https://github.com/rust-bakery/nom).
//!
//! ```no_run
//! use nom_kconfig::Parser;
//!
//! // curl https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-6.4.9.tar.xz | tar -xJ -C /tmp/
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let kconfig = Parser::new("/tmp/linux-6.4.9")
//!         .var("SRCARCH", "x86")
//!         .parse_file("Kconfig")?;
//!     println!("{:?}", kconfig);
//!     Ok(())
//! }
//! ```

pub mod attribute;
pub mod entry;
pub mod error;
mod expand;
#[cfg(feature = "external-functions")]
pub mod external_functions;
pub mod kconfig;
pub mod kconfig_file;
mod parser;
pub mod string;
pub mod symbol;
pub mod tristate;
pub mod util;
mod word;

pub use self::attribute::Attribute;
pub use self::entry::Entry;
pub use self::kconfig::{parse_kconfig, Kconfig};
pub use self::parser::Parser;
pub use self::symbol::Symbol;
pub use kconfig_file::KconfigFile;
use nom_locate::LocatedSpan;

/// [KconfigInput] is a struct gathering a [KconfigFile] and its associated content.
pub type KconfigInput<'a> = LocatedSpan<&'a str, KconfigFile>;

#[cfg(test)]
pub mod error_test;
#[cfg(all(test, feature = "external-functions"))]
mod external_functions_test;
#[cfg(test)]
pub mod kconfig_file_test;
#[cfg(test)]
pub mod kconfig_test;
#[cfg(test)]
pub mod lib_test;
mod number;
#[cfg(test)]
mod parser_test;
#[cfg(test)]
pub mod string_test;
#[cfg(test)]
pub mod symbol_test;
#[cfg(test)]
pub mod tristate_test;
#[cfg(test)]
pub mod util_test;
#[cfg(test)]
mod word_test;

#[macro_export]
macro_rules! assert_parsing_eq {
    ($fn:ident, $input:expr, $expected:expr) => {{
        use std::collections::HashMap;
        use $crate::KconfigFile;
        use $crate::KconfigInput;

        let mut variables = HashMap::new();
        variables.insert("SUBARCH", "x86");
        let kconfig_file = KconfigFile::new_with_vars(
            Default::default(),
            Default::default(),
            &variables,
            &HashMap::default(),
        );

        let res = $fn(KconfigInput::new_extra($input, kconfig_file))
            .map(|r| (r.0.fragment().to_owned(), r.1));
        assert_eq!(res, $expected)
    }};
}
