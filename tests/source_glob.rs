#[cfg(feature = "glob-wildcard")]
use std::path::PathBuf;

#[cfg(feature = "glob-wildcard")]
use nom_kconfig::{entry::config::Config, Entry};
#[cfg(feature = "glob-wildcard")]
use nom_kconfig::{error::Error, parse_kconfig, Kconfig, KconfigFile, KconfigInput};

#[cfg(feature = "glob-wildcard")]
#[test]
fn test_source_glob_expands_and_parses_children() {
    let (_content, result) = parse_test_file("source-main.Kconfig");
    let result = result.unwrap();
    let source = source_entry(&result.1);

    assert_eq!(source.kconfigs.len(), 2);
    assert_eq!(
        source.kconfigs[0].file,
        "glob-fixtures/source-child-a.Kconfig"
    );
    assert_eq!(
        source.kconfigs[1].file,
        "glob-fixtures/source-child-b.Kconfig"
    );

    let symbols: Vec<&str> = source
        .kconfigs
        .iter()
        .flat_map(|s| &s.entries)
        .filter_map(config_symbol)
        .collect();

    assert!(symbols.contains(&"GLOB_CHILD_A"));
    assert!(symbols.contains(&"GLOB_CHILD_B"));
}

// #[test]
// fn test_source_glob_no_match_is_error() {
//     let (_content, result) = parse_test_file("source-main-no-match.Kconfig");
//     assert!(result.is_err());
// }

#[cfg(feature = "glob-wildcard")]
#[test]
fn test_source_literal_path_works_with_glob_feature() {
    let (_content, result) = parse_test_file("source-main-literal.Kconfig");
    let result = result.unwrap();
    let source = source_entry(&result.1);

    assert_eq!(source.kconfigs.len(), 1);
    assert_eq!(
        source.kconfigs[0].file,
        "glob-fixtures/source-child-a.Kconfig"
    );
    assert_eq!(
        config_symbol(&source.kconfigs[0].entries[0]),
        Some("GLOB_CHILD_A")
    );
}

#[cfg(feature = "glob-wildcard")]
fn parse_test_file(file_name: &str) -> (String, Result<(KconfigInput<'_>, Kconfig), Error>) {
    let tests_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests");
    let input_file = tests_dir.join("glob-fixtures").join(file_name);
    let kconfig_file: KconfigFile = KconfigFile::new(tests_dir, input_file.clone());

    let content = Box::leak(kconfig_file.read_to_string().unwrap().into_boxed_str());
    (
        content.to_string(),
        parse_kconfig(KconfigInput::new_extra(content, kconfig_file)),
    )
}

#[cfg(feature = "glob-wildcard")]
fn source_entry(result: &nom_kconfig::Kconfig) -> &nom_kconfig::entry::Source {
    match result.entries.first() {
        Some(Entry::Source(source)) => source,
        _ => panic!("expected a source entry"),
    }
}

#[cfg(feature = "glob-wildcard")]
fn config_symbol(entry: &Entry) -> Option<&str> {
    match entry {
        Entry::Config(Config { symbol, .. }) => Some(symbol.as_str()),
        _ => None,
    }
}
