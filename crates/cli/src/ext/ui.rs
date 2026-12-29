pub const INDEX_HTML: &str = r#"<!doctype html>
<html lang="pt-BR">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>LinkedIn Animado</title>
    <link rel="stylesheet" href="./style.css" />
  </head>
  <body>
    <header class="hero">
      <div class="hero-left">
        <img class="logo" src="../icons/48.png" alt="LinkedIn Animado" />
        <div>
          <h1 class="brand-name">LinkedIn Animado</h1>
          <p class="brand-sub" id="engineLabel">Motor Rust WebAssembly</p>
        </div>
      </div>
      <span id="statusPill" class="pill pill-idle">Aguardando</span>
    </header>

    <main class="container">
      <nav class="tabs" role="tablist" aria-label="Tipo de mídia">
        <button id="modeAvatar" class="tab is-active" type="button" data-mode="avatar">
          <span class="tab-title">Foto de Perfil</span>
          <span class="tab-hint">GIF animado · PNG HDR</span>
        </button>
        <button id="modeBanner" class="tab" type="button" data-mode="banner">
          <span class="tab-title">Capa do Perfil</span>
          <span class="tab-hint">PNG HDR · 4:1</span>
        </button>
      </nav>

      <div id="result" class="banner" hidden></div>

      <section class="stage" id="drop" tabindex="0" role="button" aria-label="Selecionar imagem">
        <div id="emptyState" class="empty-state">
          <div class="upload-glyph" aria-hidden="true">
            <svg viewBox="0 0 24 24" width="26" height="26" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <path d="M12 16V4m0 0-4 4m4-4 4 4" />
              <path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2" />
            </svg>
          </div>
          <div class="empty-title">Arraste seu GIF ou PNG aqui</div>
          <div class="empty-sub">ou clique para escolher um arquivo do computador</div>
        </div>

        <div id="loadedState" class="loaded-state" hidden>
          <div id="previewFrame" class="preview-frame is-avatar">
            <img id="preview" alt="Prévia da imagem" />
          </div>
          <div id="fileName" class="file-name"></div>
          <div id="metaChips" class="chips"></div>
          <div class="stage-actions">
            <button id="changeBtn" class="btn btn-soft" type="button">Trocar arquivo</button>
            <button id="remove" class="btn btn-ghost" type="button">Limpar</button>
          </div>
        </div>
        <input id="file" type="file" accept="image/gif,image/png,image/jpeg,.gif,.png,.jpg,.jpeg" hidden />
      </section>

      <ul id="checks" class="checks" hidden></ul>

      <section class="action-panel" id="actionPanel">
        <div id="actionTitle" class="action-title">Como aplicar</div>
        <p id="actionDesc" class="action-desc"></p>
        <div class="action-row">
          <button id="goProfile" class="btn btn-primary btn-block" type="button">Abrir meu perfil no LinkedIn</button>
        </div>
        <p id="keepOpen" class="keep-note" hidden>Mantenha este painel aberto até concluir o clique em Salvar no LinkedIn.</p>
      </section>
    </main>

    <footer class="footer">
      <strong>Desenvolvido por Isllan Toso</strong>
      <span>Projeto independente · Sem afiliação com LinkedIn</span>
    </footer>

    <script type="module" src="./app.js"></script>
  </body>
</html>
"#;

pub const STYLE_CSS: &str = r#":root {
  color-scheme: light dark;
  --bg: #f3f6fb;
  --card: #ffffff;
  --sunken: #e9eff7;
  --fg: #0f172a;
  --muted: #556277;
  --line: #d9e2ef;
  --accent: #0a66c2;
  --accent-2: #0ea5e9;
  --accent-soft: #e6f2fc;
  --on-accent: #ffffff;
  --ok: #15803d;
  --ok-soft: #e6f7ec;
  --warn: #a16207;
  --warn-soft: #fef6df;
  --bad: #b91c1c;
  --bad-soft: #feeaea;
  --radius: 14px;
  --shadow: 0 6px 20px rgb(15 23 42 / .06);
}

@media (prefers-color-scheme: dark) {
  :root {
    --bg: #0c121c;
    --card: #131c2b;
    --sunken: #1b2638;
    --fg: #f1f5f9;
    --muted: #94a3b8;
    --line: #243247;
    --accent: #38bdf8;
    --accent-2: #0284c7;
    --accent-soft: #102a43;
    --on-accent: #071320;
    --ok: #4ade80;
    --ok-soft: #102b1c;
    --warn: #facc15;
    --warn-soft: #2b230d;
    --bad: #f87171;
    --bad-soft: #311519;
    --shadow: 0 8px 24px rgb(0 0 0 / .35);
  }
}

*, *::before, *::after { box-sizing: border-box; }
[hidden] { display: none !important; }
body {
  margin: 0;
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  font: 13.5px/1.45 system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  background: var(--bg);
  color: var(--fg);
}

