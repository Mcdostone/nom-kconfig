// Cargo features are chosen at compile time: the page needs one module per combination.
// Each feature enables the next one, so there are only four of them.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";

const crate = fileURLToPath(new URL("../../wasm", import.meta.url));
const output = fileURLToPath(new URL("../src/wasm", import.meta.url));
const target = "wasm32-unknown-unknown";

mkdirSync(output, { recursive: true });
for (const variant of ["standard", "named-choice", "glob-wildcard", "kconfiglib"]) {
  const features = variant === "standard" ? [] : ["--features", variant];
  execFileSync(
    "cargo",
    ["build", "--release", "--target", target, ...features],
    // The target directory of the user may be configured elsewhere.
    { cwd: crate, stdio: "inherit", env: { ...process.env, CARGO_TARGET_DIR: `${crate}/target` } },
  );
  copyFileSync(
    `${crate}/target/${target}/release/nom_kconfig_playground.wasm`,
    `${output}/${variant}.wasm`,
  );
}
