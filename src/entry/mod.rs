//! Module defining the different Kconfig entries.
//! Most entries define a config option; all other entries help to organize them. [https://www.kernel.org/doc/html/next/kbuild/kconfig-language.html#menu-entries](https://www.kernel.org/doc/html/next/kbuild/kconfig-language.html#menu-entries)

use nom::{branch::alt, combinator::map, multi::many0, sequence::delimited, IResult, Parser};
#[cfg(feature = "deserialize")]
use serde::Deserialize;
#[cfg(feature = "serialize")]
use serde::Serialize;

#[cfg(feature = "kconfiglib")]
use crate::entry::configdefault::{parse_configdefault, ConfigDefault};

#[cfg(not(feature = "external-functions"))]
use crate::attribute::function::parse_function_call;
#[cfg(feature = "external-functions")]
use crate::expand::parse_function_call_entry;
use crate::{
    attribute::function::FunctionCall,
    util::{ws, ws_comment},
    KconfigInput,
};

pub use self::{
    choice::{parse_choice, Choice},
    comment::{parse_comment, Comment},
    config::{parse_config, Config},
    function::{parse_function, Function},
    main_menu::{parse_main_menu, MainMenu},
    menu::{parse_menu, Menu},
    menuconfig::{parse_menu_config, MenuConfig},
    r#if::{parse_if, If},
    source::{parse_source, Source},
    variable::{parse_variable_assignment, Value, VariableAssignment, VariableIdentifier},
};

#[cfg(feature = "kconfiglib")]
use crate::entry::source::{
    parse_orsource, parse_osource, parse_rsource, OSource, OrSource, RSource,
};

pub mod choice;
pub mod comment;
pub mod config;
#[cfg(feature = "kconfiglib")]
pub mod configdefault;
pub mod function;
pub mod r#if;
pub mod main_menu;
pub mod menu;
pub mod menuconfig;
pub mod source;
pub mod variable;

/// Official documentation about the different entries: [https://www.kernel.org/doc/html/next/kbuild/kconfig-language.html#menu-entries](https://www.kernel.org/doc/html/next/kbuild/kconfig-language.html#menu-entries)
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "hash", derive(Hash))]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "deserialize", derive(Deserialize))]
pub enum Entry {
    Config(Config),
    Choice(Choice),
    MenuConfig(MenuConfig),
    Menu(Menu),
    Comment(Comment),
    Source(Source),
    VariableAssignment(VariableAssignment),
    FunctionCall(FunctionCall),
    Function(Function),
    If(If),
    MainMenu(MainMenu),
    #[cfg(feature = "kconfiglib")]
    ConfigDefault(ConfigDefault),
    #[cfg(feature = "kconfiglib")]
    OSource(OSource),
    #[cfg(feature = "kconfiglib")]
    RSource(RSource),
    #[cfg(feature = "kconfiglib")]
    OrSource(OrSource),
}

pub fn parse_entry(input: KconfigInput) -> IResult<KconfigInput, Entry> {
    alt((
        #[cfg(feature = "kconfiglib")]
        // Order matters here (configdefault must be parsed before config)
        map(ws(parse_configdefault), Entry::ConfigDefault),
        map(ws(parse_config), Entry::Config),
        map(ws(parse_choice), Entry::Choice),
        map(ws(parse_menu_config), Entry::MenuConfig),
        //map(ws(parse_function), Entry::Function),
        map(ws(parse_main_menu), Entry::MainMenu),
        map(ws(parse_if), Entry::If),
        map(ws(parse_menu), Entry::Menu),
        map(ws(parse_comment), Entry::Comment),
        map(ws(parse_source), Entry::Source),
        #[cfg(feature = "kconfiglib")]
        map(ws(parse_osource), Entry::OSource),
        #[cfg(feature = "kconfiglib")]
        map(ws(parse_rsource), Entry::RSource),
        #[cfg(feature = "kconfiglib")]
        map(ws(parse_orsource), Entry::OrSource),
        map(ws(parse_variable_assignment), Entry::VariableAssignment),
        #[cfg(feature = "external-functions")]
        parse_function_call_entry,
        #[cfg(not(feature = "external-functions"))]
        map(ws(parse_function_call), Entry::FunctionCall),
    ))
    .parse(input)
}

pub fn parse_entries(input: KconfigInput) -> IResult<KconfigInput, Vec<Entry>> {
    delimited(ws_comment, many0(parse_entry), ws_comment).parse(input)
}

#[cfg(test)]
pub mod mod_test;

#[cfg(test)]
pub mod choice_test;
#[cfg(test)]
mod comment_test;
#[cfg(test)]
mod config_test;
#[cfg(test)]
mod function_test;
#[cfg(test)]
pub mod if_test;
#[cfg(test)]
mod main_menu_test;
#[cfg(test)]
mod menu_test;
#[cfg(test)]
mod menuconfig_test;
#[cfg(test)]
mod variable_test;

#[cfg(test)]
#[cfg(feature = "kconfiglib")]
mod configdefault_test;
