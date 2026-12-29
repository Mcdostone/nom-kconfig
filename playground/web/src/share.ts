import { LEGACY_VARIANT, type Variant, isVariant } from "./features";
import { DEFAULT_VIEW, type View, isView } from "./views";

export type Variable = { name: string; value: string };
export type Snippet = {
  source: string;
  variables: Variable[];
  variant: Variant;
  view: View;
  version: string;
};

const PREFIX = "#input=";

async function pipe(bytes: Uint8Array<ArrayBuffer>, stream: CompressionStream | DecompressionStream) {
  const result = new Response(new Blob([bytes]).stream().pipeThrough(stream));
  return new Uint8Array(await result.arrayBuffer());
}

export async function encode(snippet: Snippet): Promise<string> {
  const json = new TextEncoder().encode(JSON.stringify(snippet));
  const compressed = await pipe(json, new CompressionStream("deflate-raw"));
  const binary = Array.from(compressed, (byte) => String.fromCodePoint(byte)).join("");
  return PREFIX + btoa(binary).replaceAll("+", "-").replaceAll("/", "_").replaceAll("=", "");
}

/** Returns null when there is nothing to decode, throws when the link is broken. */
export async function decode(hash: string): Promise<Snippet | null> {
  if (hash === "" || hash === "#") {
    return null;
  }
  if (!hash.startsWith(PREFIX)) {
    throw new Error("unknown link format");
  }
  const binary = atob(hash.slice(PREFIX.length).replaceAll("-", "+").replaceAll("_", "/"));
  const compressed = Uint8Array.from(binary, (char) => char.codePointAt(0)!);
  const json = await pipe(compressed, new DecompressionStream("deflate-raw"));
  const { source, variables, variant, view, version } = JSON.parse(new TextDecoder().decode(json));
  if (typeof source !== "string" || !Array.isArray(variables)) {
    throw new TypeError("unexpected content");
  }
  return {
    source,
    variables: variables.map((v) => ({ name: String(v?.name ?? ""), value: String(v?.value ?? "") })),
    variant: isVariant(variant) ? variant : LEGACY_VARIANT,
    view: isView(view) ? view : DEFAULT_VIEW,
    version: String(version),
  };
}
