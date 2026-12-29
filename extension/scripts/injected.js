(() => {
  if (window.__laMainHooked) return;
  window.__laMainHooked = true;

  const MIME_RE = /^[a-z0-9!#$&^_.+-]+\/[a-z0-9!#$&^_.+-]+$/i;

  const pathnameOf = (raw) => {
    try {
      return new URL(raw, location.href).pathname.toLowerCase();
    } catch {
      return String(raw).split("?")[0].toLowerCase();
    }
  };

  const sanitizeMime = (raw) => {
    const cleaned = String(raw || "").trim().toLowerCase().split(";")[0].trim();
    return MIME_RE.test(cleaned) ? cleaned : "application/octet-stream";
  };

  const b64ToBuf = (b64) => {
    const bin = atob(b64);
    const out = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
    return out.buffer;
  };

  const post = (msg) => {
    window.postMessage(msg, location.origin);
  };

  const classify = (rawUrl, rawMethod, body) => {
    const method = String(rawMethod || "GET").toUpperCase();
    const full = String(rawUrl || "").toLowerCase();
    const path = pathnameOf(rawUrl);
    const bodyHint =
      method === "POST" && typeof body === "string" && (path.includes("rsc-action") || path.includes("graphql"))
        ? body.slice(0, 512).toLowerCase()
        : "";
    if (full.includes("saveprofilepicture") || bodyHint.includes("saveprofilepicture")) {
      return { kind: "save", target: "avatar" };
    }
    if (full.includes("saveprofilebackgroundimage") || bodyHint.includes("saveprofilebackgroundimage")) {
      return { kind: "save", target: "banner" };
    }
    if (method === "PUT" && path.includes("/profile-uploadedimage/")) return { kind: "put", target: "avatar" };
    if (method === "PUT" && path.includes("/profile-uploadedbackgroundimage/")) {
      return { kind: "put", target: "banner" };
    }
    return null;
  };

  const arm = {
    armed: false,
    armId: "",
    buf: null,
    ct: "application/octet-stream",
    mode: "avatar",
    expiresAt: 0,
  };
  let activeArmId = "";

  window.addEventListener("message", (e) => {
    if (e.source !== window || e.origin !== location.origin) return;
    const d = e.data;
    if (!d || typeof d !== "object") return;
    if (d.__laArm === true) {
      const armId = String(d.armId || "");
      let buf = null;
      if (typeof d.fileB64 === "string" && d.fileB64.length > 0) {
        try {
          buf = b64ToBuf(d.fileB64);
        } catch {
          post({ __laAck: true, armId, ok: false, error: "Payload base64 invalido" });
          return;
        }
      }
      arm.armId = armId;
      arm.buf = buf;
      arm.ct = sanitizeMime(d.ct);
      arm.mode = d.mode === "banner" ? "banner" : "avatar";
      arm.expiresAt = Number(d.expiresAt) || Date.now() + 900000;
      arm.armed = Boolean(buf);
      post({ __laAck: true, armId, ok: arm.armed });
      return;
    }
    if (d.__laDisarm === true) {
      const targetId = typeof d.armId === "string" ? d.armId : "";
      if (targetId && arm.armId && targetId !== arm.armId) return;
      arm.armed = false;
      arm.buf = null;
    }
  });

  const consumeSwap = (target) => {
    if (!arm.armed || !arm.buf || Date.now() > arm.expiresAt || arm.mode !== target) return null;
    const buf = arm.buf;
    const ct = arm.ct;
    activeArmId = arm.armId;
    arm.armed = false;
    arm.buf = null;
    post({ __laSwapped: true, armId: activeArmId, target, mode: arm.mode });
    return { blob: new Blob([buf], { type: ct }), ct };
  };

  const emitResult = (capKind, target, status) => {
    post({ __laResult: true, armId: activeArmId, capKind, target, status });
  };

  const origFetch = window.fetch.bind(window);
  window.fetch = function (input, init) {
    try {
      const url = typeof input === "string" ? input : input instanceof URL ? input.href : input.url;
      const method = String((init && init.method) || (input instanceof Request ? input.method : "GET"));
      const cls = classify(url, method, init && init.body);
      if (!cls) return origFetch(input, init);

      let call;
      if (cls.kind === "put") {
        const consumed = consumeSwap(cls.target);
        if (consumed) {
          const headers = new Headers((init && init.headers) || (input instanceof Request ? input.headers : undefined));
          headers.set("content-type", consumed.ct);
          call =
            input instanceof Request
              ? origFetch(input.url, {
                  method: input.method,
                  mode: input.mode,
                  credentials: input.credentials,
                  cache: input.cache,
                  redirect: input.redirect,
                  referrer: input.referrer,
                  referrerPolicy: input.referrerPolicy,
                  signal: input.signal,
                  ...(init || {}),
                  headers,
                  body: consumed.blob,
                })
              : origFetch(input, { ...(init || {}), headers, body: consumed.blob });
        } else {
          call = origFetch(input, init);
        }
      } else {
        call = origFetch(input, init);
      }

      call.then(
        (res) => emitResult(cls.kind, cls.target, res.status),
        () => emitResult(cls.kind, cls.target, 0),
      );
      return call;
    } catch {
      return origFetch(input, init);
    }
  };

  const metaOf = new WeakMap();
  const { open: origOpen, send: origSend, setRequestHeader: origSetHeader } = XMLHttpRequest.prototype;

  XMLHttpRequest.prototype.open = function (method, url, ...rest) {
    const urlStr = String(url);
    metaOf.set(this, { method, url: urlStr, cls: classify(urlStr, method, null), buffered: [] });
    return origOpen.apply(this, [method, url, ...rest]);
  };

  XMLHttpRequest.prototype.setRequestHeader = function (k, v) {
    const meta = metaOf.get(this);
    if (meta && meta.cls && meta.cls.kind === "put") {
      meta.buffered.push([k, v]);
      return;
    }
    return origSetHeader.call(this, k, v);
  };

  XMLHttpRequest.prototype.send = function (body) {
    let sendBody = body;
    try {
      const meta = metaOf.get(this);
      const cls = meta ? meta.cls || classify(meta.url, meta.method, body) : null;
      if (meta && cls) {
        if (cls.kind === "put") {
          const consumed = consumeSwap(cls.target);
          if (consumed) {
            sendBody = consumed.blob;
            let appliedCt = false;
            for (const [hk, hv] of meta.buffered) {
              if (hk.toLowerCase() === "content-type") {
                origSetHeader.call(this, hk, consumed.ct);
                appliedCt = true;
              } else {
                origSetHeader.call(this, hk, hv);
              }
            }
            if (!appliedCt) origSetHeader.call(this, "Content-Type", consumed.ct);
          } else {
            for (const [hk, hv] of meta.buffered) origSetHeader.call(this, hk, hv);
          }
        }
        this.addEventListener("loadend", () => emitResult(cls.kind, cls.target, this.status));
      }
    } catch {
      sendBody = body;
    }
    return origSend.call(this, sendBody);
  };
})();
