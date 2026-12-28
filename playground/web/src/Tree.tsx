export type Json = null | boolean | number | bigint | string | Json[] | { [key: string]: Json };

/** Numbers above 2^53 are kept as they are, in browsers giving access to the source text. */
export function parseAst(json: string): Json {
  const reviver = (_key: string, value: unknown, context?: { source?: string }) =>
    typeof value === "number" && !Number.isSafeInteger(value) && context?.source
      ? BigInt(context.source)
      : value;
  return JSON.parse(json, reviver);
}

const SOURCES = ["Source", "OSource", "RSource", "OrSource"];

/** Files included by the snippet: none of them can be read from the browser. */
export function sourcedFiles(node: Json): string[] {
  if (Array.isArray(node)) {
    return node.flatMap(sourcedFiles);
  }
  if (node === null || typeof node !== "object") {
    return [];
  }
  return Object.entries(node).flatMap(([key, value]) =>
    SOURCES.includes(key)
      ? (value as { kconfigs: { file: string }[] }).kconfigs.map(({ file }) => file)
      : sourcedFiles(value),
  );
}

type Props = { name?: string; value: Json; depth?: number; openDepth: number };

export function Tree({ name, value, depth = 0, openDepth }: Props) {
  const { variant, content } = unwrap(value);
  const label = (
    <>
      {name !== undefined && <span className="key">{name}</span>}
      {variant && <span className="variant">{variant}</span>}
    </>
  );

  if (content === null || typeof content !== "object") {
    return (
      <div className="leaf">
        {label}
        {!(variant && content === null) && <Scalar value={content} />}
      </div>
    );
  }

  const children = Object.entries(content);
  if (children.length === 0) {
    return (
      <div className="leaf">
        {label}
        <span className="hint">{Array.isArray(content) ? "[]" : "{}"}</span>
      </div>
    );
  }

  return (
    <details open={depth < openDepth}>
      <summary>
        {label}
        <span className="hint">{hint(content)}</span>
      </summary>
      {children.map(([key, child]) => (
        <Tree key={key} name={key} value={child} depth={depth + 1} openDepth={openDepth} />
      ))}
    </details>
  );
}

function Scalar({ value }: { value: Exclude<Json, object> | null }) {
  const type = value === null ? "null" : typeof value;
  return (
    <span className={`scalar ${type}`}>
      {typeof value === "string" ? JSON.stringify(value) : String(value)}
    </span>
  );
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

function hint(content: Json[] | { [key: string]: Json }): string {
  if (Array.isArray(content)) {
    return `[${content.length}]`;
  }
  const title = content.symbol ?? content.prompt ?? content.name ?? content.file;
  return typeof title === "string" ? title : "";
}
