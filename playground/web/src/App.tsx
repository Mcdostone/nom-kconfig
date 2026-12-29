import { useEffect, useState, useSyncExternalStore } from "react";
import { Group, Panel, Separator, useDefaultLayout } from "react-resizable-panels";
import { Configuration, type Row, toRow } from "./Configuration";
import { Editor } from "./Editor";
import { DEFAULT_VARIANT, type Variant } from "./features";
import { Output } from "./Output";
import { type Result, parse } from "./parser";
import { type Snippet, type Variable, decode, encode } from "./share";
import { DEFAULT_VIEW, type View } from "./views";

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
	depends on MMU

config NR_CPUS
	int "Maximum number of CPUs"
	range 2 512
	default 64
	imply NUMA

endmenu
`,
  variables: [{ name: "SRCARCH", value: "riscv" }],
  variant: DEFAULT_VARIANT,
  view: DEFAULT_VIEW,
};

export function App() {
  const [source, setSource] = useState("");
  const [variables, setVariables] = useState<Row[]>([]);
  const [variant, setVariant] = useState<Variant>(DEFAULT_VARIANT);
  const [view, setView] = useState<View>(DEFAULT_VIEW);
  const [loaded, setLoaded] = useState(false);
  const [notice, setNotice] = useState<string>();
  const [result, setResult] = useState<Result>();
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    async function load() {
      let snippet: Omit<Snippet, "version"> & { version?: string } = EXAMPLE;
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
      setVariables(snippet.variables.map(toRow));
      setVariant(snippet.variant);
      setView(snippet.view);
      setNotice(notice);
      setLoaded(true);
    }
    // Broken links are handled by the function itself.
    void load();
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
      const result = await parse(
        source,
        Object.fromEntries(defined(variables).map(({ name, value }) => [name, value])),
        variant,
      );
      if (!outdated) {
        setResult(result);
      }
    }, 150);
    return () => {
      outdated = true;
      clearTimeout(timer);
    };
  }, [source, variables, variant, loaded]);

  // Apart from the parsing, so that changing the view does not parse again.
  useEffect(() => {
    if (!loaded) {
      return;
    }
    let outdated = false;
    const timer = setTimeout(async () => {
      const hash = await encode({
        source,
        variables: defined(variables),
        variant,
        view,
        version: __PARSER_VERSION__,
      });
      if (!outdated) {
        history.replaceState(null, "", hash);
      }
    }, 150);
    return () => {
      outdated = true;
      clearTimeout(timer);
    };
  }, [source, variables, variant, view, loaded]);

  async function copyLink() {
    try {
      await navigator.clipboard.writeText(location.href);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      setNotice("The link cannot be copied, use the one in the address bar.");
    }
  }

  const narrow = useNarrow();
  const columns = useDefaultLayout({ id: narrow ? "stacked" : "columns" });
  const rows = useDefaultLayout({ id: "rows" });

  return (
    <div className="min-h-dvh md:h-dvh flex flex-col gap-3 p-3 sm:p-4 font-sans text-sm text-ink">
      <header className="flex items-center gap-2 px-1">
        <h1 className="whitespace-nowrap flex items-baseline gap-2.5">
          <span className="font-serif text-3xl leading-none">nom-kconfig</span>
          <span className="lt-sm:hidden text-muted">playground</span>
          <span className="lt-sm:hidden font-mono text-xs text-muted">v{__PARSER_VERSION__}</span>
        </h1>
        <span className="flex-1" />
        <button
          type="button"
          className="icon-button"
          aria-label="Switch between light and dark"
          onClick={toggleTheme}
        >
          <span className="i-ph-moon" />
        </button>
        <a
          className="icon-button"
          href="https://github.com/Mcdostone/nom-kconfig"
          aria-label="GitHub"
        >
          <span className="i-ph-github-logo" />
        </a>
        <button
          type="button"
          className="focus h-8 px-3.5 whitespace-nowrap flex items-center gap-1.5 rounded-full bg-ink text-sheet font-500 cursor-pointer transition hover:opacity-85 active:scale-97"
          onClick={copyLink}
        >
          <span className={copied ? "i-ph-check" : "i-ph-link"} />
          <span aria-live="polite">{copied ? "Copied" : "Copy link"}</span>
        </button>
      </header>
      {notice && (
        <output className="notice b b-number/30 rounded-xl items-center">
          <span className="flex-1">{notice}</span>
          <button
            type="button"
            className="icon-button size-6"
            aria-label="Dismiss"
            onClick={() => setNotice(undefined)}
          >
            <span className="i-ph-x" />
          </button>
        </output>
      )}
      <main className="h-[170dvh] md:(h-auto flex-1 min-h-0)">
        <Group
          key={narrow ? "stacked" : "columns"}
          orientation={narrow ? "vertical" : "horizontal"}
          defaultLayout={columns.defaultLayout}
          onLayoutChanged={columns.onLayoutChanged}
        >
          <Panel id="left" defaultSize="50" minSize="20">
            <Group
              orientation="vertical"
              defaultLayout={rows.defaultLayout}
              onLayoutChanged={rows.onLayoutChanged}
            >
              <Panel id="input" defaultSize="68" minSize="20">
                <section className="frame" aria-label="Input">
                  <h2 className="frame-header">
                    <span className="i-ph-file-code" />
                    <span>Input</span>
                  </h2>
                  <div className="sheet overflow-hidden">
                    <Editor
                      value={source}
                      errorLine={result?.type === "error" ? result.error.line : undefined}
                      onChange={setSource}
                    />
                  </div>
                </section>
              </Panel>
              <Handle vertical />
              <Panel id="configuration" defaultSize="32" minSize="40px">
                <Configuration
                  variables={variables}
                  variant={variant}
                  onVariables={setVariables}
                  onVariant={setVariant}
                />
              </Panel>
            </Group>
          </Panel>
          <Handle vertical={narrow} />
          <Panel id="output" defaultSize="50" minSize="20">
            <Output result={result} view={view} onView={setView} />
          </Panel>
        </Group>
      </main>
    </div>
  );
}

/** The rows without a name are being written, they are left out. */
function defined(variables: Row[]): Variable[] {
  return variables.filter(({ name }) => name !== "").map(({ name, value }) => ({ name, value }));
}

/** Between two panels. Resizes them with the pointer or the arrow keys. */
function Handle({ vertical = false }: Readonly<{ vertical?: boolean }>) {
  return (
    <Separator
      aria-label="Resize the panels"
      className={`group flex items-center justify-center outline-none ${vertical ? "h-3" : "w-3"}`}
    >
      <span
        className={`rounded-full bg-line transition-colors group-hover:bg-symbol group-focus-visible:bg-symbol group-data-[separator=active]:bg-symbol ${
          vertical ? "h-1 w-10" : "w-1 h-10"
        }`}
      />
    </Separator>
  );
}

/** The breakpoint is the one of the `md:` classes. */
const wide = window.matchMedia("(min-width: 48rem)");

function useNarrow(): boolean {
  return !useSyncExternalStore(
    (listener) => {
      wide.addEventListener("change", listener);
      return () => wide.removeEventListener("change", listener);
    },
    () => wide.matches,
  );
}

function toggleTheme() {
  const { style } = document.documentElement;
  const systemTheme = window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  const theme = (style.colorScheme || systemTheme) === "dark" ? "light" : "dark";
  style.colorScheme = theme;
  try {
    localStorage.setItem("theme", theme);
  } catch {
    // Not remembered when the storage is disabled.
  }
}
