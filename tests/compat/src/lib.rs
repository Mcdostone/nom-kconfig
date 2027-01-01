//! Runs the reference Kconfig parsers on the scenarios, in docker.

use std::{
    error::Error,
    fmt, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use tracing::info;

mod tools;

pub use tools::{Tool, TOOLS};

const IMAGE: &str = "nom-kconfig-compat";
/// Exit code of `timeout` when the command is too slow.
const TIMEOUT_EXIT_CODE: i32 = 124;
/// Exit code of docker when the container did not start.
const DOCKER_EXIT_CODE: i32 = 125;
/// Printed by the C parsers each time a Kconfig is accepted.
const C_PARSER_FOOTER: &str = "#\n# configuration written to .config\n#";
/// Runs a parser in a workspace which only contains a copy of the scenario, because parsers write files
/// next to the Kconfig.
const RUN_SCRIPT: &str =
    r#"cp -r /scenario /tmp/scenario && cd /tmp/scenario && timeout 10 "$@" Kconfig 2>&1"#;
/// Separates the messages of the parser from the generated `.config`.
const CONFIG_HEADER: &str = "--- .config ---";
/// Added to the script to copy the workspace (the scenario and the generated files), even when the
/// scenario is rejected.
const EXPORT_SCRIPT: &str = "; cp -r . /output || exit 2";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The scenario is accepted, without any message.
    Ok,
    /// The scenario is accepted, with messages.
    Warn,
    /// The scenario is rejected.
    Reject,
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Ok => "OK",
            Self::Warn => "WARN",
            Self::Reject => "REJECT",
        })
    }
}

/// How a parser behaves on a scenario.
#[derive(Debug)]
pub struct Observation {
    pub verdict: Verdict,
    /// Messages of the parser.
    pub output: String,
    /// Content of the generated `.config`, if any.
    pub config: Option<String>,
}

fn scenarios_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("scenarios")
}

/// Names of the scenarios, sorted.
pub fn scenarios() -> Result<Vec<String>, Box<dyn Error>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(scenarios_dir())? {
        let scenario = entry?;
        if scenario.path().join("Kconfig").is_file() {
            names.push(scenario.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    Ok(names)
}

/// Builds the docker image of the parsers. The details of the build are hidden when `quiet` is set.
pub fn build_image(quiet: bool) -> Result<(), Box<dyn Error>> {
    info!("Building the docker image {IMAGE}, this can take a few minutes");
    let start = Instant::now();
    let mut docker = Command::new("docker");
    docker
        .args(["build", "--tag", IMAGE])
        .current_dir(env!("CARGO_MANIFEST_DIR"));
    if quiet {
        docker.arg("--quiet").stdout(Stdio::null());
    }
    let status = docker.arg(".").status()?;
    if !status.success() {
        return Err(format!("docker build failed: {status}").into());
    }
    info!("Docker image ready in {}s", start.elapsed().as_secs());
    Ok(())
}

pub fn image_exists() -> Result<bool, Box<dyn Error>> {
    let status = Command::new("docker")
        .args(["image", "inspect", IMAGE])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    Ok(status.success())
}

/// The docker command which runs a parser on a scenario, then prints the generated `.config`.
/// The scenario and the generated files are copied to `output`, the absolute path of an existing directory.
pub fn docker_command(scenario: &str, tool: Tool, output: Option<&Path>) -> Command {
    let mut docker = Command::new("docker");
    docker
        .args(["run", "--rm", "--network", "none", "--volume"])
        .arg(format!(
            "{}:/scenario:ro",
            scenarios_dir().join(scenario).display()
        ));
    let mut script = format!(
        "{RUN_SCRIPT}; code=$?; if [ -f .config ]; then echo \"{CONFIG_HEADER}\"; cat .config; fi"
    );
    if let Some(output) = output {
        docker
            .arg("--volume")
            .arg(format!("{}:/output", output.display()));
        script.push_str(EXPORT_SCRIPT);
    }
    script.push_str("; exit $code");
    docker
        .args([IMAGE, "sh", "-c", &script, "sh"])
        .args(tool.command);
    docker
}

/// Runs a parser on a scenario, see [docker_command].
pub fn observe(
    scenario: &str,
    tool: Tool,
    output: Option<&Path>,
) -> Result<Observation, Box<dyn Error>> {
    let mut docker = docker_command(scenario, tool, output);
    let mut result = docker.output()?;
    // Podman refuses some connections when many containers start at the same time.
    for _ in 0..3 {
        if result.status.code() != Some(DOCKER_EXIT_CODE) {
            break;
        }
        thread::sleep(Duration::from_millis(500));
        result = docker.output()?;
    }

    let stdout = String::from_utf8_lossy(&result.stdout);
    let (output, config) = match stdout.split_once(&format!("{CONFIG_HEADER}\n")) {
        Some((output, config)) => (output, Some(config.trim_end().to_string())),
        None => (stdout.as_ref(), None),
    };
    let output = output.trim();
    let output = output
        .strip_suffix(C_PARSER_FOOTER)
        .unwrap_or(output)
        .trim_end();
    let verdict = match result.status.code() {
        Some(0) if output.is_empty() => Verdict::Ok,
        Some(0) => Verdict::Warn,
        Some(1) if result.stderr.is_empty() => Verdict::Reject,
        Some(TIMEOUT_EXIT_CODE) => return Err("timeout".into()),
        // The parsers write to stdout only: this is an error of docker.
        code => {
            let error = String::from_utf8_lossy(&result.stderr);
            return Err(format!("unexpected exit code {code:?}: {}", error.trim()).into());
        }
    };
    Ok(Observation {
        verdict,
        output: output.to_string(),
        config,
    })
}
