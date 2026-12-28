import { useEffect, useMemo, useState } from "react";
import { Editor } from "./Editor";
import { highlight } from "./highlight";
import { type ParsingError, type Result, parse } from "./parser";
import { type Variable, decode, encode } from "./share";
import { Tree, parseAst, sourcedFiles } from "./Tree";

const EXAMPLE = {
  source: `mainmenu "Example for $(SRCARCH)"

config EFI
	bool "UEFI runtime support"
	depends on MMU && !XIP_KERNEL
	default y
	select EFI_STUB if 64BIT
	help
	  This option provides support for runtime services provided
	  by UEFI firmware.

menu "Memory"

config NR_CPUS
	int "Maximum number of CPUs"
	range 2 512
	default 64

endmenu
`,
  variables: [{ name: "SRCARCH", value: "riscv" }],
};

export function App() {
  const [source, setSource] = useState("");
  const [variables, setVariables] = useState<Variable[]>([]);
  const [loaded, setLoaded] = useState(false);
  const [notice, setNotice] = useState<string>();
  const [result, setResult] = useState<Result>();
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    async function load() {
      let snippet: { source: string; variables: Variable[]; version?: string } = EXAMPLE;
      let notice: string | undefined;
      try {
        snippet = (await decode(location.hash)) ?? EXAMPLE;
        if (snippet.version && snippet.version !== __PARSER_VERSION__) {
          notice = `This link was created with nom-kconfig ${snippet.version}, the result may differ with ${__PARSER_VERSION__}.`;
        }
      } catch {
        notice = "This link is broken or incomplete, here is an example instead.";
      }
      setSource(snippet.source);
      setVariables(snippet.variables);
      setNotice(notice);
      setLoaded(true);
    }
    load();
    // Not triggered by history.replaceState, only when another link is opened.
    window.addEventListener("hashchange", load);
    return () => window.removeEventListener("hashchange", load);
  }, []);

  useEffect(() => {
    if (!loaded) {
      return;
    }
    let outdated = false;
    const timer = setTimeout(async () => {
      const defined = variables.filter(({ name }) => name !== "");
      const [hash, result] = await Promise.all([
        encode({ source, variables: defined, version: __PARSER_VERSION__ }),
        parse(source, Object.fromEntries(defined.map(({ name, value }) => [name, value]))),
      ]);
      if (!outdated) {
        history.replaceState(null, "", hash);
        setResult(result);
      }
    }, 150);
    return () => {
      outdated = true;
      clearTimeout(timer);
    };
  }, [source, variables, loaded]);

  async function copyLink() {
    try {
      await navigator.clipboard.writeText(location.href);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      setNotice("The link cannot be copied, use the one in the address bar.");
    }
  }

  return (
    <>
      <header>
        <h1>nom-kconfig playground</h1>
        <span className="version">{__PARSER_VERSION__}</span>
        <a href="https://github.com/Mcdostone/nom-kconfig">GitHub</a>
        <button type="button" className="primary" onClick={copyLink}>
          {copied ? "Link copied" : "Copy link"}
        </button>
      </header>
      {notice && (
        <p className="notice" role="status">
          {notice}
          <button type="button" onClick={() => setNotice(undefined)}>
            Dismiss
          </button>
        </p>
      )}
      <main>
        <section aria-label="Kconfig">
          <Variables variables={variables} onChange={setVariables} />
          <Editor
            value={source}
            errorLine={result?.type === "error" ? result.error.line : undefined}
            onChange={setSource}
          />
        </section>
        <section aria-label="Result">
          {result?.type === "ast" && <Ast json={result.json} />}
          {result?.type === "error" && <ErrorReport error={result.error} />}
          {result?.type === "crash" && (
            <div className="report" role="alert">
              <h2>The parser crashed</h2>
              <pre>{result.message}</pre>
            </div>
          )}
        </section>
      </main>
    </>
  );
}

function Variables({
  variables,
  onChange,
}: {
  variables: Variable[];
  onChange(variables: Variable[]): void;
}) {
  function update(index: number, change: Partial<Variable>) {
    onChange(variables.map((v, i) => (i === index ? { ...v, ...change } : v)));
  }

  return (
    <div className="toolbar">
      <span>Variables</span>
      {variables.map(({ name, value }, index) => (
        <span key={index} className="variable">
          <input
            aria-label="Variable name"
            placeholder="NAME"
            value={name}
            onChange={(event) => update(index, { name: event.target.value })}
          />
          =
          <input
            aria-label={`Value of ${name || "the variable"}`}
            placeholder="value"
            value={value}
            onChange={(event) => update(index, { value: event.target.value })}
          />
          <button
            type="button"
            aria-label={`Remove ${name || "the variable"}`}
            onClick={() => onChange(variables.filter((_, i) => i !== index))}
          >
            ×
          </button>
        </span>
      ))}
      <button type="button" onClick={() => onChange([...variables, { name: "", value: "" }])}>
        Add
      </button>
    </div>
  );
}

function Ast({ json }: { json: string }) {
  const [view, setView] = useState<"tree" | "json">("tree");
  // The key resets what was opened or closed by hand.
  const [tree, setTree] = useState({ key: 0, openDepth: 5 });
  const ast = useMemo(() => parseAst(json), [json]);
  const files = useMemo(() => sourcedFiles(ast), [ast]);
  const html = useMemo(() => (view === "json" ? highlight(json, "json") : ""), [view, json]);

  return (
    <>
      <div className="toolbar">
        <button type="button" aria-pressed={view === "tree"} onClick={() => setView("tree")}>
          Tree
        </button>
        <button type="button" aria-pressed={view === "json"} onClick={() => setView("json")}>
          JSON
        </button>
        {view === "tree" && (
          <span className="actions">
            <button
              type="button"
              onClick={() => setTree({ key: tree.key + 1, openDepth: Number.POSITIVE_INFINITY })}
            >
              Expand all
            </button>
            <button type="button" onClick={() => setTree({ key: tree.key + 1, openDepth: 2 })}>
              Collapse
            </button>
          </span>
        )}
      </div>
      {files.length > 0 && (
        <p className="notice">
          Sourced files cannot be read here, they are shown as empty: {files.join(", ")}
        </p>
      )}
      {view === "tree" ? (
        <div className="tree">
          <Tree key={tree.key} value={ast} openDepth={tree.openDepth} />
        </div>
      ) : (
        <div className="json" dangerouslySetInnerHTML={{ __html: html }} />
      )}
    </>
  );
}

function ErrorReport({ error }: { error: ParsingError }) {
  const position = `line ${error.line}${error.column === null ? "" : `, column ${error.column}`}`;
  return (
    <div className="report" role="alert">
      <h2>Parsing failed at {position}</h2>
      <p>
        Error reported by the parser: <code>{error.message}</code>
      </p>
      <p>It stopped here:</p>
      <pre>{error.remaining.split("\n").slice(0, 10).join("\n")}</pre>
    </div>
  );
}
