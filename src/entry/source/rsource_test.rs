use std::path::PathBuf;

use crate::{
    entry::{parse_orsource, parse_rsource},
    Entry, Kconfig, KconfigFile, KconfigInput,
};

/// An input located in `tests/glob-fixtures/Kconfig`, with `tests` as root directory.
fn input(content: &str) -> KconfigInput<'_> {
    let root_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests");
    let file = PathBuf::from("glob-fixtures/Kconfig");
    KconfigInput::new_extra(content, KconfigFile::new(root_dir, file))
}

fn assert_glob_children(kconfigs: &[Kconfig]) {
    let files: Vec<_> = kconfigs.iter().map(|k| k.file.as_str()).collect();
    assert_eq!(
        files,
        [
            "glob-fixtures/source-child-a.Kconfig",
            "glob-fixtures/source-child-b.Kconfig"
        ]
    );
    for kconfig in kconfigs {
        assert!(matches!(kconfig.entries[..], [Entry::Config(_)]));
    }
}

#[test]
fn test_parse_rsource_is_relative_to_the_current_file() {
    let (_, source) = parse_rsource(input(r#"rsource "source-child-*.Kconfig""#)).unwrap();
    assert_glob_children(&source.kconfigs);
}

#[test]
fn test_parse_orsource_is_relative_to_the_current_file() {
    let (_, source) = parse_orsource(input(r#"orsource "source-child-*.Kconfig""#)).unwrap();
    assert_glob_children(&source.kconfigs);
}

#[test]
fn test_parse_orsource_does_not_exist() {
    let (_, source) = parse_orsource(input("orsource does-not-exist")).unwrap();
    assert_eq!(
        source.kconfigs,
        [Kconfig {
            file: "does-not-exist".to_string(),
            entries: vec![]
        }]
    );
}

#[test]
fn test_parse_rsource_outside_of_the_root_directory() {
    let res = parse_rsource(input(r#"rsource "../../Cargo.toml""#));
    assert!(res.is_err())
}
