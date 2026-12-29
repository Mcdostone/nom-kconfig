use nom_kconfig::Parser;
use tracing::info;

mod parsing;
mod utils;

fn main() -> std::io::Result<()> {
    if cfg!(not(feature = "kconfiglib")) {
        eprintln!("This example requires the 'kconfiglib' feature to be enabled.");
        eprintln!(
            "Please run the following command:\n cargo run --features kconfiglib --example parse_px4"
        );
        std::process::exit(1);
    }

    utils::init_tracing();
    info!("Parsing PX4 Kconfig files...");

    let dir = std::env::temp_dir();
    let destination = dir.join("px4");
    utils::clone_if_not_exists("https://github.com/PX4/PX4-Autopilot.git", &destination)?;

    let parser = Parser::new(&destination)
        .var("VENDOR", "px4")
        .var("MODEL", "fmu-v6x")
        .var("LABEL", "default");

    parsing::parse_kconfig_file(&parser, &destination, "Kconfig")?;

    Ok(())
}
