use std::{env, path::PathBuf};

use clap::Parser;
use tracing::{error, Level};

#[derive(Parser)]
#[command(author,
    bin_name = "parse_file",
    long_about = Some("Parse a Kconfig file and print the resulting AST to stdout."),
    version
)]
struct Cli {
    #[clap(long)]
    /// Root directory to resolve Kconfig file paths from. If not provided, the current working directory will be used.
    root_dir: Option<PathBuf>,
    /// Kconfig file to parse
    file: PathBuf,
    remaining_args: Vec<PathBuf>,
    /// A comma-separated list of variables: var_a=hello
    #[clap(long = "variables", use_value_delimiter = true, value_delimiter = ',')]
    pub variables: Vec<String>,
}

/// to use this example, run
/// ```shell
/// cargo run --all-features --example parse_file --  --root-dir [root_dir] <kconfig_file>
/// ```
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_max_level(Level::TRACE)
        .init();

    let cli = Cli::parse();
    let root_dir = cli.root_dir.unwrap_or_else(|| env::current_dir().unwrap());

    if !cli.remaining_args.is_empty() {
        error!("Please use '--root-dir' to specify the root directory of your Kconfig project");
        return Err(format!("Please run the command:  cargo run --all-features --example parse_file -- --root-dir '{}' '{}'", cli.remaining_args[0].display(), cli.file.display()).into());
    }

    let root_dir = root_dir.canonicalize()?;

    let variables = cli
        .variables
        .into_iter()
        .filter_map(|var| {
            let mut parts = var.splitn(2, '=');
            match (parts.next(), parts.next()) {
                (Some(name), Some(value)) => Some((name.to_string(), value.to_string())),
                _ => {
                    error!(
                        "Invalid variable format: '{}'. Expected format is 'name=value'",
                        var
                    );
                    None
                }
            }
        })
        .collect::<Vec<_>>();

    let parser = nom_kconfig::Parser::new(root_dir).vars(variables);
    match parser.parse_file(&cli.file) {
        Ok(kconfig) => println!("Parsed: {:#?}", kconfig),
        Err(e) => panic!("{}", e),
    }

    Ok(())
}
