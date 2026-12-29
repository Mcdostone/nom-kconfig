import { defineConfig, presetIcons, presetWind4, transformerVariantGroup } from "unocss";

/** Missing from Phosphor: drawn on the same grid, with the same stroke. */
const half = `
  <path d="M48 40a32 32 0 1 0 32 32l-28-4Z"/>
  <path d="M52 103l22 26M66 168l-34 10M82 188l-22 26M108 109V84"/>`;
const crab = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">
  <g fill="none" stroke="currentColor" stroke-width="16" stroke-linecap="round" stroke-linejoin="round">
    <ellipse cx="128" cy="154" rx="64" ry="46"/>
    ${half}
    <g transform="matrix(-1 0 0 1 256 0)">${half}</g>
  </g>
</svg>`;

export default defineConfig({
  presets: [
    presetWind4({ preflights: { reset: true } }),
    presetIcons({
      collections: { custom: { crab } },
      extraProperties: { "flex-shrink": "0" },
    }),
  ],
  transformers: [transformerVariantGroup()],
  theme: {
    // The values are in src/style.css, they depend on the color scheme.
    colors: {
      canvas: "var(--canvas)",
      frame: "var(--frame)",
      sheet: "var(--sheet)",
      line: "var(--line)",
      ink: "var(--ink)",
      muted: "var(--muted)",
      keyword: "var(--keyword)",
      symbol: "var(--symbol)",
      type: "var(--type)",
      text: "var(--text)",
      number: "var(--number)",
      danger: "var(--danger)",
    },
    font: {
      sans: "'DM Sans Variable', system-ui, sans-serif",
      mono: "'DM Mono', ui-monospace, monospace",
      serif: "'Instrument Serif', Georgia, serif",
    },
  },
  shortcuts: {
    frame: "h-full min-w-0 flex flex-col b b-line rounded-xl bg-frame overflow-hidden",
    "frame-header": "h-10 shrink-0 flex items-center gap-2 px-3 text-muted",
    sheet: "flex-1 min-h-0 bg-sheet b-t b-line rounded-t-xl",
    focus: "outline-none focus-visible:(outline-solid outline-2 outline-symbol outline-offset-1)",
    "icon-button":
      "focus size-8 flex items-center justify-center rounded-lg text-muted text-base cursor-pointer transition-colors hover:(text-ink bg-ink/8)",
    chip: "inline-block px-1.5 b rounded-md",
    "chip-keyword": "chip text-keyword b-keyword/30 bg-keyword/10",
    "chip-symbol": "chip text-symbol b-symbol/30 bg-symbol/10",
    "chip-type": "chip text-type b-type/30 bg-type/10",
    "chip-text": "chip text-text b-text/30 bg-text/10",
    "chip-number": "chip text-number b-number/30 bg-number/10",
    notice: "flex items-start gap-2 px-3 py-2 text-number bg-number/10 break-anywhere",
  },
});
