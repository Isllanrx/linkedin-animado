pub const BACKGROUND_JS: &str = r#"const LI_MATCH = "*://*.linkedin.com/*";
const PANEL_PORT = "la-sidepanel";

let memoryPending = null;

chrome.sidePanel?.setPanelBehavior({ openPanelOnActionClick: true }).catch(() => undefined);

const session = chrome.storage.session;

const getPending = async () => {
  if (memoryPending && memoryPending.b64 && Date.now() <= memoryPending.expiresAt) return memoryPending;
  const stored = (await session.get("laPending")).laPending || null;
  if (stored && stored.b64 && Date.now() <= stored.expiresAt) {
    memoryPending = stored;
    return stored;
  }
  if (stored) await session.set({ laPending: null }).catch(() => undefined);
  memoryPending = null;
  return null;
};

const getSwap = async () => (await session.get("laSwap")).laSwap || null;
const setSwap = (laSwap) => session.set({ laSwap });

const linkedinTabIds = async () =>
  (await chrome.tabs.query({ url: LI_MATCH })).map((t) => t.id).filter((id) => id != null);

const armPayload = (p, disarmArmId = "") =>
  p
    ? {
        __laArm: true,
        armId: p.armId,
        fileB64: p.b64,
        ct: p.ct,
        mode: p.mode,
        expiresAt: p.expiresAt,
      }
    : { __laDisarm: true, armId: disarmArmId };

const injectHooks = async (tabId) => {
  await chrome.scripting.executeScript({
    target: { tabId, allFrames: true },
    world: "MAIN",
    files: ["scripts/injected.js"],
  });
  await chrome.scripting.executeScript({
    target: { tabId, allFrames: true },
    world: "ISOLATED",
    files: ["scripts/content.js"],
  });
};

const sendToTab = async (tabId, payload) => {
  try {
    const res = await chrome.tabs.sendMessage(tabId, payload);
    if (!res || res.ok !== false) return true;
  } catch {}
  try {
    await injectHooks(tabId);
    const retry = await chrome.tabs.sendMessage(tabId, payload);
    return !retry || retry.ok !== false;
  } catch {
    return false;
  }
};

const broadcast = async (p, disarmArmId = "") => {
  const ids = await linkedinTabIds();
  if (!ids.length) return { ok: true, delivered: 0, total: 0 };
  const payload = armPayload(p, disarmArmId);
  const results = await Promise.all(ids.map((id) => sendToTab(id, payload)));
  const delivered = results.filter(Boolean).length;
  return { ok: delivered > 0 || !p, delivered, total: ids.length };
};

const persistPending = async (p) => {
  memoryPending = p;
  if (!p) {
    await session.set({ laPending: null });
    return;
  }
  try {
    await session.set({ laPending: p });
  } catch {
    await session.set({ laPending: { ...p, b64: "" } });
  }
};

const setPending = async (p) => {
  const prevId = memoryPending ? memoryPending.armId : "";
  await persistPending(p);
  if (p) await setSwap(null);
  return broadcast(p, prevId);
};

session.set({ laPending: null }).catch(() => undefined);

chrome.tabs.onUpdated.addListener(async (tabId, info, tab) => {
  if (info.status !== "complete" || !tab.url || !tab.url.includes("linkedin.com")) return;
  const p = await getPending();
  if (p) await sendToTab(tabId, armPayload(p));
});

chrome.runtime.onConnect.addListener((port) => {
  if (port.name !== PANEL_PORT) return;
  port.onDisconnect.addListener(async () => {
    if (await getPending()) await setPending(null);
  });
});

chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  if (!msg || typeof msg !== "object") return false;

  const handle = async () => {
    if (msg.__la === true) {
      if (msg.kind === "swapped") {
        const armId = String(msg.armId || "");
        const current = await getPending();
        if (current && current.armId === armId) {
          await persistPending(null);
          await broadcast(null, armId);
        }
        await setSwap({ armId, at: Date.now(), mode: msg.mode || "avatar", target: msg.target || "unknown" });
        return { ok: true };
      }
      if (msg.kind === "result") {
        const swap = await getSwap();
        if (!swap) return { ok: true };
        const status = Number(msg.status);
        const target = msg.target || swap.target;
        if (msg.capKind === "put") {
          await setSwap({ ...swap, target, putStatus: status });
        } else if (msg.capKind === "save" && swap.putStatus != null) {
          await setSwap({ ...swap, target, saveStatus: status });
        }
        return { ok: true };
      }
      return { ok: true };
    }

    if (msg.__laCmd === "hello") {
      const p = await getPending();
      return p ? armPayload(p) : null;
    }
    if (msg.__laCmd === "setPending") {
      return setPending(msg.pending || null);
    }
    return undefined;
  };

  handle()
    .then((res) => {
      if (res !== undefined) sendResponse(res);
    })
    .catch((err) => {
      sendResponse({ ok: false, error: err instanceof Error ? err.message : String(err) });
    });
  return true;
});
"#;

pub const WASM_BRIDGE_JS: &str = r#"let wasmExports = null;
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
"#;
