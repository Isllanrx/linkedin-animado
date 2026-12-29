# LinkedIn Animado

Extensão Chrome MV3 com motor de análise binária em **Rust + WebAssembly** e CLI nativa para publicar **GIF animado na foto de perfil** e **PNG HDR na capa** do LinkedIn.

## Instalação no Chrome

1. Baixe e extraia `linkedin-animado-chrome-v1.0.0.zip` na aba **Releases**.
2. Abra `chrome://extensions`, ative o **Modo do desenvolvedor** e clique em **Carregar sem compactação** selecionando a pasta extraída.
3. Abra seu perfil no LinkedIn, clique no ícone **LinkedIn Animado**, escolha o GIF ou PNG HDR e troque a foto normalmente.

> Na capa, o servidor do LinkedIn converte GIF/APNG em JPEG estático; apenas PNG HDR preserva efeito especial. Para capa dinâmica, use o Slideshow oficial do LinkedIn Premium Business (até 5 imagens `1584x396`).

## Build local (PowerShell)

```powershell
rustup target add wasm32-unknown-unknown
cargo nextest run --workspace
cargo run -p linkedin-animado-cli -- pack-ext --out dist/chrome-mv3 --zip dist/linkedin-animado-chrome-v1.0.0.zip
```

## CLI (PowerShell)

```powershell
cargo run -p linkedin-animado-cli -- avatar "C:\caminho\video.mov" --out "avatar-animado.gif" --fps 16 --size 320
cargo run -p linkedin-animado-cli -- inspect "avatar-animado.gif" --mode avatar
cargo run -p linkedin-animado-cli -- banner-slides "animacao.gif" --out-dir "slides-capa" --count 5 --bg "#000000"
```

## Licença

Desenvolvido por **Isllan Toso**. Licença MIT — [LICENSE](LICENSE). Sem afiliação com LinkedIn Corporation.
