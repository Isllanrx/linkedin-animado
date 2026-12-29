let wasmExports = null;

async function loadWasm() {
  if (wasmExports) return wasmExports;
  const url = chrome.runtime.getURL("wasm/linkedin_animado_wasm.wasm");
  const resp = await fetch(url);
  let instance;
  if (WebAssembly.instantiateStreaming) {
    try {
      const result = await WebAssembly.instantiateStreaming(resp.clone(), {});
      instance = result.instance;
    } catch {
      const bytes = await resp.arrayBuffer();
      const result = await WebAssembly.instantiate(bytes, {});
      instance = result.instance;
    }
  } else {
    const bytes = await resp.arrayBuffer();
    const result = await WebAssembly.instantiate(bytes, {});
    instance = result.instance;
  }
  wasmExports = instance.exports;
  return wasmExports;
}

export async function inspectImageWasm(bytes, mode) {
  const exports = await loadWasm();
  const inLen = bytes.length;
  const inPtr = exports.wasm_alloc(inLen);
  if (!inPtr) throw new Error("Falha ao alocar memoria WASM");
  try {
    const mem = new Uint8Array(exports.memory.buffer, inPtr, inLen);
    mem.set(bytes);
    const modeCode = mode === "banner" ? 1 : 0;
    const outPtr = exports.wasm_inspect_image(inPtr, inLen, modeCode);
    const outLen = exports.wasm_last_len();
    if (!outPtr || !outLen) throw new Error("Falha ao inspecionar arquivo no modulo WASM");
    try {
      const jsonBytes = new Uint8Array(exports.memory.buffer, outPtr, outLen);
      const text = new TextDecoder("utf-8").decode(jsonBytes);
      return JSON.parse(text);
    } finally {
      exports.wasm_dealloc(outPtr, outLen);
    }
  } finally {
    exports.wasm_dealloc(inPtr, inLen);
  }
}
