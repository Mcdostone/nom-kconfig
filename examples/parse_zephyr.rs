use std::fs;

use nom_kconfig::Parser;

mod parsing;
mod utils;

fn main() -> std::io::Result<()> {
    if cfg!(not(feature = "kconfiglib")) {
        eprintln!("This example requires the 'kconfiglib' feature to be enabled.");
        eprintln!(
            "Please run the following command:\n cargo run --features kconfiglib --example parse_zephyr {}",
            std::env::args().skip(1).collect::<Vec<_>>().join(" ")
        );
        std::process::exit(1);
    }

    println!("Parsing Zephyr Kconfig files...");

    utils::init_tracing();
    let dir = std::env::temp_dir();
    let destination = dir.join("zephyr");
    utils::clone_if_not_exists(
        "https://github.com/zephyrproject-rtos/zephyr.git",
        &destination,
    )?;

    let binary_dir = destination.join("build").join("zephyr");
    let _ = fs::create_dir_all(&binary_dir);

    let parser = Parser::new(&destination)
        .var("ZEPHYR_BASE", destination.display().to_string())
        .var("KCONFIG_BINARY_DIR", binary_dir.display().to_string());

    #[cfg(feature = "external-functions")]
    let parser = parser
        .var("BOARD", "qemu_x86")
        .var("BOARD_QUALIFIERS", "atom")
        .function("normalize_upper", normalize_upper);

    parsing::parse_kconfig_file(&parser, &destination, "Kconfig")?;

    Ok(())
}

/// Translation of <https://github.com/zephyrproject-rtos/zephyr/blob/main/scripts/kconfig/kconfigfunctions.py>
#[cfg(feature = "external-functions")]
fn normalize_upper(args: &[String]) -> Result<String, String> {
    let [value] = args else {
        return Err(format!("expected 1 argument, got {}", args.len()));
    };
    Ok(value
        .replace(|c: char| !c.is_ascii_alphanumeric(), "_")
        .to_uppercase())
}
