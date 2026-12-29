# LinkedIn Animado

Ferramenta em **Rust + WebAssembly** e extensao **Chrome Manifest V3** para publicar **GIF animado na foto de perfil** e **PNG HDR na capa** do LinkedIn, alem de CLI nativa para gerar avatares em loop infinito (efeito boomerang suave) e slides `1584x396` para o Slideshow do LinkedIn Premium.

> **Aviso de uso:** esta extensao altera localmente o corpo da requisicao de upload durante a troca de foto/capa no navegador. Use por sua conta e risco. Projeto independente, sem afiliacao com LinkedIn Corporation.

## Arquitetura

Workspace Cargo sem dependencias externas de runtime:

- `crates/core` (`linkedin-animado-core`): parser binario em Rust para GIF (dimensoes, contagem estrutural de frames e bloco `NETSCAPE2.0` de loop infinito), PNG (`IHDR`, `acTL`, `cICP`, `iCCP`, `mDCv`, `cLLi`), JPEG, WebP, AVIF, HEIC, JPEG XL e SVG; regras de compatibilidade por alvo (`avatar` / `banner`) e redacao de credenciais em diagnosticos.
- `crates/wasm` (`linkedin-animado-wasm`): modulo `cdylib` compilado para `wasm32-unknown-unknown`, executado diretamente no sidepanel da extensao Chrome MV3.
- `crates/cli` (`linkedin-animado`): CLI nativa com subcomandos `inspect`, `avatar`, `banner-slides` e `pack-ext` (inclui gerador de icones PNG em Rust puro).
- `extension/`: extensao Chrome MV3 (`minimum_chrome_version: 114`) com content script `world: "MAIN"` em `document_start`, ACK de armamento, expiracao de 15 minutos, retry automatico em erros transitorios (`408`, `429`, `5xx`), override de `Content-Type` em `fetch` e `XMLHttpRequest`, e diagnostico redatado sem tokens.

## Comportamento do servidor do LinkedIn

| Alvo | Formato | Resultado servido pelo LinkedIn |
| --- | --- | --- |
| Foto de perfil (Avatar) | GIF animado | Mantem animacao (prefira `320x320` ou `400x400`, abaixo de 3.5 MB) |
| Foto de perfil (Avatar) | PNG HDR (`cICP`/`iCCP`) | Preserva perfil HDR |
| Capa (Banner) | PNG HDR (`cICP`/`iCCP`) | Preserva perfil HDR no JPEG gerado (`1400x350`) |
| Capa (Banner) | GIF / APNG | Convertido em JPEG estatico no servidor; para capa dinamica use o Slideshow oficial do LinkedIn Premium Business (ate 5 imagens `1584x396`) |

## Requisitos

- Rust 1.85+ com alvo WebAssembly (`rustup target add wasm32-unknown-unknown`)
- `ffmpeg` no `PATH` (necessario apenas para os subcomandos `avatar` e `banner-slides` da CLI)
- Google Chrome 114+

## Como instalar a extensao pronta (Release)

1. Baixe `linkedin-animado-chrome-v1.0.0.zip` na aba **Releases** deste repositorio e extraia em uma pasta local.
2. Abra `chrome://extensions` no Chrome e ative o **Modo do desenvolvedor**.
3. Clique em **Carregar sem compactacao** e selecione a pasta extraida (onde esta `manifest.json`).
4. Abra seu perfil do LinkedIn, clique no icone **LinkedIn Animado**, escolha o GIF ou PNG HDR e troque a foto normalmente.

## Como compilar localmente (PowerShell)

```powershell
rustup target add wasm32-unknown-unknown
cargo nextest run
cargo run -p linkedin-animado-cli -- pack-ext --out dist/chrome-mv3 --zip dist/linkedin-animado-chrome-v1.0.0.zip
```

## Uso da CLI (PowerShell)

### Gerar avatar GIF com loop infinito suave (boomerang) a partir de video ou Live Photo (`.mov`)

```powershell
cargo run -p linkedin-animado-cli -- avatar "C:\caminho\video.mov" --out "avatar-animado.gif" --fps 16 --size 320 --start 0.25 --end 2.25
```

### Inspecionar qualquer imagem antes do upload

```powershell
cargo run -p linkedin-animado-cli -- inspect "avatar-animado.gif" --mode avatar
```

### Gerar 5 slides `1584x396` para o Slideshow oficial do LinkedIn Premium

```powershell
cargo run -p linkedin-animado-cli -- banner-slides "animacao.gif" --out-dir "slides-capa" --count 5
```

## Privacidade

Todo o processamento de inspecao binaria (Rust/WASM) e substituicao de upload ocorre localmente no navegador. Nenhum dado, token ou imagem e enviado para servidores de terceiros.

## Licenca

MIT — veja [LICENSE](LICENSE).
