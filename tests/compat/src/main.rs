//! Command line to investigate how the reference parsers behave.

mod debug;

use std::{error::Error, io::stderr};

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(about = "Investigate how the reference Kconfig parsers behave")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Show the output of a parser on a scenario. Missing arguments are asked interactively.
    Debug(debug::DebugArgs),
    /// Build the docker image of the parsers. Run by nextest before the tests.
    BuildImage,
}

fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_writer(stderr)
        .init();

    match Cli::parse().command {
        Commands::Debug(args) => debug::run(args),
        Commands::BuildImage => nom_kconfig_compat::build_image(false),
    }
}
