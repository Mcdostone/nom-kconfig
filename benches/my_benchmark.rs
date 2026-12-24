use std::collections::HashMap;
use std::hint::black_box;
use std::path::PathBuf;

use criterion::{criterion_group, criterion_main, Criterion};
use nom_kconfig::{kconfig::parse_kconfig, KconfigFile, KconfigInput};

/// A subset of the Linux 6.4.10 Kconfig files, committed in the repository.
const KERNEL_DIRECTORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/benches/linux-6.4.10");

/// Registers a benchmark that parses `file`, relative to [KERNEL_DIRECTORY].
/// The file is read once, outside of the measured loop.
/// Files included with `source` are still read and parsed on each iteration.
fn bench_parse_file(c: &mut Criterion, name: &str, file: &str) {
    let root_directory = PathBuf::from(KERNEL_DIRECTORY);
    let mut variables = HashMap::new();
    variables.insert("SRCARCH", "x86");
    let kconfig_file = KconfigFile::new_with_vars(
        root_directory.clone(),
        root_directory.join(file),
        &variables,
        &HashMap::default(),
    );
    let input = kconfig_file
        .read_to_string()
        .unwrap_or_else(|e| panic!("cannot read {file}: {e}"));

    // Fail early instead of benchmarking the error path.
    parse_kconfig(KconfigInput::new_extra(&input, kconfig_file.clone()))
        .unwrap_or_else(|e| panic!("cannot parse {file}: {e}"));

    c.bench_function(name, |b| {
        b.iter(|| {
            let result = parse_kconfig(KconfigInput::new_extra(
                black_box(&input),
                kconfig_file.clone(),
            ));
            black_box(result.is_ok())
        })
    });
}

fn criterion_benchmark(c: &mut Criterion) {
    // ~30 lines, a single choice entry.
    bench_parse_file(c, "parse_kconfig_small", "kernel/Kconfig.hz");
    // ~500 lines of config entries with dependencies and defaults.
    bench_parse_file(c, "parse_kconfig_x86_cpu", "arch/x86/Kconfig.cpu");
    // ~1850 lines with many `depends on` expressions and choices.
    bench_parse_file(c, "parse_kconfig_arm_debug", "arch/arm/Kconfig.debug");
    // ~2900 lines that `source` about a dozen other Kconfig files.
    bench_parse_file(
        c,
        "parse_kconfig_lib_debug_with_sources",
        "lib/Kconfig.debug",
    );
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
