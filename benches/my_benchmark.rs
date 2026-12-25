use std::collections::HashMap;
use std::path::{Path, PathBuf};

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use nom_kconfig::{kconfig::parse_kconfig, KconfigFile, KconfigInput};
use walkdir::WalkDir;

/// Files benchmarked on their own, to help locate a regression.
const SINGLE_FILES: [&str; 4] = [
    "arch/arm/Kconfig.debug",
    "arch/x86/Kconfig.cpu",
    "lib/Kconfig.debug",
    "security/Kconfig.hardening",
];

fn kernel_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("benches")
        .join("linux-6.4.10")
}

/// Loads a file upfront, so that reading it is not part of the measurement.
fn load(kernel_directory: &Path, file: &Path) -> (KconfigFile, String) {
    // `lib/Kconfig.debug` sources `arch/$(SRCARCH)/Kconfig.debug`. A file that cannot be found is
    // silently parsed as an empty one.
    let variables = HashMap::from([("SRCARCH", "x86")]);
    let kconfig_file = KconfigFile::new_with_vars(
        kernel_directory.to_path_buf(),
        file.to_path_buf(),
        &variables,
        &HashMap::new(),
    );
    let content = kconfig_file
        .read_to_string()
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", file.display()));
    (kconfig_file, content)
}

/// Panics on error: a benchmark must never silently measure a failure.
fn parse(kconfig_file: &KconfigFile, content: &str) {
    let input = KconfigInput::new_extra(black_box(content), kconfig_file.clone());
    match parse_kconfig(input) {
        Ok(result) => {
            black_box(result);
        }
        Err(e) => panic!("cannot parse {}: {e}", kconfig_file.file.display()),
    }
}

/// Lists the Kconfig files in a stable order.
fn list_kconfig_files(kernel_directory: &Path) -> Vec<PathBuf> {
    WalkDir::new(kernel_directory)
        .sort_by_file_name()
        .into_iter()
        .map(|entry| entry.expect("cannot walk the kernel directory"))
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| {
            entry
                .path()
                .strip_prefix(kernel_directory)
                .unwrap()
                .to_path_buf()
        })
        .collect()
}

fn criterion_benchmark(c: &mut Criterion) {
    let kernel_directory = kernel_directory();

    let files: Vec<_> = list_kconfig_files(&kernel_directory)
        .iter()
        .map(|file| load(&kernel_directory, file))
        .collect();
    assert!(!files.is_empty(), "no Kconfig file to benchmark");

    let mut group = c.benchmark_group("linux-6.4.10");
    let total: usize = files.iter().map(|(_, content)| content.len()).sum();
    group.throughput(Throughput::Bytes(total as u64));
    group.bench_function("all_files", |b| {
        b.iter(|| {
            for (kconfig_file, content) in &files {
                parse(kconfig_file, content);
            }
        })
    });

    for file in SINGLE_FILES {
        let (kconfig_file, content) = load(&kernel_directory, Path::new(file));
        group.throughput(Throughput::Bytes(content.len() as u64));
        group.bench_function(BenchmarkId::new("file", file), |b| {
            b.iter(|| parse(&kconfig_file, &content))
        });
    }
    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
