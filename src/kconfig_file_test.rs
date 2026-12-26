use std::{collections::HashMap, path::PathBuf};

use crate::KconfigFile;

fn file_with_vars(global_vars: &[(&str, &str)], local_vars: &[(&str, &str)]) -> KconfigFile {
    KconfigFile::new_with_vars(
        PathBuf::from("/linux"),
        PathBuf::from("Kconfig"),
        &global_vars.iter().copied().collect(),
        &local_vars.iter().copied().collect(),
    )
}

#[test]
fn test_preprocess_content_replaces_variables() {
    let file = file_with_vars(&[("SRCARCH", "x86")], &[("BOARD", "qemu")]);
    assert_eq!(
        file.preprocess_content("arch/$(SRCARCH)/${BOARD}/$(UNKNOWN)".to_string()),
        "arch/x86/qemu/$(UNKNOWN)"
    );
}

#[test]
fn test_preprocess_content_without_variables() {
    let file = file_with_vars(&[], &[]);
    assert_eq!(
        file.preprocess_content("arch/$(SRCARCH)".to_string()),
        "arch/$(SRCARCH)"
    );
}

#[test]
fn test_local_variables_override_global_ones() {
    let file = file_with_vars(&[("ARCH", "x86")], &[("ARCH", "arm")]);
    assert_eq!(file.vars()["ARCH"], "arm");
    assert_eq!(file.global_vars()["ARCH"], "x86");
}

#[test]
fn test_set_global_vars_replaces_the_previous_ones() {
    let mut file = file_with_vars(&[("ARCH", "x86")], &[]);
    file.set_global_vars(&[("BOARD", "qemu")]);
    assert_eq!(
        file.global_vars(),
        &HashMap::from([("BOARD".to_string(), "qemu".to_string())])
    );
}

#[test]
#[cfg(feature = "external-functions")]
fn test_with_external_functions() {
    use crate::external_functions::ExternalFunctions;

    let functions = ExternalFunctions::new().with("normalize_upper", |_| Ok("QEMU".to_string()));
    let file = file_with_vars(&[], &[]).with_external_functions(functions.clone());
    assert_eq!(file.external_functions, functions);
}
