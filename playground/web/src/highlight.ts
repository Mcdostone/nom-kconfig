import {
  createHighlighterCore,
  type LanguageRegistration,
  type ThemeRegistration,
} from "shiki/core";
import { createJavaScriptRegexEngine } from "shiki/engine/javascript";
import json from "shiki/langs/json.mjs";

/** Same colors as the tree and the graph, they follow the color scheme. */
const theme: ThemeRegistration = {
  name: "playground",
  colors: { "editor.foreground": "var(--ink)", "editor.background": "var(--sheet)" },
  settings: [
    { scope: "keyword", settings: { foreground: "var(--keyword)" } },
    { scope: ["storage.type"], settings: { foreground: "var(--type)" } },
    { scope: ["string"], settings: { foreground: "var(--text)" } },
    { scope: ["constant"], settings: { foreground: "var(--number)" } },
    { scope: ["comment", "keyword.operator"], settings: { foreground: "var(--muted)" } },
    {
      scope: ["entity.name.function", "variable.other", "support.type.property-name"],
      settings: { foreground: "var(--symbol)" },
    },
  ],
};

const kconfig: LanguageRegistration = {
  name: "kconfig",
  scopeName: "source.kconfig",
  patterns: [
    { include: "#help" },
    { include: "#comment" },
    {
      match: "^\\s*(config|menuconfig|configdefault)\\s+([\\w$(){}-]+)",
      captures: { 1: { name: "keyword.control" }, 2: { name: "entity.name.function" } },
    },
    {
      match:
        "^\\s*(mainmenu|menu|endmenu|choice|endchoice|comment|if|endif|[or]source|orsource|source)\\b",
      captures: { 1: { name: "keyword.control" } },
    },
    {
      match: "^\\s*(bool|boolean|tristate|string|hex|int|def_(?:bool|tristate|string|hex|int))\\b",
      captures: { 1: { name: "storage.type" } },
    },
    {
      match:
        "^\\s*(prompt|default|depends\\s+on|select|imply|enable|requires|range|visible|option|optional|modules|transitional)\\b",
      captures: { 1: { name: "keyword.other" } },
    },
    { match: "\\bif\\b", name: "keyword.control" },
    { include: "#string" },
    { include: "#macro" },
    { match: "\\b(0[xX][0-9a-fA-F]+|\\d+|[ynm])\\b", name: "constant.numeric" },
    { match: "\\b[A-Z0-9_]*[A-Z][A-Z0-9_]*\\b", name: "variable.other" },
    { match: "&&|\\|\\||!=|<=|>=|:=|\\+=|[=<>!]", name: "keyword.operator" },
  ],
  repository: {
    // The text goes on as long as the lines are more indented than the keyword.
    help: {
      begin: "^(\\s*)(-*\\s*help\\s*-*)\\s*$",
      beginCaptures: { 2: { name: "keyword.other" } },
      while: "^(?:\\1\\s+\\S|\\s*$)",
      contentName: "string.unquoted",
    },
    comment: { match: "#.*$", name: "comment.line" },
    macro: { begin: "\\$\\(", end: "\\)|$", name: "variable.other", patterns: [{ include: "#macro" }] },
    string: {
      patterns: [
        {
          begin: '"',
          end: '"|$',
          name: "string.quoted",
          patterns: [{ match: "\\\\." }, { include: "#macro" }],
        },
        {
          begin: "'",
          end: "'|$",
          name: "string.quoted",
          patterns: [{ match: "\\\\." }, { include: "#macro" }],
        },
      ],
    },
  },
};

const highlighter = await createHighlighterCore({
  langs: [kconfig, json],
  themes: [theme],
  engine: createJavaScriptRegexEngine(),
});

/** Coloring would freeze the page above this size. */
const MAX_LENGTH = 200_000;

/** The code is escaped by shiki. */
export function highlight(code: string, lang: "kconfig" | "json"): string {
  return highlighter.codeToHtml(code, {
    lang: code.length > MAX_LENGTH ? "text" : lang,
    theme: "playground",
  });
}
