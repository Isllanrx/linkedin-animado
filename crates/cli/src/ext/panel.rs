pub const APP_JS: &str = r#"import { inspectImageWasm } from "./wasm-bridge.js";

const LI_MATCH = "*://*.linkedin.com/*";
const LI_PROFILE_MATCH = "*://*.linkedin.com/in/*";
const LI_PROFILE_URL = "https://www.linkedin.com/in/me/";
const PANEL_PORT = "la-sidepanel";
const ARM_TTL_MS = 15 * 60 * 1000;

const $ = (id) => document.getElementById(id);
const els = {
  engineLabel: $("engineLabel"),
  statusPill: $("statusPill"),
  result: $("result"),
  drop: $("drop"),
  emptyState: $("emptyState"),
  loadedState: $("loadedState"),
  previewFrame: $("previewFrame"),
  preview: $("preview"),
  fileName: $("fileName"),
  metaChips: $("metaChips"),
  changeBtn: $("changeBtn"),
  remove: $("remove"),
  file: $("file"),
  checks: $("checks"),
  actionPanel: $("actionPanel"),
  actionTitle: $("actionTitle"),
  actionDesc: $("actionDesc"),
  goProfile: $("goProfile"),
  keepOpen: $("keepOpen"),
  modeButtons: Array.from(document.querySelectorAll(".tab")),
};

let mode = "avatar";
let currentFile = null;
let pending = null;
let swap = null;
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

function renderStatusPill(ready) {
  if (!hasTab) {
    els.statusPill.className = "pill pill-warn";
    els.statusPill.textContent = "Sem aba";
    return;
  }
  if (ready) {
    els.statusPill.className = "pill pill-armed";
    els.statusPill.textContent = "Armado";
    return;
  }
  els.statusPill.className = "pill pill-idle";
  els.statusPill.textContent = "Pronto";
}

function renderResult() {
  const box = els.result;
  box.replaceChildren();
  box.hidden = !swap && !error;
  const show = (tone, title, body, withProfileBtn) => {
    box.className = `banner banner-${tone}`;
    const t = document.createElement("div");
    t.className = "banner-title";
    t.textContent = title;
    const b = document.createElement("div");
    b.textContent = body;
    box.append(t, b);
    if (withProfileBtn) {
      const btn = document.createElement("button");
      btn.className = "btn btn-primary";
      btn.type = "button";
      btn.textContent = "Ver perfil atualizado";
      btn.onclick = () => openProfileTab(true);
      box.append(btn);
    }
  };
  if (error) return show("bad", "Não foi possível armar", error, false);
  if (!swap) return;
  const failed = (s) => s != null && (s === 0 || s >= 400);
  const code = (s) => (s ? `HTTP ${s}` : "Erro de rede");
  if (failed(swap.putStatus)) {
    show("bad", "Upload rejeitado pelo LinkedIn", `${code(swap.putStatus)}. Prefira GIF ou PNG HDR abaixo de 3.5 MB.`, false);
  } else if (failed(swap.saveStatus)) {
    show("bad", "Falha ao salvar no LinkedIn", `${code(swap.saveStatus)}. Escolha o arquivo novamente.`, false);
  } else if (swap.saveStatus != null) {
    show("ok", "Publicado com sucesso", "Pode levar alguns segundos para propagar no perfil.", true);
  } else if (swap.putStatus != null) {
    show("info", "Arquivo enviado", "Clique em Salvar alterações no LinkedIn para publicar.", false);
  } else {
    show("info", "Enviando seu arquivo...", "Aguarde concluir sem fechar a aba do LinkedIn.", false);
  }
}

function renderMetaChips() {
  els.metaChips.replaceChildren();
  if (!currentFile) return;
  const r = currentFile.report;
  const tags = [r.label, `${(r.bytes / 1024).toFixed(0)} KB`];
  if (r.width && r.height) tags.push(`${r.width}x${r.height}`);
  if (r.animated && r.loopsForever) tags.push("Loop infinito");
  for (const label of tags) {
    const span = document.createElement("span");
    span.className = "chip";
    span.textContent = label;
    els.metaChips.append(span);
  }
}

