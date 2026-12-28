import { readFileSync } from "node:fs";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

const manifest = readFileSync(new URL("../../Cargo.toml", import.meta.url), "utf8");
const version = manifest.match(/^version = "(.+)"$/m)[1];

export default defineConfig({
  // GitHub Pages serves the site from a subdirectory.
  base: "./",
  plugins: [react()],
  define: { __PARSER_VERSION__: JSON.stringify(version) },
  // The WebAssembly module is built in the sibling crate.
  server: { fs: { allow: [".."] } },
});
