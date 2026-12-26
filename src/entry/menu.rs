use nom::{
    branch::alt,
    bytes::complete::tag,
    combinator::{cut, map},
    multi::many0,
    sequence::{pair, preceded, terminated},
    IResult, Parser,
};
#[cfg(feature = "deserialize")]
use serde::Deserialize;
#[cfg(feature = "serialize")]
use serde::Serialize;

use crate::{
    attribute::{
        depends_on::DependsOn, parse_depends_on, parse_prompt_value, parse_visible,
        visible::Visible,
    },
    expand::{expand_attribute, expand_line},
    util::ws,
    KconfigInput,
};

use super::{parse_entry, Entry};

/// This defines a menu block, see ["Menu structure"](https://www.kernel.org/doc/html/latest/kbuild/kconfig-language.html#menu-structure) for more information. The only possible options are dependencies and "visible" attributes.
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "hash", derive(Hash))]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "deserialize", derive(Deserialize))]
pub struct Menu {
    pub prompt: String,
    #[cfg_attr(
        any(feature = "serialize", feature = "deserialize"),
        serde(skip_serializing_if = "Option::is_none")
    )]
    pub visible: Option<Visible>,
    pub depends_on: Vec<DependsOn>,
    pub entries: Vec<Entry>,
}

/// The only attributes allowed in a menu block.
enum MenuAttribute {
    DependsOn(DependsOn),
    Visible(Visible),
}

fn parse_menu_attributes(input: KconfigInput) -> IResult<KconfigInput, Vec<MenuAttribute>> {
    many0(alt((
        map(
            ws(|i| expand_attribute(i, parse_depends_on)),
            MenuAttribute::DependsOn,
        ),
        map(
            ws(|i| expand_attribute(i, parse_visible)),
            MenuAttribute::Visible,
        ),
    )))
    .parse(input)
}

pub fn parse_menu(input: KconfigInput) -> IResult<KconfigInput, Menu> {
    let (input, mut menu) = map(
        preceded(
            ws(tag("menu")),
            pair(
                ws(|i| expand_line(i, parse_prompt_value)),
                ws(parse_menu_attributes),
            ),
        ),
        |(prompt, attributes)| {
            let mut menu = Menu {
                prompt: prompt.to_string(),
                ..Default::default()
            };
            for attribute in attributes {
                match attribute {
                    MenuAttribute::Visible(a) => menu.visible = Some(a),
                    MenuAttribute::DependsOn(a) => menu.depends_on.push(a),
                }
            }
            menu
        },
    )
    .parse(input)?;

    let (input, entries) =
        cut(terminated(many0(ws(parse_entry)), ws(tag("endmenu")))).parse(input)?;
    menu.entries = entries;
    Ok((input, menu))
}
