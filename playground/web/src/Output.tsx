import { Suspense, lazy, useMemo, useState } from "react";
import { highlight } from "./highlight";
import type { ParsingError, Result } from "./parser";
import { type Json, Tree, parseAst, sourcedFiles } from "./Tree";

// React Flow is only downloaded when the graph is opened.
const Graph = lazy(() => import("./Graph"));

const VIEWS = [
  { id: "tree", label: "Tree", icon: "i-ph-tree-view" },
  { id: "graph", label: "Graph", icon: "i-ph-graph" },
  { id: "json", label: "JSON", icon: "i-ph-brackets-curly" },
] as const;

type View = (typeof VIEWS)[number]["id"];

export function Output({ result }: Readonly<{ result?: Result }>) {
  const [view, setView] = useState<View>("tree");
  // The key resets what was opened or closed by hand.
  const [tree, setTree] = useState({ key: 0, openDepth: 5 });
  const json = result?.type === "ast" ? result.json : undefined;
  const ast = useMemo(() => (json === undefined ? undefined : parseAst(json)), [json]);
  const files = useMemo(() => (ast === undefined ? [] : sourcedFiles(ast)), [ast]);

  return (
    <section className="frame" aria-label="Output">
      <div className="frame-header">
        <div role="radiogroup" aria-label="View" className="flex gap-0.5">
          {VIEWS.map(({ id, label, icon }) => (
            <label
              key={id}
              className="relative h-7 px-3 flex items-center gap-1.5 b b-transparent rounded-full cursor-pointer transition-colors hover:text-ink has-[:checked]:(bg-sheet b-line text-ink) has-[:focus-visible]:(outline-solid outline-2 outline-symbol)"
            >
              <input
                type="radio"
                name="view"
                className="sr-only"
                checked={view === id}
                onChange={() => setView(id)}
              />
              <span className={icon} />
              {label}
            </label>
          ))}
        </div>
        <span className="flex-1" />
        {view === "tree" && ast !== undefined && (
          <>
            <button
              type="button"
              className="icon-button"
              aria-label="Expand all"
              title="Expand all"
              onClick={() => setTree({ key: tree.key + 1, openDepth: Number.POSITIVE_INFINITY })}
            >
              <span className="i-ph-arrows-out-line-vertical" />
            </button>
            <button
              type="button"
              className="icon-button"
              aria-label="Collapse"
              title="Collapse"
              onClick={() => setTree({ key: tree.key + 1, openDepth: 2 })}
            >
              <span className="i-ph-arrows-in-line-vertical" />
            </button>
          </>
        )}
      </div>
      <div className="sheet flex flex-col overflow-hidden">
        {files.length > 0 && (
          <p className="notice">
            <span className="i-ph-warning mt-0.5" />
            <span>
              Sourced files cannot be read here, they are shown as empty: {files.join(", ")}
            </span>
          </p>
        )}
        <div className="flex-1 min-h-0 overflow-auto">
          {ast !== undefined && json !== undefined && view === "tree" && (
            <div className="p-4 font-mono text-[13px]">
              <Tree key={tree.key} value={ast} openDepth={tree.openDepth} />
            </div>
          )}
          {ast !== undefined && view === "graph" && (
            <Suspense fallback={<p className="p-6 text-center text-muted">Loading the graph…</p>}>
              <Graph ast={ast} />
            </Suspense>
          )}
          {json !== undefined && view === "json" && <JsonView json={json} />}
          {result?.type === "error" && <ErrorReport error={result.error} />}
          {result?.type === "crash" && (
            <Report title="The parser crashed">
              <Excerpt>{result.message}</Excerpt>
            </Report>
          )}
        </div>
      </div>
      <Status result={result} ast={ast} />
    </section>
  );
}

function JsonView({ json }: Readonly<{ json: string }>) {
  const html = useMemo(() => highlight(json, "json"), [json]);
  return <div className="code p-4 w-max" dangerouslySetInnerHTML={{ __html: html }} />;
}

function Status({ result, ast }: Readonly<{ result?: Result; ast?: Json }>) {
  const entries = (ast as { entries: Json[] } | undefined)?.entries.length;
  return (
    <div className="h-8 shrink-0 flex items-center gap-4 px-4 b-t b-line bg-frame font-mono text-xs text-muted">
      <output>
        {result?.type === "ast" && (
          <span className="flex items-center gap-1.5 text-text">
            <span className="i-ph-check" />
            <span>Parsed</span>
          </span>
        )}
        {(result?.type === "error" || result?.type === "crash") && (
          <span className="flex items-center gap-1.5 text-danger">
            <span className="i-ph-warning-circle" />
            <span>Failed</span>
          </span>
        )}
      </output>
      {entries !== undefined && (
        <span>
          {entries} {entries === 1 ? "entry" : "entries"}
        </span>
      )}
    </div>
  );
}

function ErrorReport({ error }: Readonly<{ error: ParsingError }>) {
  return (
    <Report title={`Parsing failed at line ${error.line}`}>
      <p>
        Error reported by the parser: <code className="font-mono text-[13px]">{error.message}</code>
      </p>
      <p>It stopped here:</p>
      <Excerpt>{error.remaining.split("\n").slice(0, 10).join("\n")}</Excerpt>
    </Report>
  );
}

function Report({ title, children }: Readonly<{ title: string; children: React.ReactNode }>) {
  return (
    <div className="p-5 flex flex-col gap-3" role="alert">
      <h2 className="font-serif text-2xl leading-tight text-danger">{title}</h2>
      {children}
    </div>
  );
}

function Excerpt({ children }: Readonly<{ children: string }>) {
  return (
    <pre className="p-3 b b-danger/30 rounded-lg bg-danger/8 font-mono text-[13px] whitespace-pre-wrap break-anywhere">
      {children}
    </pre>
  );
}
