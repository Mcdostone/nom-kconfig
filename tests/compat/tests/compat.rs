//! Observes how the reference Kconfig parsers behave on the scenarios.
//!
//! A parser should accept a scenario without any message, unless they are listed in [EXPECTED_FAILURES].
//! The first line of the output of a test is:
//! - `OK`: the scenario is accepted, without any message
//! - `WARN`: the scenario is accepted, with messages
//! - `REJECT`: the scenario is rejected
//!
//! Run these commands in this crate, docker is required:
//! ```shell
//! cargo nextest run            # every scenario
//! cargo nextest run choice     # the scenarios whose name contains "choice"
//! cargo nextest run ::linux    # a single parser
//! cargo nextest run --success-output final    # also show the output of the expected failures
//! cargo run -- debug <scenario> <parser>      # the output of a parser on a scenario
//! ```

use std::{env, error::Error};

use nom_kconfig_compat::{observe, scenarios, Verdict, TOOLS};

const ALL: &[&str] = &["linux", "uboot", "coreboot", "zephyr"];
/// Scenarios which are not accepted silently (`WARN` or `REJECT`), and the parsers concerned.
#[rustfmt::skip]
const EXPECTED_FAILURES: &[(&str, &[&str])] = &[
    ("error-conflicting-types", ALL),
    ("error-default-out-of-range", &["zephyr"]),
    ("error-invalid-default", ALL),
    ("error-mismatched-end", ALL),
    ("error-missing-source", &["linux", "uboot", "zephyr"]),
    ("error-missing-type", ALL),
    ("error-recursive-dependency", ALL),
    ("error-recursive-source", ALL),
    ("error-reversed-range", &["zephyr"]),
    ("error-unclosed-menu", ALL),
    ("error-unclosed-string", ALL),
    ("error-unknown-attribute", ALL),
    ("error-unmet-dependency", ALL),
    ("error-unsupported-character", ALL),
    ("ext-choice-named", &["linux"]),
    ("ext-choice-optional", &["linux"]),
    ("ext-conditional-depends", &["uboot", "coreboot"]),
    ("ext-configdefault", &["linux", "uboot", "coreboot"]),
    ("ext-dashed-help", &["linux", "coreboot"]),
    ("ext-def-int-hex-string", &["uboot", "coreboot"]),
    ("ext-modules", &["uboot", "zephyr"]),
    ("ext-option-env", ALL),
    ("ext-option-modules", &["linux", "coreboot"]),
    ("ext-prompt-unquoted", &["linux", "coreboot", "zephyr"]),
    ("ext-source-glob", &["linux", "uboot"]),
    ("ext-source-glob-no-match", &["linux", "uboot", "zephyr"]),
    ("ext-source-in-choice", &["linux"]),
    ("ext-source-optional", &["linux", "uboot", "coreboot"]),
    ("ext-source-relative", &["linux", "uboot", "coreboot"]),
    ("ext-transitional", &["uboot", "coreboot", "zephyr"]),
    ("macro-environment-bare", &["linux", "uboot"]),
    ("macro-error-function", ALL),
    ("macro-keyword", ALL),
    ("macro-python-function", ALL),
    ("macro-statement", ALL),
    ("macro-undefined", ALL),
    ("macro-undefined-value", ALL),
    ("macro-unquoted-prompt", &["linux", "coreboot", "zephyr"]),
    ("macro-user-function", ALL),
    ("macro-variables", ALL),
];

/// Implements what nextest expects from a test binary, to print nothing but the output of the parsers:
/// <https://nexte.st/docs/design/custom-test-harnesses/>
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.iter().any(|arg| arg == "--list") {
        // No test is ignored.
        if args.iter().any(|arg| arg == "--ignored") {
            return Ok(());
        }
        return list();
    }
    if !args.iter().any(|arg| arg == "--exact") {
        return Err("use `cargo nextest run` to run these tests".into());
    }
    let (scenario, tool) = args
        .iter()
        .find_map(|arg| arg.split_once("::"))
        .ok_or("expected a test name: <scenario>::<parser>")?;
    let tool = TOOLS
        .into_iter()
        .find(|candidate| candidate.name == tool)
        .ok_or("unknown parser")?;

    let observation = observe(scenario, tool, None)?;
    println!("{}\n{}", observation.verdict, observation.output);
    let failed = observation.verdict != Verdict::Ok;
    let expected_to_fail = EXPECTED_FAILURES
        .iter()
        .any(|(name, tools)| *name == scenario && tools.contains(&tool.name));
    match (failed, expected_to_fail) {
        (true, false) => Err("unexpected failure".into()),
        (false, true) => Err("expected a failure, remove it from EXPECTED_FAILURES".into()),
        _ => Ok(()),
    }
}

fn list() -> Result<(), Box<dyn Error>> {
    let scenarios = scenarios()?;
    for (name, _) in EXPECTED_FAILURES {
        if !scenarios.iter().any(|scenario| scenario == name) {
            return Err(format!("unknown scenario in EXPECTED_FAILURES: {name}").into());
        }
    }
    for scenario in scenarios {
        for tool in TOOLS {
            println!("{scenario}::{}: test", tool.name);
        }
    }
    Ok(())
}
