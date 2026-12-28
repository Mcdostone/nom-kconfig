import wasmUrl from "../../wasm/target/wasm32-unknown-unknown/release/nom_kconfig_playground.wasm?url";

export type ParsingError = {
  message: string;
  line: number;
  column: number | null;
  remaining: string;
};

export type Result =
  | { type: "ast"; json: string }
  | { type: "error"; error: ParsingError }
  | { type: "crash"; message: string };

type Exports = {
  memory: WebAssembly.Memory;
  allocate(length: number): number;
  parse(request: number, length: number): bigint;
};

let compiled: Promise<WebAssembly.Module> | undefined;

async function compile() {
  const response = await fetch(wasmUrl);
  if (!response.ok) {
    throw new Error(`the parser cannot be downloaded (HTTP ${response.status})`);
  }
  return WebAssembly.compile(await response.arrayBuffer());
}

export async function parse(source: string, variables: Record<string, string>): Promise<Result> {
  let panic: string | undefined;
  try {
    compiled ??= compile();
    const module = await compiled;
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
      ? { type: "ast", json: response.ast }
      : { type: "error", error: response.error };
  } catch (error) {
    return { type: "crash", message: panic ?? String(error) };
  }
}
