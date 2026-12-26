use std::{
    error::Error,
    fs::{self, File},
    path::{Path, PathBuf},
    process::Command,
};

use clap::Parser;
use reqwest::blocking::Client;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const LATEST_VERSION_URL: &str = "https://www.kernel.org/finger_banner";
const LATEST_STABLE_PREFIX: &str = "The latest stable version of the Linux kernel is:";

#[derive(Parser)]
#[command(
    bin_name = "update_linux_bench",
    about = "Download the Linux kernel and keep only its Kconfig files and root Makefile in benches/linux"
)]
struct Cli {
    /// Linux version to download, 6.18.1 for example. Defaults to the latest stable version.
    version: Option<String>,
}

/// to use this example, run
/// ```shell
/// cargo run --example update_linux_bench
/// ```
fn main() -> Result<()> {
    // The default timeout is too short to download the kernel.
    let client = Client::builder().timeout(None).build()?;
    let version = match Cli::parse().version {
        Some(version) => version,
        None => latest_stable_version(&client)?,
    };
    // The version ends up in a path and in a URL.
    if !is_valid_version(&version) {
        return Err(format!("invalid Linux version: '{version}'").into());
    }

    let benches = Path::new(env!("CARGO_MANIFEST_DIR")).join("benches");
    let destination = benches.join("linux");
    let current_version = read_version(&destination);
    if current_version.as_ref() == Some(&version) {
        println!("{} is already at {version}", destination.display());
        return Ok(());
    }

    // The current directory is replaced only once the new one is complete.
    let staging = benches.join("linux.tmp");
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    let work_dir = std::env::temp_dir().join(format!("nom-kconfig-{}", std::process::id()));
    fs::create_dir_all(&work_dir)?;
    let result = download(&client, &version, &work_dir)
        .and_then(|tarball| extract_kconfig_files(&tarball, &work_dir, &staging));
    let _ = fs::remove_dir_all(&work_dir);

    if result.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    let count = result?;

    if destination.exists() {
        fs::remove_dir_all(&destination)?;
    }
    fs::rename(&staging, &destination)?;
    println!(
        "{}: {} -> {version}, {count} Kconfig files",
        destination.display(),
        current_version.as_deref().unwrap_or("none")
    );
    Ok(())
}

/// Reads the version from the root Makefile, formatted as on kernel.org: `7.4`, not `7.4.0`.
fn read_version(linux_dir: &Path) -> Option<String> {
    let makefile = fs::read_to_string(linux_dir.join("Makefile")).ok()?;
    let variable = |name: &str| {
        makefile.lines().find_map(|line| {
            let (key, value) = line.split_once('=')?;
            (key.trim() == name).then(|| value.trim())
        })
    };
    let (major, minor) = (variable("VERSION")?, variable("PATCHLEVEL")?);
    match variable("SUBLEVEL")? {
        "0" => Some(format!("{major}.{minor}")),
        patch => Some(format!("{major}.{minor}.{patch}")),
    }
}

fn latest_stable_version(client: &Client) -> Result<String> {
    let banner = client
        .get(LATEST_VERSION_URL)
        .send()?
        .error_for_status()?
        .text()?;
    banner
        .lines()
        .find_map(|line| line.strip_prefix(LATEST_STABLE_PREFIX))
        .map(|version| version.trim().to_string())
        .ok_or_else(|| format!("no stable version found in {LATEST_VERSION_URL}").into())
}

fn is_valid_version(version: &str) -> bool {
    version
        .split('.')
        .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
}

fn download(client: &Client, version: &str, work_dir: &Path) -> Result<PathBuf> {
    let major = version.split('.').next().unwrap_or_default();
    let url = format!("https://cdn.kernel.org/pub/linux/kernel/v{major}.x/linux-{version}.tar.xz");
    println!("Downloading {url}");

    let tarball = work_dir.join("linux.tar.xz");
    client
        .get(&url)
        .send()?
        .error_for_status()?
        .copy_to(&mut File::create(&tarball)?)?;
    Ok(tarball)
}

/// Extracts the Kconfig files and the root Makefile, which holds the version of the kernel.
/// Returns the number of Kconfig files.
fn extract_kconfig_files(tarball: &Path, work_dir: &Path, destination: &Path) -> Result<usize> {
    println!("Extracting the Kconfig files");
    let listing = run(Command::new("tar").arg("-tf").arg(tarball))?;
    let files: Vec<&str> = listing.lines().filter(|path| is_kconfig(path)).collect();
    if files.is_empty() {
        return Err("no Kconfig file in the tarball".into());
    }

    let makefile = listing
        .lines()
        .find(|path| is_root_makefile(path))
        .ok_or("no root Makefile in the tarball")?;

    let file_list = work_dir.join("files.txt");
    fs::write(&file_list, format!("{makefile}\n{}\n", files.join("\n")))?;

    fs::create_dir_all(destination)?;
    run(Command::new("tar")
        .arg("-xf")
        .arg(tarball)
        .arg("-C")
        .arg(destination)
        .args(["--strip-components", "1"])
        .arg("-T")
        .arg(&file_list))?;
    Ok(files.len())
}

/// Matches `Kconfig`, `Kconfig.debug`, `Kconfig-nommu`...
fn is_kconfig(path: &str) -> bool {
    // These ones are test fixtures and templates, some of them are invalid on purpose.
    if path.contains("/scripts/kconfig/tests/") || path.contains("/rvgen/templates/") {
        return false;
    }
    path.rsplit('/')
        .next()
        .is_some_and(|name| name.starts_with("Kconfig"))
}

/// Matches `linux-<version>/Makefile`, not the ones of the subdirectories.
fn is_root_makefile(path: &str) -> bool {
    path.split_once('/')
        .is_some_and(|(_, file)| file == "Makefile")
}

fn run(command: &mut Command) -> Result<String> {
    let output = command.output()?;
    if !output.status.success() {
        return Err(format!(
            "{command:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?)
}
