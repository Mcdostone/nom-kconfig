//! Checks that the parser never crashes, whatever the content of the file.

#![no_main]

use libfuzzer_sys::{fuzz_target, Corpus};
use nom_kconfig::{parse_kconfig, KconfigInput};

fuzz_target!(|content: &str| -> Corpus {
    // `source` makes the parser read files from the disk.
    if content.contains("source") {
        return Corpus::Reject;
    }
    let _ = parse_kconfig(KconfigInput::new_extra(content, Default::default()));
    Corpus::Keep
});
