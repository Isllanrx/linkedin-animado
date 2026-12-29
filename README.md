<p align="center">
  <img src="docs/icon.png" alt="LinkedIn Animado" width="96" />
</p>

<h1 align="center">LinkedIn Animado</h1>

<p align="center">
  Extensão Chrome e CLI para publicar <strong>GIF animado na foto de perfil</strong> e <strong>PNG HDR na capa</strong> do LinkedIn.
</p>

<p align="center">
  <a href="https://github.com/Isllanrx/linkedin-animado/actions/workflows/ci.yml"><img src="https://github.com/Isllanrx/linkedin-animado/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/Isllanrx/linkedin-animado/releases"><img src="https://img.shields.io/github/v/release/Isllanrx/linkedin-animado?color=0a66c2" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Chrome-Manifest%20V3-0ea5e9" alt="Chrome Manifest V3" />
  <img src="https://img.shields.io/badge/uso-educacional-15803d" alt="Projeto educacional" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="Licença MIT" /></a>
</p>

<p align="center">
  <img src="docs/preview-extensao.png" alt="Interface da extensão LinkedIn Animado" width="380" />
</p>

> **Projeto educacional** desenvolvido por **Isllan Toso** para estudar pipelines de upload no navegador, análise binária de imagens e comportamento de transcoding server-side. Sem afiliação com LinkedIn Corporation; use por sua conta e risco.

## A história por trás do problema

Ao tentar colocar uma foto animada no perfil do LinkedIn, surge uma limitação curiosa: o servidor do LinkedIn **aceita e preserva GIFs animados** na foto de perfil, mas a interface web bloqueia isso antes mesmo do envio.

No navegador, o editor de corte desenha a imagem em um `<canvas>` e exporta um arquivo estático antes de fazer o `PUT` de upload. Ou seja, o servidor nunca chega a receber o GIF original.

Durante os testes práticos também ficou claro como cada endpoint se comporta no servidor:

| Onde | Formato enviado | O que sobrevive no servidor |
| --- | --- | --- |
| **Foto de perfil** | GIF animado | Mantém animação (ideal `320x320` ou `400x400`, abaixo de 3.5 MB) |
| **Foto de perfil** | PNG HDR (`cICP`/`iCCP`) | Preserva perfil HDR |
| **Capa do perfil** | PNG HDR (`cICP`/`iCCP`) | Preserva perfil HDR no JPEG gerado (`1400x350`) |
| **Capa do perfil** | GIF ou APNG | Sempre convertido em JPEG estático no servidor |

## A solução

O **LinkedIn Animado** resolve o fluxo completo em duas frentes locais (sem servidores externos e sem enviar dados para terceiros):

1. **Extensão para Chrome (Manifest V3):** analisa os bytes reais do arquivo antes do envio, informa o que sobrevive no servidor e substitui o corpo do `PUT` de exibição no momento do upload normal do LinkedIn — deixando validação, autenticação e salvamento seguirem o fluxo padrão da conta.
2. **CLI de preparo de mídia:** transforma vídeos curtos ou Live Photos (`.mov`) em **GIFs com efeito boomerang contínuo** (ida e volta sem salto perceptível no loop, na dimensão e peso ideais para o avatar), além de extrair até 5 slides `1584x396` para quem usa o Slideshow oficial do LinkedIn Premium Business na capa.

## Como usar a extensão

1. Baixe e extraia `linkedin-animado-chrome-v1.0.0.zip` na aba **Releases**.
2. Abra `chrome://extensions`, ative o **Modo do desenvolvedor** e clique em **Carregar sem compactação** selecionando a pasta extraída.
3. Abra seu perfil no LinkedIn e clique no ícone **LinkedIn Animado**.
4. Arraste seu GIF (para avatar) ou PNG HDR (para avatar ou capa). Quando o status indicar **Armado**, faça a troca da foto normalmente no LinkedIn, ignore a prévia estática e clique em **Salvar alterações**.

## Preparar seu GIF com loop infinito (PowerShell)

Requer `ffmpeg` no `PATH`:

```powershell
cargo run -p linkedin-animado-cli -- avatar "C:\caminho\video.mov" --out "avatar-animado.gif" --fps 16 --size 320
```

Outros comandos úteis:

```powershell
cargo run -p linkedin-animado-cli -- inspect "avatar-animado.gif" --mode avatar
cargo run -p linkedin-animado-cli -- banner-slides "animacao.gif" --out-dir "slides-capa" --count 5 --bg "#000000"
```

## Compilar a extensão localmente (PowerShell)

```powershell
rustup target add wasm32-unknown-unknown
cargo nextest run --workspace
cargo run -p linkedin-animado-cli -- pack-ext --out dist/chrome-mv3 --zip dist/linkedin-animado-chrome-v1.0.0.zip
```

## Privacidade e licença

Todo processamento acontece localmente na sua máquina e no seu navegador. Nenhum arquivo, cookie ou token é coletado ou enviado a terceiros.

Desenvolvido por **Isllan Toso** sob licença MIT ([LICENSE](LICENSE)).
