(() => {
  const RETRYABLE = new Set([0, 408, 429, 500, 502, 503, 504]);
  const RETRY_WINDOW_MS = 60000;
  const SENSITIVE = new Set([
    "authorization",
    "cookie",
    "set-cookie",
    "csrf-token",
    "x-csrf-token",
    "x-li-track",
    "x-restli-token",
    "x-li-pem-metadata",
  ]);
  const MIME_RE = /^[a-z0-9!#$&^_.+-]+\/[a-z0-9!#$&^_.+-]+$/i;

  const safeUrl = (raw) => {
    try {
      const u = new URL(raw, location.href);
      return `${u.origin}${u.pathname}`;
    } catch {
      return String(raw).split("?")[0] || String(raw);
    }
  };

  const sanitizeMime = (raw) => {
    const cleaned = String(raw || "").trim().toLowerCase().split(";")[0].trim();
    return MIME_RE.test(cleaned) ? cleaned : "application/octet-stream";
  };

  const redactHeaders = (headers) => {
    const out = {};
    for (const [k, v] of Object.entries(headers)) {
      const lk = k.toLowerCase();
      out[lk] = SENSITIVE.has(lk) ? "[redacted]" : String(v).slice(0, 120);
    }
    return out;
  };

  const headersToObj = (h) => {
    const out = {};
    if (!h) return out;
    new Headers(h).forEach((v, k) => {
      out[k.toLowerCase()] = v;
    });
    return out;
  };

  const b64ToBuf = (b64) => {
    const bin = atob(b64);
    const out = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
    return out.buffer;
  };

  const post = (msg) => {
    try {
      window.postMessage(msg, location.origin);
    } catch {}
  };

  const diag = (step, target, detail, status) => {
    post({
      __laDiag: true,
      entry: { at: new Date().toISOString().slice(11, 23), step, target, status, detail },
    });
  };

  const classify = (rawUrl, rawMethod) => {
    const method = String(rawMethod || "GET").toUpperCase();
    const full = String(rawUrl || "").toLowerCase();
    const path = safeUrl(rawUrl).toLowerCase();
    if (full.includes("validateanduploadprofilephoto")) return { kind: "validate", target: "avatar" };
    if (full.includes("profileimageregister") || full.includes("validateanduploadprofilebackground")) {
      return { kind: "validate", target: "banner" };
    }
    if (full.includes("saveprofilepicture")) return { kind: "save", target: "avatar" };
    if (full.includes("saveprofilebackgroundimage")) return { kind: "save", target: "banner" };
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
    retried: false,
    lastSwapAt: 0,
    lastSwapBuf: null,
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
      arm.retried = false;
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
    arm.lastSwapBuf = buf;
    arm.lastSwapAt = Date.now();
    arm.armed = false;
    arm.buf = null;
    post({ __laSwapped: true, armId: activeArmId, target, mode: arm.mode });
    diag("swap", target, `PUT substituido (${buf.byteLength} bytes, ${ct})`);
    return { blob: new Blob([buf], { type: ct }), ct };
  };

  const onPutEnd = (target, url, status, swapped, headers) => {
    const ct = headers["content-type"] || "(none)";
    diag("put", target, `${safeUrl(url)} | ct=${ct} | swapped=${swapped}`, status);
    if (!swapped) return;
    if (
      RETRYABLE.has(status) &&
      !arm.retried &&
      arm.lastSwapBuf &&
      Date.now() - arm.lastSwapAt <= RETRY_WINDOW_MS
    ) {
      arm.retried = true;
      arm.buf = arm.lastSwapBuf;
      arm.armed = true;
      diag("error", target, `PUT retornou HTTP ${status}; rearmado automaticamente uma vez`, status);
    }
    post({ __laResult: true, armId: activeArmId, capKind: "put", target, status });
  };

  const onSaveEnd = (target, url, status) => {
    diag("save", target, safeUrl(url), status);
    post({ __laResult: true, armId: activeArmId, capKind: "save", target, status });
  };

  const origFetch = window.fetch.bind(window);
  window.fetch = function (input, init) {
    try {
      const url = typeof input === "string" ? input : input instanceof URL ? input.href : input.url;
      const method = String((init && init.method) || (input instanceof Request ? input.method : "GET"));
      const cls = classify(url, method);
      if (!cls) return origFetch(input, init);

      const baseHeaders = new Headers((init && init.headers) || (input instanceof Request ? input.headers : undefined));
      let nextInit = init ? { ...init } : {};
      let swapped = false;

      if (cls.kind === "put") {
        const consumed = consumeSwap(cls.target);
        if (consumed) {
          swapped = true;
          baseHeaders.set("content-type", consumed.ct);
          nextInit = { ...nextInit, headers: baseHeaders, body: consumed.blob };
        }
      }

      const finalHeaders = redactHeaders(headersToObj(baseHeaders));
      const req = swapped
        ? input instanceof Request
          ? origFetch(input.url, {
              method: input.method,
              mode: input.mode,
              credentials: input.credentials,
              cache: input.cache,
              redirect: input.redirect,
              referrer: input.referrer,
              referrerPolicy: input.referrerPolicy,
              signal: input.signal,
              ...nextInit,
              headers: baseHeaders,
            })
          : origFetch(input, nextInit)
        : origFetch(input, init);

      req.then(
        (res) => {
          if (cls.kind === "put") onPutEnd(cls.target, url, res.status, swapped, finalHeaders);
          else if (cls.kind === "save") onSaveEnd(cls.target, url, res.status);
        },
        () => {
          if (cls.kind === "put") onPutEnd(cls.target, url, 0, swapped, finalHeaders);
          else if (cls.kind === "save") onSaveEnd(cls.target, url, 0);
        },
      );
      return req;
    } catch {
      return origFetch(input, init);
    }
  };

  const metaOf = new WeakMap();
  const { open: origOpen, send: origSend, setRequestHeader: origSetHeader } = XMLHttpRequest.prototype;

  XMLHttpRequest.prototype.open = function (method, url, ...rest) {
    const urlStr = String(url);
    metaOf.set(this, { method, url: urlStr, cls: classify(urlStr, method), headers: {}, buffered: [] });
    return origOpen.apply(this, [method, url, ...rest]);
  };

  XMLHttpRequest.prototype.setRequestHeader = function (k, v) {
    const meta = metaOf.get(this);
    if (meta && meta.cls && meta.cls.kind === "put") {
      meta.buffered.push([k, v]);
      meta.headers[k.toLowerCase()] = v;
      return;
    }
    if (meta) meta.headers[k.toLowerCase()] = v;
    return origSetHeader.call(this, k, v);
  };

  XMLHttpRequest.prototype.send = function (body) {
    let sendBody = body;
    try {
      const meta = metaOf.get(this);
      const cls = meta && meta.cls;
      if (meta && cls) {
        let swapped = false;
        if (cls.kind === "put") {
          const consumed = consumeSwap(cls.target);
          if (consumed) {
            swapped = true;
            sendBody = consumed.blob;
            let appliedCt = false;
            for (const [hk, hv] of meta.buffered) {
              if (hk.toLowerCase() === "content-type") {
                origSetHeader.call(this, hk, consumed.ct);
                meta.headers["content-type"] = consumed.ct;
                appliedCt = true;
                continue;
              }
              origSetHeader.call(this, hk, hv);
            }
            if (!appliedCt) {
              origSetHeader.call(this, "Content-Type", consumed.ct);
              meta.headers["content-type"] = consumed.ct;
            }
          } else {
            for (const [hk, hv] of meta.buffered) origSetHeader.call(this, hk, hv);
          }
        }
        const snapshot = redactHeaders(meta.headers);
        this.addEventListener("loadend", () => {
          if (cls.kind === "put") onPutEnd(cls.target, meta.url, this.status, swapped, snapshot);
          else if (cls.kind === "save") onSaveEnd(cls.target, meta.url, this.status);
        });
      }
    } catch {}
    return origSend.call(this, sendBody);
  };
})();
