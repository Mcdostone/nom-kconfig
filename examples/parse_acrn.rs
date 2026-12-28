use nom_kconfig::Parser;
use tracing::info;

mod parsing;
mod utils;

fn main() -> std::io::Result<()> {
    utils::init_tracing();
    info!("Parsing ACRN Kconfig files...");

    let dir = std::env::temp_dir();
    let destination = dir.join("acrn");
    utils::clone_if_not_exists(
        "https://github.com/projectacrn/acrn-kernel.git",
        &destination,
    )?;

    parsing::parse_kconfig_file(&Parser::new(&destination), &destination, "Kconfig")?;

    Ok(())
}
