use std::{
    path::{Path, PathBuf},
    rc::Rc,
};

use crate::{
    error::{Error, ErrorKind},
    parse_kconfig, Kconfig, KconfigFile, KconfigInput,
};

/// Parses the Kconfig files of a project.
///
/// A parser can be used several times: variables assigned by a file are not visible to the next one.
///
/// # Example
/// ```no_run
/// use nom_kconfig::Parser;
///
/// # fn main() -> Result<(), nom_kconfig::error::Error> {
/// let kconfig = Parser::new("/tmp/linux-6.4.9")
///     .var("SRCARCH", "x86")
///     .parse_file("Kconfig")?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Default)]
pub struct Parser {
    /// Cloned for each parsed file.
    template: KconfigFile,
}

impl Parser {
    /// `root_dir` is the directory used to resolve the parsed files and the ones they source.
    pub fn new(root_dir: impl Into<PathBuf>) -> Self {
        Self {
            template: KconfigFile::new(root_dir.into(), PathBuf::new()),
        }
    }

    /// Defines a variable, or replaces the one already defined with this name.
    pub fn var(self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.vars([(name, value)])
    }

    /// Defines several variables, in addition to the ones already defined.
    pub fn vars<K, V>(mut self, vars: impl IntoIterator<Item = (K, V)>) -> Self
    where
        K: Into<String>,
        V: Into<String>,
    {
        Rc::make_mut(&mut self.template.global_vars).extend(
            vars.into_iter()
                .map(|(name, value)| (name.into(), value.into())),
        );
        self
    }

    /// Provides the rust function to call when a macro such as `$(name,argument)` is met.
    /// See [ExternalFunctions](crate::external_functions::ExternalFunctions).
    #[cfg(feature = "external-functions")]
    pub fn function<F>(mut self, name: impl Into<String>, function: F) -> Self
    where
        F: Fn(&[String]) -> Result<String, String> + 'static,
    {
        self.template.external_functions = self.template.external_functions.with(name, function);
        self
    }

    /// Reads and parses a file. A relative path is resolved from the root directory.
    pub fn parse_file(&self, file: impl AsRef<Path>) -> Result<Kconfig, Error> {
        let file = self.kconfig_file(file.as_ref());
        match file.read_to_string() {
            Ok(content) => parse(&content, file),
            Err(error) => Err(Error {
                resolved_path: file.full_path(),
                filename: file.file,
                parent_file: None,
                line: 0,
                column: 0,
                kind: ErrorKind::Io(error.kind()),
                input: "Input is not available".to_string(),
            }),
        }
    }

    /// Parses `content` as if it was the file `Kconfig` of the root directory.
    ///
    /// # Example
    /// ```
    /// use nom_kconfig::{Entry, Parser};
    ///
    /// let kconfig = Parser::default().parse_str("config KVM\n\tbool\n").unwrap();
    /// assert!(matches!(&kconfig.entries[0], Entry::Config(c) if c.symbol == "KVM"));
    /// ```
    pub fn parse_str(&self, content: &str) -> Result<Kconfig, Error> {
        let file = self.kconfig_file(Path::new("Kconfig"));
        parse(&file.preprocess_content(content.to_string()), file)
    }

    fn kconfig_file(&self, file: &Path) -> KconfigFile {
        KconfigFile {
            file: file.to_path_buf(),
            ..self.template.clone()
        }
    }
}

fn parse(content: &str, file: KconfigFile) -> Result<Kconfig, Error> {
    parse_kconfig(KconfigInput::new_extra(content, file)).map(|(_, kconfig)| kconfig)
}
