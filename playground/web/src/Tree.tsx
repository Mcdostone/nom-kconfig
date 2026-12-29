export type Json = null | boolean | number | bigint | string | Json[] | { [key: string]: Json };

/** Numbers above 2^53 are kept as they are, in browsers giving access to the source text. */
export function parseAst(json: string): Json {
  const reviver = (_key: string, value: unknown, context?: { source?: string }) =>
    typeof value === "number" && !Number.isSafeInteger(value) && context?.source
      ? BigInt(context.source)
      : value;
  return JSON.parse(json, reviver);
}

const SOURCES = new Set(["Source", "OSource", "RSource", "OrSource"]);

/** Files included by the snippet: none of them can be read from the browser. */
export function sourcedFiles(node: Json): string[] {
  if (Array.isArray(node)) {
    return node.flatMap(sourcedFiles);
  }
  if (node === null || typeof node !== "object") {
    return [];
  }
  return Object.entries(node).flatMap(([key, value]) =>
    SOURCES.has(key)
      ? (value as { kconfigs: { file: string }[] }).kconfigs.map(({ file }) => file)
      : sourcedFiles(value),
  );
}

type Props = { name?: string; value: Json; depth?: number; openDepth: number };

export function Tree({ name, value, depth = 0, openDepth }: Readonly<Props>) {
  const { variant, content } = unwrap(value);
  const label = (
    <>
      {name !== undefined && <span className="text-muted mr-2">{name}</span>}
      {variant && <Variant path={variant} />}
    </>
  );
  const row = `${depth > 0 ? "ml-1.75 pl-4 b-l b-dashed b-line" : ""} py-0.5`;

  if (content === null || typeof content !== "object") {
    return (
      <div className={`${row} whitespace-pre-wrap break-anywhere`}>
        {label}
        {!(variant && content === null) && <Scalar name={name} variant={variant} value={content} />}
      </div>
    );
  }

  const children = Object.entries(content);
  if (children.length === 0) {
    return (
      <div className={row}>
        {label}
        <span className="text-muted">{Array.isArray(content) ? "[]" : "{}"}</span>
      </div>
    );
  }

  return (
    <details className={row} open={depth < openDepth}>
      <summary className="focus flex items-center rounded-md cursor-pointer list-none [&::-webkit-details-marker]:hidden hover:bg-ink/5">
        <span className="i-ph-caret-right mr-1.5 text-xs text-muted transition-transform [[open]>summary>&]:rotate-90" />
        {label}
        <Hint content={content} />
      </summary>
      {children.map(([key, child]) => (
        <Tree key={key} name={key} value={child} depth={depth + 1} openDepth={openDepth} />
      ))}
    </details>
  );
}

/** Only the innermost variant stands out, the others are there to be exact. */
function Variant({ path }: Readonly<{ path: string }>) {
  const names = path.split(" › ");
  const last = names.pop();
  return (
    <>
      {names.length > 0 && <span className="text-muted text-xs mr-1.5">{names.join(" › ")} ›</span>}
      <span className={`${chip(path)} mr-2`}>{last}</span>
    </>
  );
}

/** Same colors as in the editor. */
function chip(variant: string): string {
  if (variant === "Type") {
    return "chip-type";
  }
  if (/(^|› )(Constant|Number)\b/.test(variant)) {
    return "chip-number";
  }
  return /NonConstant|Symbol|Atom|Term/.test(variant) ? "chip-symbol" : "chip-keyword";
}

function Scalar({
  name,
  variant,
  value,
}: Readonly<{
  name?: string;
  variant?: string;
  value: Exclude<Json, object> | null;
}>) {
  if (value === null) {
    return <span className="text-muted">null</span>;
  }
  if (typeof value !== "string") {
    return <span className="text-number">{String(value)}</span>;
  }
  const isSymbol = name === "symbol" || variant?.endsWith("NonConstant");
  return <span className={isSymbol ? "text-symbol" : "text-text"}>{JSON.stringify(value)}</span>;
}

function Hint({ content }: Readonly<{ content: Json[] | { [key: string]: Json } }>) {
  if (Array.isArray(content)) {
    return <span className="text-muted text-xs">{content.length}</span>;
  }
  if (typeof content.symbol === "string") {
    return <span className="text-symbol truncate">{content.symbol}</span>;
  }
  const title = content.prompt ?? content.name ?? content.file;
  return typeof title === "string" && <span className="text-text truncate">{title}</span>;
}

/** Rust enums are serialized as `{ "Variant": content }`. */
function unwrap(value: Json): { variant?: string; content: Json } {
  if (value !== null && typeof value === "object" && !Array.isArray(value)) {
    const keys = Object.keys(value);
    if (keys.length === 1 && /^[A-Z]/.test(keys[0])) {
      const inner = unwrap(value[keys[0]]);
      const variant = inner.variant ? `${keys[0]} › ${inner.variant}` : keys[0];
      return { variant, content: inner.content };
    }
  }
  return { content: value };
}