function renderChecks() {
  els.checks.replaceChildren();
  const list = currentFile ? currentFile.report.checks : [];
  els.checks.hidden = list.length === 0;
  for (const item of list) {
    const li = document.createElement("li");
    li.className = item.tone;
    li.textContent = item.text;
    els.checks.append(li);
  }
}

function renderAction(ready) {
  els.actionPanel.classList.toggle("is-armed", ready);
  els.keepOpen.hidden = !ready;
  if (!hasTab) {
    els.actionTitle.textContent = "Abra seu perfil no LinkedIn";
    els.actionDesc.textContent = "A extensão precisa de uma aba do LinkedIn aberta para interceptar o upload.";
    els.goProfile.textContent = "Abrir LinkedIn";
    return;
  }
  if (ready) {
    els.actionTitle.textContent = mode === "avatar" ? "Pronto para trocar o avatar" : "Pronto para trocar a capa";
    els.actionDesc.textContent =
      mode === "avatar"
        ? "No LinkedIn, clique na foto de perfil > Atualizar > Carregar foto (qualquer imagem). Ignore a prévia estática e clique em Salvar alterações."
        : "No LinkedIn, clique no lápis da capa > Editar imagem de capa > Carregar foto única e clique em Salvar alterações.";
    els.goProfile.textContent = "Ir para meu perfil no LinkedIn";
    return;
  }
  els.actionTitle.textContent = "Selecione uma imagem acima";
  els.actionDesc.textContent =
    mode === "avatar"
      ? "Envie um GIF animado (320x320 ou 400x400, abaixo de 3.5 MB) ou PNG HDR para foto de perfil."
      : "Envie um PNG HDR (1584x396) para capa. GIFs na capa são convertidos em JPEG estático pelo servidor.";
  els.goProfile.textContent = "Abrir meu perfil no LinkedIn";
}

function render() {
  for (const btn of els.modeButtons) {
    btn.classList.toggle("is-active", btn.dataset.mode === mode);
  }
  els.previewFrame.className = `preview-frame ${mode === "banner" ? "is-banner" : "is-avatar"}`;
  els.drop.classList.toggle("is-loaded", Boolean(currentFile));
  els.emptyState.hidden = Boolean(currentFile);
  els.loadedState.hidden = !currentFile;
  if (currentFile) {
    els.fileName.textContent = currentFile.name;
    els.engineLabel.textContent =
      currentFile.report.engine === "wasm" ? "Motor Rust WebAssembly" : "Modo Fallback JS";
  }

  const ready = Boolean(pending) && !error && hasTab;
  renderStatusPill(ready);
  renderMetaChips();
  renderChecks();
  renderAction(ready);
  renderResult();
}

async function syncPending() {
  const nextPending =
    currentFile && !currentFile.report.blocked
      ? {
          armId: makeArmId(),
          b64: currentFile.b64,
          ct: currentFile.report.mime,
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
}

async function inspectAndArm(fileObj, rawBytes) {
  try {
    const report = await inspectImageWasm(rawBytes, mode);
    if (els.preview.src) URL.revokeObjectURL(els.preview.src);
    els.preview.src = URL.createObjectURL(fileObj);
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

chrome.storage.session.get(["laPending", "laSwap"]).then((s) => {
  pending = s.laPending || null;
  swap = s.laSwap || null;
  if (pending && pending.mode) mode = pending.mode;
  render();
});

chrome.storage.onChanged.addListener((c, area) => {
  if (area !== "session") return;
  if ("laPending" in c) pending = c.laPending.newValue || null;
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
    if (currentFile) await inspectAndArm(currentFile.fileObj, currentFile.bytes);
    else await syncPending();
  };
}

els.goProfile.onclick = () => openProfileTab(false);
els.drop.onclick = (e) => {
  if (e.target.closest("button")) return;
  if (!currentFile) els.file.click();
};
els.drop.onkeydown = (e) => {
  if ((e.key === "Enter" || e.key === " ") && !currentFile) {
    e.preventDefault();
    els.file.click();
  }
};
els.changeBtn.onclick = () => els.file.click();
els.remove.onclick = () => {
  clearFile();
  syncPending();
};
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

checkTabs();
chrome.runtime.connect({ name: PANEL_PORT });
"#;
