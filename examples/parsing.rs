use std::{
    fs,
    path::{self, Path, PathBuf},
};

use nom_kconfig::{Entry, Kconfig, Parser};
use tracing::error;

#[allow(dead_code)]
pub fn parse_kconfig_file(parser: &Parser, root_dir: &Path, file: &str) -> std::io::Result<()> {
    let kconfig = match parser.parse_file(file) {
        Ok(kconfig) => kconfig,
        Err(e) => {
            error!("{}", e);
            error!(
                "Please run the following command to debug:\n cargo run --all-features --example parse_file -- --root-dir '{}' '{}'",
                root_dir.display(), e.resolved_path.display()
            );

            panic!("");
        }
    };

    println!(
        "{} have been parsed successfully.",
        number_of_parsed_file(&kconfig)
    );
    Ok(())
}

#[allow(dead_code)]
pub fn number_of_parsed_file(kconfig: &Kconfig) -> usize {
    let mut count = 1;
    for entry in &kconfig.entries {
        if let Entry::Source(source) = entry {
            for source_kconfig in &source.kconfigs {
                count += number_of_parsed_file(source_kconfig);
            }
        }
    }
    count
}

#[allow(dead_code)]
pub fn parse_all_kconfig_files(root_dir: &PathBuf) -> std::io::Result<()> {
    let linux_source = fs::canonicalize(root_dir)?;
    #[allow(clippy::incompatible_msrv)]
    let linux_source = path::absolute(linux_source)?;
    let parser = Parser::new(&linux_source);
    for entry in walkdir::WalkDir::new(&linux_source)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();
        #[allow(clippy::incompatible_msrv)]
        let path = path::absolute(path)?;

        if path.starts_with(linux_source.join("scripts"))
            || path.starts_with(
                linux_source
                    .join("tools")
                    .join("verification")
                    .join("rvgen")
                    .join("rvgen")
                    .join("templates"),
            )
        {
            continue;
        }

        if path
            .file_name()
            .and_then(|s| s.to_str())
            .map(|ext| ext.eq("Kconfig"))
            .unwrap_or(false)
        {
            let path_no_root = path.strip_prefix(&linux_source).unwrap();

            match parser.parse_file(path_no_root) {
                Ok(kconfig) => println!("Parsed: {:#?}", kconfig),
                Err(e) => panic!("{}", e),
            }
        }
    }

    Ok(())
}

#[allow(dead_code)]
fn main() {}
