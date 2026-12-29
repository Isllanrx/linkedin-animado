(() => {
  const pendingAcks = new Map();
  let windowStart = Date.now();
  let count = 0;

  const withinBudget = () => {
    const now = Date.now();
    if (now - windowStart > 1000) {
      windowStart = now;
      count = 0;
    }
    return ++count <= 60;
  };

  window.addEventListener("message", (e) => {
    if (e.source !== window || e.origin !== location.origin) return;
    const d = e.data;
    if (!d || typeof d !== "object") return;

    if (d.__laAck === true) {
      const armId = String(d.armId || "");
      const resolve = pendingAcks.get(armId);
      if (resolve) {
        pendingAcks.delete(armId);
        resolve({ ok: Boolean(d.ok), error: typeof d.error === "string" ? d.error : undefined });
      }
      return;
    }

    if (!withinBudget()) return;

    let payload = null;
    if (d.__laSwapped === true) {
      payload = { kind: "swapped", armId: d.armId, target: d.target, mode: d.mode };
    } else if (d.__laResult === true) {
      payload = { kind: "result", armId: d.armId, capKind: d.capKind, target: d.target, status: d.status };
    } else if (d.__laDiag === true) {
      payload = { kind: "diag", entry: d.entry };
    }
    if (!payload) return;

    try {
      chrome.runtime.sendMessage({ __la: true, ...payload }).catch(() => {});
    } catch {}
  });

  const armPage = (msg) =>
    new Promise((resolve) => {
      const armId = String(msg.armId || "");
      const timer = window.setTimeout(() => {
        pendingAcks.delete(armId);
        resolve({ ok: false, error: "Timeout de resposta do hook da pagina" });
      }, 1200);
      pendingAcks.set(armId, (res) => {
        window.clearTimeout(timer);
        resolve(res);
      });
      window.postMessage(
        {
          __laArm: true,
          armId,
          fileB64: msg.fileB64 || "",
          ct: msg.ct || "",
          mode: msg.mode || "avatar",
          expiresAt: msg.expiresAt || Date.now() + 900000,
        },
        location.origin,
      );
    });

  chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
    if (!msg || typeof msg !== "object") return false;
    if (msg.__laArm === true) {
      armPage(msg).then(sendResponse);
      return true;
    }
    if (msg.__laDisarm === true) {
      window.postMessage({ __laDisarm: true, armId: msg.armId || "" }, location.origin);
      sendResponse({ ok: true });
      return false;
    }
    return false;
  });

  try {
    chrome.runtime
      .sendMessage({ __laCmd: "hello" })
      .then((res) => {
        if (res && res.__laArm === true) return armPage(res);
        return undefined;
      })
      .catch(() => {});
  } catch {}
})();
