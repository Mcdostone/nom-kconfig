use std::{io, path::PathBuf};

use crate::{error::ErrorKind, Entry, Kconfig, Parser};

fn parser() -> Parser {
    Parser::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests"))
}

fn symbols(kconfig: &Kconfig) -> Vec<&str> {
    kconfig
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Config(config) => Some(config.symbol.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn test_parse_file() {
    let kconfig = parser().parse_file("Kconfig.simple").unwrap();
    assert_eq!(kconfig.file, "Kconfig.simple");
    assert_eq!(symbols(&kconfig), ["KVM"]);
}

#[test]
fn test_parse_file_that_does_not_exist() {
    let error = parser().parse_file("does-not-exist").unwrap_err();
    assert_eq!(error.kind, ErrorKind::Io(io::ErrorKind::NotFound));
    assert_eq!(error.filename, PathBuf::from("does-not-exist"));
    assert_eq!(
        error.resolved_path,
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("does-not-exist")
    );
    assert!(error.to_string().starts_with("error[entity not found]"));
}

#[test]
fn test_parse_str() {
    let kconfig = parser().parse_str("config KVM\n\tbool\n").unwrap();
    assert_eq!(kconfig.file, "Kconfig");
    assert_eq!(symbols(&kconfig), ["KVM"]);
}

#[test]
fn test_parse_str_with_invalid_content() {
    let error = parser().parse_str("not a kconfig").unwrap_err();
    assert!(matches!(error.kind, ErrorKind::Nom(_)));
}

#[test]
fn test_parse_str_sources_files_from_the_root_directory() {
    let kconfig = parser()
        .var("NAME", "simple")
        .parse_str("source \"Kconfig.$(NAME)\"\n")
        .unwrap();
    let [Entry::Source(source)] = &kconfig.entries[..] else {
        panic!("expected a source, got {:?}", kconfig.entries);
    };
    assert_eq!(symbols(&source.kconfigs[0]), ["KVM"]);
}

#[test]
fn test_vars_are_added_to_the_previous_ones() {
    let kconfig = parser()
        .var("A", "1")
        .var("B", "2")
        .vars([("B", "3"), ("C", "4")])
        .parse_str("config X_$(A)_$(B)_$(C)\n\tbool\n")
        .unwrap();
    assert_eq!(symbols(&kconfig), ["X_1_3_4"]);
}

#[test]
fn test_changing_a_clone_keeps_the_original() {
    let original = parser().var("A", "1");
    let _ = original.clone().var("A", "2");
    let kconfig = original.parse_str("config X_$(A)\n\tbool\n").unwrap();
    assert_eq!(symbols(&kconfig), ["X_1"]);
}

#[test]
#[cfg(feature = "external-functions")]
fn test_functions() {
    let kconfig = parser()
        .function("upper", |args| Ok(args[0].to_uppercase()))
        .function("lower", |args| Ok(args[0].to_lowercase()))
        .parse_str("config $(upper,a)_$(lower,B)\n\tbool\n")
        .unwrap();
    assert_eq!(symbols(&kconfig), ["A_b"]);
}

#[test]
#[cfg(feature = "external-functions")]
fn test_local_variables_are_not_kept_between_calls() {
    let parser = parser().function("id", |args| Ok(args[0].clone()));
    let kconfig = parser
        .parse_str("LOCAL := FOO\nconfig $(id,$(LOCAL))\n\tbool\n")
        .unwrap();
    assert_eq!(symbols(&kconfig), ["FOO"]);

    // Nothing defines LOCAL anymore: the macro is left as is, which is not a valid symbol.
    let second = parser.parse_str("config $(id,$(LOCAL))\n\tbool\n");
    assert!(!matches!(&second, Ok(kconfig) if symbols(kconfig) == ["FOO"]));
}
