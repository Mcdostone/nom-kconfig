import type { Variant } from "./features";

const urls = import.meta.glob<string>("./wasm/*.wasm", {
  query: "?url",
  import: "default",
  eager: true,
});

export type ParsingError = {
  message: string;
  line: number;
  remaining: string;
};

export type Result =
  | { type: "ast"; json: string; debug: string }
  | { type: "error"; error: ParsingError }
  | { type: "crash"; message: string };

type Exports = {
  memory: WebAssembly.Memory;
  allocate(length: number): number;
  parse(request: number, length: number): bigint;
};

const compiled = new Map<Variant, Promise<WebAssembly.Module>>();

async function download(variant: Variant) {
  const response = await fetch(urls[`./wasm/${variant}.wasm`]);
  if (!response.ok) {
    throw new Error(`the parser cannot be downloaded (HTTP ${response.status})`);
  }
  return WebAssembly.compile(await response.arrayBuffer());
}

function compile(variant: Variant) {
  let module = compiled.get(variant);
  if (!module) {
    module = download(variant);
    compiled.set(variant, module);
    // Try again next time.
    module.catch(() => compiled.delete(variant));
  }
  return module;
}

export async function parse(
  source: string,
  variables: Record<string, string>,
  variant: Variant,
): Promise<Result> {
  let panic: string | undefined;
  try {
    const module = await compile(variant);
    // A new instance each time: a crashed one cannot be used again.
    const instance = await WebAssembly.instantiate(module, {
      playground: {
        report_panic(address: number, length: number) {
          panic = read(address, length);
        },
      },
    });
    const { memory, allocate, parse } = instance.exports as unknown as Exports;
    function read(address: number, length: number) {
      return new TextDecoder().decode(new Uint8Array(memory.buffer, address, length));
    }

    const request = new TextEncoder().encode(JSON.stringify({ source, variables }));
    const address = allocate(request.length);
    new Uint8Array(memory.buffer, address, request.length).set(request);
    const packed = BigInt.asUintN(64, parse(address, request.length));
    const response = JSON.parse(read(Number(packed >> 32n), Number(packed & 0xffffffffn)));

    return "ast" in response
      ? { type: "ast", ...response.ast }
      : { type: "error", error: response.error };
  } catch (error) {
    return { type: "crash", message: panic ?? String(error) };
  }
}