.hero {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 14px 16px;
  background: linear-gradient(135deg, #0b1e39 0%, #0a66c2 65%, #0ea5e9 100%);
  color: #ffffff;
}
.hero-left { display: flex; align-items: center; gap: 10px; min-width: 0; }
.logo { width: 34px; height: 34px; border-radius: 9px; box-shadow: 0 2px 8px rgb(0 0 0 / .25); }
.brand-name { margin: 0; font-size: 15px; font-weight: 750; letter-spacing: -.01em; }
.brand-sub { margin: 1px 0 0; font-size: 11px; color: rgb(255 255 255 / .8); }

.pill {
  flex: none;
  font-size: 11px;
  font-weight: 700;
  padding: 4px 10px;
  border-radius: 999px;
  letter-spacing: .01em;
}
.pill-idle { background: rgb(255 255 255 / .16); color: #ffffff; }
.pill-armed { background: #22c55e; color: #052e16; box-shadow: 0 0 0 3px rgb(34 197 94 / .28); }
.pill-warn { background: #facc15; color: #422006; }

.container { flex: 1; padding: 14px; display: grid; gap: 12px; align-content: start; }

.tabs { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
.tab {
  display: grid;
  gap: 2px;
  padding: 10px 12px;
  text-align: left;
  font: inherit;
  color: var(--muted);
  background: var(--card);
  border: 1.5px solid var(--line);
  border-radius: 12px;
  cursor: pointer;
  transition: border-color .15s ease, transform .1s ease, background-color .15s ease;
}
.tab:hover { border-color: var(--accent); }
.tab.is-active { border-color: var(--accent); background: var(--accent-soft); color: var(--fg); }
.tab-title { font-size: 13px; font-weight: 700; }
.tab-hint { font-size: 11px; color: var(--muted); }

.banner { padding: 12px; border-radius: 12px; display: grid; gap: 6px; font-size: 12.5px; }
.banner-ok { background: var(--ok-soft); color: var(--ok); }
.banner-warn { background: var(--warn-soft); color: var(--warn); }
.banner-bad { background: var(--bad-soft); color: var(--bad); }
.banner-info { background: var(--accent-soft); color: var(--accent); }
.banner-title { font-weight: 750; font-size: 13px; }

.stage {
  background: var(--card);
  border: 1.5px dashed var(--line);
  border-radius: var(--radius);
  padding: 18px 14px;
  text-align: center;
  cursor: pointer;
  box-shadow: var(--shadow);
  transition: border-color .15s ease, background-color .15s ease;
}
.stage:hover, .stage.is-over { border-color: var(--accent); background: var(--accent-soft); }
.stage.is-loaded { border-style: solid; cursor: default; }

.empty-state { display: grid; justify-items: center; gap: 6px; padding: 8px 0; }
.upload-glyph {
  width: 48px;
  height: 48px;
  border-radius: 999px;
  display: grid;
  place-items: center;
  background: var(--accent-soft);
  color: var(--accent);
}
.empty-title { font-size: 14px; font-weight: 700; }
.empty-sub { font-size: 12px; color: var(--muted); }

.loaded-state { display: grid; justify-items: center; gap: 10px; }
.preview-frame {
  overflow: hidden;
  background: var(--sunken);
  border: 3px solid var(--accent);
  box-shadow: 0 4px 14px rgb(10 102 194 / .2);
}
.preview-frame.is-avatar { width: 112px; height: 112px; border-radius: 999px; }
.preview-frame.is-banner { width: 100%; aspect-ratio: 4 / 1; border-radius: 10px; }
.preview-frame img { width: 100%; height: 100%; object-fit: cover; display: block; }

.file-name {
  max-width: 100%;
  font-size: 13px;
  font-weight: 700;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.chips { display: flex; flex-wrap: wrap; justify-content: center; gap: 6px; }
.chip {
  font-size: 11px;
  font-weight: 600;
  padding: 3px 8px;
  border-radius: 999px;
  background: var(--sunken);
  color: var(--fg);
}
.stage-actions { display: flex; gap: 8px; justify-content: center; margin-top: 2px; }

.checks { list-style: none; margin: 0; padding: 0; display: grid; gap: 6px; font-size: 12px; }
.checks li { padding: 8px 10px; border-radius: 10px; font-weight: 500; }
.checks li.ok { background: var(--ok-soft); color: var(--ok); }
.checks li.warn { background: var(--warn-soft); color: var(--warn); }
.checks li.bad { background: var(--bad-soft); color: var(--bad); }

.action-panel {
  background: var(--card);
  border: 1px solid var(--line);
  border-radius: var(--radius);
  padding: 14px;
  display: grid;
  gap: 8px;
}
.action-panel.is-armed { border-color: var(--ok); background: var(--ok-soft); }
.action-title { font-size: 13px; font-weight: 750; }
.action-desc { margin: 0; font-size: 12.5px; color: var(--muted); }
.action-panel.is-armed .action-desc { color: var(--fg); }
.action-row { margin-top: 2px; }
.keep-note { margin: 0; font-size: 11px; color: var(--muted); text-align: center; }

.btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 36px;
  padding: 0 14px;
  border-radius: 10px;
  border: 1px solid var(--line);
  background: var(--card);
  color: var(--fg);
  font: inherit;
  font-size: 12.5px;
  font-weight: 650;
  cursor: pointer;
}
.btn:hover { filter: brightness(.97); }
.btn-soft { background: var(--sunken); border-color: transparent; }
.btn-ghost { background: transparent; border-color: transparent; color: var(--muted); }
.btn-primary {
  background: linear-gradient(135deg, var(--accent) 0%, var(--accent-2) 100%);
  border-color: transparent;
  color: var(--on-accent);
}
.btn-block { width: 100%; }

.footer {
  padding: 12px 14px 14px;
  border-top: 1px solid var(--line);
  display: grid;
  gap: 2px;
  text-align: center;
  font-size: 11px;
  color: var(--muted);
}
.footer strong { color: var(--fg); font-weight: 700; }
"#;
