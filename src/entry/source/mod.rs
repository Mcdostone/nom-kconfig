#[cfg(feature = "kconfiglib")]
mod orsource;
#[cfg(feature = "kconfiglib")]
mod osource;
#[cfg(feature = "kconfiglib")]
mod rsource;
#[allow(clippy::module_inception)]
mod source;

use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{alphanumeric1, one_of},
    combinator::{cut, map, recognize},
    error::{Error, ErrorKind, ParseError},
    multi::many1,
    sequence::delimited,
    IResult, Parser,
};

#[cfg(feature = "kconfiglib")]
pub use self::{
    orsource::parse_orsource, orsource::OrSource, osource::parse_osource, osource::OSource,
    rsource::parse_rsource, rsource::RSource,
};
pub use source::{parse_source, Source};
#[cfg(all(feature = "debug", feature = "glob-wildcard"))]
use tracing::debug;
#[cfg(all(feature = "debug", feature = "kconfiglib"))]
use tracing::error;

use crate::{
    expand::expand_line,
    util::{ws, wsi},
    Kconfig, KconfigFile,
};
use crate::{kconfig::private_parse_kconfig, KconfigInput};

#[cfg(feature = "glob-wildcard")]
pub use glob::glob;
use std::collections::HashMap;
#[cfg(feature = "glob-wildcard")]
use std::path::PathBuf;

#[cfg(all(test, feature = "kconfiglib"))]
mod rsource_test;
#[cfg(test)]
mod source_test;

#[cfg(feature = "glob-wildcard")]
enum JoinPathMode {
    #[cfg(feature = "kconfiglib")]
    Relative,
    Root,
}

pub(crate) fn parse_filepath(input: KconfigInput<'_>) -> IResult<KconfigInput<'_>, &str> {
    map(
        recognize(ws(many1(alt((
            alphanumeric1::<KconfigInput, _>,
            recognize(one_of(".$(){}*-_$+@/")),
        ))))),
        |d| d.fragment().to_owned(),
    )
    .parse(input)
}

fn parse_quoted_filepath(input: KconfigInput) -> IResult<KconfigInput, String> {
    expand_line(input, |i| {
        map(
            wsi(alt((
                delimited(tag("\""), parse_filepath, tag("\"")),
                parse_filepath,
            ))),
            |file| file.to_string(),
        )
        .parse(i)
    })
}

#[allow(clippy::type_complexity)]
fn parse_source_kconfig(
    input: KconfigInput,
    source_kconfig_file: KconfigFile,
) -> Result<(HashMap<String, String>, Kconfig), nom::Err<Error<KconfigInput>>> {
    // A path with a macro that could not be expanded, like an undefined variable, can't be read.
    let path = source_kconfig_file.full_path().display().to_string();
    if path.contains("$(") || path.contains("${") {
        return Ok((
            HashMap::new(),
            Kconfig {
                file: path,
                entries: vec![],
            },
        ));
    }

    let source_content = source_kconfig_file
        .read_to_string()
        .map_err(|_| nom::Err::Error(Error::from_error_kind(input.clone(), ErrorKind::Fail)));

    #[cfg(feature = "kconfiglib")]
    {
        // TODO
        // if the file doesn't exist, it's probably because the filename is dynamically generated with macros/variables.
        // In that case, we can return an empty Kconfig instead of failing to parse the source file.
        //
        // This is not the best solution !
        if source_content.is_err() {
            #[cfg(feature = "debug")]
            error!(
                "I tried to parse the source file '{}' defined in '{}'. This is likely because the filename is dynamically generated with macros/variables that are not supported yet. Returning an empty Kconfig for this source file.",
                source_kconfig_file.full_path().display(),
                input.extra.full_path().display()
            );
            return Ok((
                input.extra.vars(),
                Kconfig {
                    file: source_kconfig_file.full_path().display().to_string(),
                    entries: vec![],
                },
            ));
        }
    }

    let source_content = source_content?;

    #[allow(clippy::let_and_return)]
    let x = match cut(private_parse_kconfig).parse(KconfigInput::new_extra(
        &source_content,
        source_kconfig_file.clone(),
    )) {
        Ok((d, kconfig)) => Ok(((*d.extra.local_vars).clone(), kconfig)),
        Err(e) => match e {
            nom::Err::Incomplete(needed) => {
                return Err(nom::Err::Incomplete(needed));
            }
            nom::Err::Error(e) => {
                return Err(nom::Err::Error(Error::new(
                    unsafe {
                        KconfigInput::new_from_raw_offset(
                            e.input.location_offset(),
                            e.input.location_line(),
                            String::leak(e.input.fragment().to_string()),
                            e.input.extra,
                        )
                    },
                    e.code,
                )))
            }
            nom::Err::Failure(e) => {
                return Err(nom::Err::Failure(Error::new(
                    unsafe {
                        KconfigInput::new_from_raw_offset(
                            e.input.location_offset(),
                            e.input.location_line(),
                            String::leak(e.input.fragment().to_string()),
                            e.input.extra,
                        )
                    },
                    e.code,
                )));
            }
        },
    };
    x
}

#[cfg(feature = "glob-wildcard")]
fn expand_source_files<'a>(
    input: KconfigInput<'a>,
    file: &str,
    mode: JoinPathMode,
) -> Result<Vec<PathBuf>, nom::Err<Error<KconfigInput<'a>>>> {
    let mut expanded_files = Vec::new();
    let prefix_path = match mode {
        #[cfg(feature = "kconfiglib")]
        JoinPathMode::Relative => input.extra.full_path().parent().unwrap().to_path_buf(),
        JoinPathMode::Root => input.extra.root_dir.clone(),
    };

    let full_path_pattern = prefix_path.join(file);
    let paths: Vec<PathBuf> = glob(&full_path_pattern.display().to_string())
        .map_err(|_| nom::Err::Error(Error::from_error_kind(input.clone(), ErrorKind::Fail)))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| nom::Err::Error(Error::from_error_kind(input.clone(), ErrorKind::Fail)))?;

    if paths.is_empty() {
        return Ok(vec![prefix_path.join(file)]);
    }
    for source_path in paths {
        let source_path = source_path.canonicalize().unwrap();
        let source_path_without_root = source_path
            // TODO need to canonicalize because of macOS weird filepath for temp directories
            // /var/folder
            // and /private/var/folder
            .strip_prefix(input.extra.root_dir.canonicalize().unwrap())
            .map_err(|_| nom::Err::Error(Error::from_error_kind(input.clone(), ErrorKind::Fail)))?;
        expanded_files.push(source_path_without_root.to_path_buf());
    }

    expanded_files.sort();
    if expanded_files.is_empty() {
        #[cfg(feature = "debug")]
        debug!("No expanded files found");
        return Err(nom::Err::Error(Error::from_error_kind(
            input,
            ErrorKind::Fail,
        )));
    }

    Ok(expanded_files)
}

#[cfg(test)]
use crate::assert_parsing_eq;

#[test]
fn test_parse_filepath() {
    assert_parsing_eq!(
        parse_filepath,
        "u-boot/board/sagem/f@st1704/Kconfig",
        Ok(("", "u-boot/board/sagem/f@st1704/Kconfig"))
    );

    assert_parsing_eq!(
        parse_filepath,
        "u-boot/board/l+g/vinco/Kconfig",
        Ok(("", "u-boot/board/l+g/vinco/Kconfig"))
    );
}
