# LinkedIn Animado

Workspace Rust + WebAssembly e extensao Chrome Manifest V3 para publicar **GIF animado na foto de perfil** e **PNG HDR na capa** do LinkedIn, com CLI nativa para gerar avatares em loop infinito (boomerang) e slides `1584x396` para o Slideshow do LinkedIn Premium.

Sem afiliacao com LinkedIn Corporation. Use por sua conta e risco.

## Estrutura

- `crates/core`: parser binario em Rust (GIF com dimensoes, frames e loop `NETSCAPE2.0`; PNG `IHDR`/`acTL`/`cICP`/`iCCP`/`mDCv`/`cLLi`; JPEG, WebP, AVIF, HEIC, JXL e SVG) e validacao por alvo (`avatar` / `banner`).
- `crates/wasm`: modulo `cdylib` (`wasm32-unknown-unknown`) carregado no sidepanel da extensao.
- `crates/cli`: binario `linkedin-animado` (`inspect`, `avatar`, `banner-slides`, `pack-ext`), com gerador de icones PNG e empacotador ZIP em Rust puro.
- `extension/`: extensao Chrome MV3 (`world: "MAIN"` em `document_start`, override de `Content-Type` em `fetch` e `XMLHttpRequest`, ACK de armamento e expiracao de 15 min).

## Comportamento do servidor do LinkedIn

| Alvo | Formato | Resultado servido |
| --- | --- | --- |
| Avatar | GIF animado | Mantem animacao (`320x320` ou `400x400`, abaixo de 3.5 MB) |
| Avatar | PNG HDR | Preserva perfil HDR |
| Capa | PNG HDR | Preserva perfil HDR no JPEG gerado (`1400x350`) |
| Capa | GIF / APNG | Convertido em JPEG estatico no servidor; use Slideshow Premium (ate 5 imagens `1584x396`) |

## Instalacao da extensao

1. Baixe e extraia `linkedin-animado-chrome-v1.0.0.zip` na aba **Releases**.
2. Abra `chrome://extensions`, ative o **Modo do desenvolvedor** e clique em **Carregar sem compactacao** apontando para a pasta extraida.

## Compilacao e testes (PowerShell)

```powershell
rustup target add wasm32-unknown-unknown
cargo nextest run --workspace
cargo run -p linkedin-animado-cli -- pack-ext --out dist/chrome-mv3 --zip dist/linkedin-animado-chrome-v1.0.0.zip
```

## Uso da CLI (PowerShell)

```powershell
cargo run -p linkedin-animado-cli -- avatar "C:\caminho\video.mov" --out "avatar-animado.gif" --fps 16 --size 320 --crop-y 0.58
cargo run -p linkedin-animado-cli -- inspect "avatar-animado.gif" --mode avatar
cargo run -p linkedin-animado-cli -- banner-slides "animacao.gif" --out-dir "slides-capa" --count 5 --bg "#000000"
```

## Licenca

MIT — [LICENSE](LICENSE).
