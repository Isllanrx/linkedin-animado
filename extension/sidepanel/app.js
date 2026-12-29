import { inspectImageWasm } from "./wasm-bridge.js";

const LI_MATCH = "*://*.linkedin.com/*";
const LI_PROFILE_MATCH = "*://*.linkedin.com/in/*";
const LI_PROFILE_URL = "https://www.linkedin.com/in/me/";
const PANEL_PORT = "la-sidepanel";
const ARM_TTL_MS = 15 * 60 * 1000;

const $ = (id) => document.getElementById(id);
const els = {
  noTab: $("noTab"),
  openProfile: $("openProfile"),
  goProfile: $("goProfile"),
  result: $("result"),
  s1: $("s1"),
  s2: $("s2"),
  s2Title: $("s2Title"),
  howList: $("howList"),
  drop: $("drop"),
  thumb: $("thumb"),
  preview: $("preview"),
  thumbIcon: $("thumbIcon"),
  dropTitle: $("dropTitle"),
  dropSub: $("dropSub"),
  checks: $("checks"),
  remove: $("remove"),
  file: $("file"),
  waiting: $("waiting"),
  waitingText: $("waitingText"),
  keepOpen: $("keepOpen"),
  mime: $("mime"),
  diagList: $("diagList"),
  copyDiag: $("copyDiag"),
  clearDiag: $("clearDiag"),
  modeButtons: Array.from(document.querySelectorAll(".mode-btn")),
};

let mode = "avatar";
let currentFile = null;
let pending = null;
let swap = null;
let diag = [];
let hasTab = true;
let error = null;

const makeArmId = () => {
  const bytes = new Uint8Array(8);
  crypto.getRandomValues(bytes);
  return Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
};

const bytesToBase64 = (u) => {
  let bin = "";
  for (let i = 0; i < u.length; i += 0x8000) {
    bin += String.fromCharCode(...u.subarray(i, i + 0x8000));
  }
  return btoa(bin);
};

const openProfileTab = async (reload) => {
  const tabs = await chrome.tabs.query({ url: reload ? LI_MATCH : LI_PROFILE_MATCH });
  const latest = tabs.sort((a, b) => (b.lastAccessed || 0) - (a.lastAccessed || 0))[0];
  if (latest && latest.id != null) {
    await chrome.tabs.update(latest.id, reload ? { active: true, url: LI_PROFILE_URL } : { active: true });
    if (latest.windowId != null) await chrome.windows.update(latest.windowId, { focused: true });
  } else {
    await chrome.tabs.create({ url: LI_PROFILE_URL });
  }
};

const effectiveCT = () => els.mime.value || (currentFile && currentFile.report.mime) || "application/octet-stream";

function renderResult() {
  const box = els.result;
  box.replaceChildren();
  box.hidden = !swap && !error;
  const show = (tone, title, body, withProfileBtn) => {
    box.className = `callout callout-${tone}`;
    const t = document.createElement("div");
    t.className = "callout-title";
    t.textContent = title;
    const b = document.createElement("div");
    b.textContent = body;
    box.append(t, b);
    if (withProfileBtn) {
      const btn = document.createElement("button");
      btn.className = "btn";
      btn.type = "button";
      btn.textContent = "Ver meu perfil";
      btn.onclick = () => openProfileTab(true);
      box.append(btn);
    }
  };
  if (error) return show("bad", "Erro", error, false);
  if (!swap) return;
  const failed = (s) => s != null && (s === 0 || s >= 400);
  const code = (s) => (s ? `HTTP ${s}` : "Erro de rede");
  if (failed(swap.putStatus)) {
    show("bad", "LinkedIn rejeitou o upload", `${code(swap.putStatus)}. Prefira GIF ou PNG HDR abaixo de 3.5 MB.`, false);
  } else if (failed(swap.saveStatus)) {
    show("bad", "LinkedIn rejeitou ao salvar", `${code(swap.saveStatus)}. Selecione o arquivo novamente.`, false);
  } else if (swap.saveStatus != null) {
    show("ok", "Alteracao publicada", "Pode levar alguns segundos para atualizar em todo o LinkedIn.", true);
  } else if (swap.putStatus != null) {
    show("info", "Upload enviado", "Clique em Salvar no LinkedIn para concluir.", false);
  } else {
    show("info", "Enviando arquivo...", "Mantenha a aba do LinkedIn aberta.", false);
  }
}

function renderInstructions() {
  els.howList.replaceChildren();
  const items =
    mode === "avatar"
      ? [
          "Clique na sua foto de perfil no LinkedIn.",
          "Clique em Atualizar / Carregar foto.",
          "Selecione qualquer imagem (pode ser o mesmo GIF).",
          "Ignore a previa estatica e clique em Salvar alteracoes.",
        ]
      : [
          "Clique no lapis de edicao da capa do perfil.",
          "Clique em Editar imagem de capa e Carregar foto unica.",
          "Use PNG HDR (para capa dinamica, use Slideshow Premium com 5 imagens 1584x396).",
          "Clique em Salvar alteracoes.",
        ];
  els.s2Title.textContent = mode === "avatar" ? "Troque sua foto de perfil" : "Troque sua capa (PNG HDR)";
  for (const text of items) {
    const li = document.createElement("li");
    li.textContent = text;
    els.howList.append(li);
  }
}

function renderChecks() {
  els.checks.replaceChildren();
  if (!currentFile) return;
  for (const item of currentFile.report.checks) {
    const li = document.createElement("li");
    li.className = item.tone;
    li.textContent = item.text;
    els.checks.append(li);
  }
}

