const LI_MATCH = "*://*.linkedin.com/*";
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
