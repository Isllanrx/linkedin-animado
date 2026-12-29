let wasmExports = null;
let wasmFailed = false;

async function loadWasm() {
  if (wasmExports) return wasmExports;
  const url = chrome.runtime.getURL("wasm/linkedin_animado_wasm.wasm");
  const resp = await fetch(url);
  if (!resp.ok) throw new Error(`HTTP ${resp.status} ao carregar modulo WASM`);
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

function fallbackInspect(bytes, mode) {
  const isGif = bytes.length >= 6 && bytes[0] === 0x47 && bytes[1] === 0x49 && bytes[2] === 0x46 && bytes[3] === 0x38;
  const isPng = bytes.length >= 8 && bytes[0] === 0x89 && bytes[1] === 0x50 && bytes[2] === 0x4e && bytes[3] === 0x47;
  const isJpg = bytes.length >= 3 && bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff;
  const format = isGif ? "gif" : isPng ? "png" : isJpg ? "jpeg" : "unknown";
  const mime = isGif ? "image/gif" : isPng ? "image/png" : isJpg ? "image/jpeg" : "application/octet-stream";
  const label = isGif ? "GIF" : isPng ? "PNG" : isJpg ? "JPEG" : "Formato desconhecido";
  const checks = [];
  let blocked = false;
  if (isGif) {
    checks.push(
      mode === "avatar"
        ? { tone: "ok", text: "GIF pronto para envio no avatar." }
        : { tone: "warn", text: "Na capa, o LinkedIn converte GIF em JPEG estático." },
    );
  } else if (isPng) {
    checks.push({ tone: "ok", text: "PNG pronto para envio." });
  } else if (isJpg) {
    checks.push({ tone: "warn", text: "JPEG estático não precisa de substituição." });
  } else {
    blocked = true;
    checks.push({ tone: "bad", text: "Formato não suportado. Use GIF ou PNG." });
  }
  if (bytes.length > 10 * 1024 * 1024) {
    blocked = true;
    checks.push({ tone: "bad", text: "Arquivo excede 10 MB." });
  }
  return { format, label, mime, width: 0, height: 0, frames: 1, animated: isGif, hdr: false, loopsForever: true, bytes: bytes.length, mode, blocked, checks, engine: "fallback" };
}

export async function inspectImageWasm(bytes, mode) {
  if (wasmFailed) return fallbackInspect(bytes, mode);
  try {
    const exports = await loadWasm();
    const inLen = bytes.length;
    const inPtr = exports.wasm_alloc(inLen);
    if (!inPtr) throw new Error("Falha ao alocar memoria WASM");
    try {
      new Uint8Array(exports.memory.buffer, inPtr, inLen).set(bytes);
      const outPtr = exports.wasm_inspect_image(inPtr, inLen, mode === "banner" ? 1 : 0);
      const outLen = exports.wasm_last_len();
      if (!outPtr || !outLen) throw new Error("Saida vazia do modulo WASM");
      try {
        const jsonBytes = new Uint8Array(exports.memory.buffer, outPtr, outLen);
        const parsed = JSON.parse(new TextDecoder("utf-8").decode(jsonBytes));
        return { ...parsed, engine: "wasm" };
      } finally {
        exports.wasm_dealloc(outPtr, outLen);
      }
    } finally {
      exports.wasm_dealloc(inPtr, inLen);
    }
  } catch {
    wasmFailed = true;
    return fallbackInspect(bytes, mode);
  }
}