function render() {
  for (const btn of els.modeButtons) {
    btn.classList.toggle("is-active", btn.dataset.mode === mode);
  }
  els.thumb.classList.toggle("is-banner", mode === "banner");
  els.noTab.hidden = hasTab;

  const ready = Boolean(pending) && !error;
  els.s1.className = `card ${ready ? "is-done" : "is-active"}`;
  els.s2.className = `card ${ready ? "is-active" : "is-later"}`;
  els.waiting.hidden = els.keepOpen.hidden = !ready;
  els.waitingText.textContent =
    pending && pending.mode === "banner"
      ? `Armado: proximo upload de capa usara ${pending.name}`
      : `Armado: proximo upload de avatar usara ${(pending && pending.name) || "seu arquivo"}`;
  els.remove.hidden = !currentFile;

  renderChecks();
  renderInstructions();
  renderResult();
  els.diagList.textContent = diag.length
    ? diag
        .map((d) => `[${d.at}] ${String(d.step).toUpperCase()}(${d.target})${d.status != null ? ` ${d.status}` : ""}: ${d.detail}`)
        .join("\n")
    : "Nenhuma requisicao capturada ainda.";
}

async function syncPending() {
  const blocked = currentFile ? currentFile.report.blocked && !els.mime.value : true;
  const nextPending =
    currentFile && !blocked
      ? {
          armId: makeArmId(),
          b64: currentFile.b64,
          ct: effectiveCT(),
          name: currentFile.name,
          mode,
          expiresAt: Date.now() + ARM_TTL_MS,
        }
      : null;
  try {
    const res = await chrome.runtime.sendMessage({ __laCmd: "setPending", pending: nextPending });
    if (res && res.ok === false && res.total > 0) {
      error = res.error || `Falha ao armar (${res.delivered}/${res.total}). Recarregue a aba do LinkedIn.`;
    } else {
      error = null;
    }
  } catch (e) {
    error = e instanceof Error ? e.message : String(e);
  }
  render();
}

function clearFile() {
  currentFile = null;
  if (els.preview.src) URL.revokeObjectURL(els.preview.src);
  els.preview.removeAttribute("src");
  els.preview.hidden = true;
  els.thumbIcon.hidden = false;
  els.dropTitle.textContent = "Solte um GIF ou PNG aqui";
  els.dropSub.textContent = "ou clique para selecionar";
}

async function inspectAndArm(fileObj, rawBytes) {
  try {
    const report = await inspectImageWasm(rawBytes, mode);
    if (els.preview.src) URL.revokeObjectURL(els.preview.src);
    const url = URL.createObjectURL(fileObj);
    els.preview.src = url;
    els.preview.hidden = false;
    els.thumbIcon.hidden = true;
    els.dropTitle.textContent = fileObj.name;
    els.dropSub.textContent = `${report.label} · ${(rawBytes.length / 1024).toFixed(0)} KB · ${report.width}x${report.height}`;
    currentFile = { fileObj, bytes: rawBytes, b64: bytesToBase64(rawBytes), name: fileObj.name, report };
    error = null;
    await syncPending();
  } catch (e) {
    error = e instanceof Error ? e.message : String(e);
    render();
  }
}

async function pick(fileObj) {
  const bytes = new Uint8Array(await fileObj.arrayBuffer());
  await inspectAndArm(fileObj, bytes);
}

async function checkTabs() {
  hasTab = (await chrome.tabs.query({ url: LI_MATCH })).length > 0;
  render();
}

chrome.tabs.onUpdated.addListener((_id, info) => {
  if (info.url || info.status === "complete") checkTabs();
});
chrome.tabs.onRemoved.addListener(() => checkTabs());

chrome.storage.session.get(["laPending", "laSwap", "laDiag"]).then((s) => {
  pending = s.laPending || null;
  swap = s.laSwap || null;
  diag = s.laDiag || [];
  if (pending && pending.mode) mode = pending.mode;
  render();
});

chrome.storage.onChanged.addListener((c, area) => {
  if (area !== "session") return;
  if ("laPending" in c) pending = c.laPending.newValue || null;
  if ("laDiag" in c) diag = c.laDiag.newValue || [];
  if ("laSwap" in c) {
    swap = c.laSwap.newValue || null;
    error = null;
    if (swap && !pending) clearFile();
  }
  render();
});

for (const btn of els.modeButtons) {
  btn.onclick = async () => {
    const next = btn.dataset.mode;
    if (!next || next === mode) return;
    mode = next;
    if (currentFile) {
      await inspectAndArm(currentFile.fileObj, currentFile.bytes);
    } else {
      await syncPending();
    }
  };
}

els.openProfile.onclick = () => openProfileTab(false);
els.goProfile.onclick = () => openProfileTab(false);
els.drop.onclick = () => els.file.click();
els.file.onchange = () => {
  const f = els.file.files && els.file.files[0];
  if (f) pick(f);
  els.file.value = "";
};
els.drop.ondragover = (e) => {
  e.preventDefault();
  els.drop.classList.add("is-over");
};
els.drop.ondragleave = () => els.drop.classList.remove("is-over");
els.drop.ondrop = (e) => {
  e.preventDefault();
  els.drop.classList.remove("is-over");
  const f = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
  if (f) pick(f);
};
els.mime.onchange = () => syncPending();
els.remove.onclick = () => {
  clearFile();
  syncPending();
};
els.copyDiag.onclick = async () => {
  try {
    await navigator.clipboard.writeText(els.diagList.textContent || "");
    els.copyDiag.textContent = "Copiado!";
    window.setTimeout(() => {
      els.copyDiag.textContent = "Copiar diagnostico";
    }, 1500);
  } catch {}
};
els.clearDiag.onclick = async () => {
  await chrome.runtime.sendMessage({ __laCmd: "clearDiag" }).catch(() => {});
  diag = [];
  render();
};

checkTabs();
chrome.runtime.connect({ name: PANEL_PORT });
