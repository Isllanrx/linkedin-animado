const LI_MATCH = "*://*.linkedin.com/*";
const PANEL_PORT = "la-sidepanel";
const MAX_DIAG = 40;

let memoryPending = null;

chrome.sidePanel?.setPanelBehavior({ openPanelOnActionClick: true }).catch(() => {});

const session = chrome.storage.session;

const getPending = async () => {
  if (memoryPending && Date.now() <= memoryPending.expiresAt) return memoryPending;
  const stored = (await session.get("laPending")).laPending || null;
  if (stored && Date.now() <= stored.expiresAt) {
    memoryPending = stored;
    return stored;
  }
  memoryPending = null;
  return null;
};

const getSwap = async () => (await session.get("laSwap")).laSwap || null;
const setSwap = (laSwap) => session.set({ laSwap }).catch(() => {});

const appendDiag = async (entry) => {
  const prev = (await session.get("laDiag")).laDiag || [];
  const next = [...prev.slice(-(MAX_DIAG - 1)), entry];
  await session.set({ laDiag: next }).catch(() => {});
};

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

const sendToTab = async (tabId, payload) => {
  try {
    const res = await chrome.tabs.sendMessage(tabId, payload);
    if (!res || res.ok !== false) return true;
  } catch {}
  try {
    await chrome.scripting.executeScript({
      target: { tabId, allFrames: true },
      files: ["scripts/content.js"],
    });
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
    await session.set({ laPending: null }).catch(() => {});
    return;
  }
  try {
    await session.set({ laPending: p });
  } catch {
    await session.set({ laPending: { ...p, b64: "" } }).catch(() => {});
  }
};

const setPending = async (p) => {
  const prevId = memoryPending ? memoryPending.armId : "";
  await persistPending(p);
  if (p) await setSwap(null);
  return broadcast(p, prevId);
};

session.set({ laPending: null }).catch(() => {});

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
      if (msg.kind === "diag" && msg.entry) {
        await appendDiag(msg.entry);
        return { ok: true };
      }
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
    if (msg.__laCmd === "clearDiag") {
      await session.set({ laDiag: [] }).catch(() => {});
      return { ok: true };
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
