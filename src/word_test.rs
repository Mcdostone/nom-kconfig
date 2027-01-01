use crate::{word::parse_word, KconfigFile, KconfigInput};

fn parse(input: &str) -> Option<(String, String)> {
    let mut file = KconfigFile::default();
    file.set_global_vars(&[
        ("module", "DRIVER"),
        ("nested", "$(module)_X"),
        ("prefix", "P_$(1)"),
        ("spaces", "a b"),
        ("empty", ""),
    ]);
    parse_word(KconfigInput::new_extra(input, file))
        .ok()
        .map(|(rest, word)| (rest.to_string(), word))
}

#[test]
fn test_parse_word() {
    for (input, rest, word) in [
        ("FOO bool", " bool", "FOO"),
        ("A_$(module)_B\n\tbool", "\n\tbool", "A_DRIVER_B"),
        ("${module}_B", "", "DRIVER_B"),
        ("$(nested)", "", "DRIVER_X"),
        ("$(prefix,$(module))_Z y", " y", "P_DRIVER_Z"),
        ("$(prefix,\\\nA)\\\n_B", "", "P_A_B"),
        ("FOO$(empty)", "", "FOO"),
        // What cannot be computed is left as is.
        (
            "$(undefined, (a), b)_$(module)",
            "",
            "$(undefined, (a), b)_DRIVER",
        ),
        ("${undefined}_B", "", "${undefined}_B"),
    ] {
        assert_eq!(
            parse(input),
            Some((rest.to_string(), word.to_string())),
            "{input}"
        );
    }
}

#[test]
fn test_parse_word_invalid() {
    for input in [
        "",
        "$",
        "$(module",
        "${module",
        "$(a\n)",
        "$(spaces)",
        "$(empty)",
    ] {
        assert_eq!(parse(input), None, "{input}");
    }
}
