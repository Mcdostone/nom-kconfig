// Cargo features are chosen at compile time: the page needs one module per combination.
// `kconfiglib` includes the two others, so there are only five of them.
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const crate = fileURLToPath(new URL("../../wasm", import.meta.url));
const output = fileURLToPath(new URL("../src/wasm", import.meta.url));
const target = "wasm32-unknown-unknown";

const variants = [
  "standard",
  "named-choice",
  "glob-wildcard",
  "glob-wildcard_named-choice",
  "kconfiglib",
];
for (const variant of variants) {
  const features = variant === "standard" ? [] : ["--features", variant.replace("_", ",")];
  execFileSync(
    "cargo",
    ["build", "--release", "--target", target, ...features],
    // The target directory of the user may be configured elsewhere.
    { cwd: crate, stdio: "inherit", env: { ...process.env, CARGO_TARGET_DIR: `${crate}/target` } },
  );
  execFileSync(
    "wasm-bindgen",
    [
      "--target",
      "web",
      // The page needs a new instance after a crash.
      "--experimental-reset-state-function",
      "--remove-name-section",
      "--remove-producers-section",
      "--out-name",
      variant,
      "--out-dir",
      output,
      `${crate}/target/${target}/release/nom_kconfig_playground.wasm`,
    ],
    { stdio: "inherit" },
  );
}
