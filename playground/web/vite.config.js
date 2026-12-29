import { readFileSync } from "node:fs";
import react from "@vitejs/plugin-react";
import UnoCSS from "unocss/vite";
import { defineConfig } from "vite";

const manifest = readFileSync(new URL("../../Cargo.toml", import.meta.url), "utf8");
const version = manifest.match(/^version = "(.+)"$/m)[1];

export default defineConfig({
  // GitHub Pages serves the site from a subdirectory.
  base: "./",
  plugins: [UnoCSS(), react()],
  // Older targets replace light-dark(), which ignores the theme chosen on the page.
  build: { cssTarget: ["chrome123", "firefox120", "safari17.5"] },
  define: { __PARSER_VERSION__: JSON.stringify(version) },
});
