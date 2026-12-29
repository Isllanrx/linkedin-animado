<p align="center">
  <img src="docs/icon.png" alt="LinkedIn Animado" width="96" />
</p>

<h1 align="center">LinkedIn Animado</h1>

<p align="center">
  Chrome extension and CLI to upload an <strong>animated GIF profile photo</strong> or an <strong>HDR PNG banner</strong> to LinkedIn.
</p>

<p align="center">
  <a href="https://github.com/Isllanrx/linkedin-animado/actions/workflows/ci.yml"><img src="https://github.com/Isllanrx/linkedin-animado/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/Isllanrx/linkedin-animado/releases"><img src="https://img.shields.io/github/v/release/Isllanrx/linkedin-animado?color=0a66c2" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Chrome-Manifest%20V3-0ea5e9" alt="Chrome Manifest V3" />
  <img src="https://img.shields.io/badge/purpose-educational-15803d" alt="Educational project" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License" /></a>
</p>

<p align="center">
  <img src="docs/preview-extensao.png" alt="LinkedIn Animado Chrome extension side panel" width="380" />
</p>

> **Educational project** built by **Isllan Toso** to explore browser upload pipelines, binary image parsing in WebAssembly, and server-side media transcoding behavior. Not affiliated with LinkedIn Corporation. Use at your own risk.

## The story behind it

Trying to set an animated profile picture on LinkedIn uncovers an interesting quirk: LinkedIn's backend **actually keeps GIF animation** on profile photos, but the web app strips it before the file ever leaves your browser.

When you pick an image in LinkedIn's crop dialog, the browser draws it onto a `<canvas>` and uploads a flat, static file in the `PUT` request. The server never gets to see the original GIF.

Testing every target and format also shows where the server draws the line:

| Surface | Uploaded format | What survives on LinkedIn |
| --- | --- | --- |
| **Profile photo** | Animated GIF | Stays animated (best at `320x320` or `400x400`, under 3.5 MB) |
| **Profile photo** | HDR PNG (`cICP`/`iCCP`) | Keeps HDR color profile |
| **Profile banner** | HDR PNG (`cICP`/`iCCP`) | Keeps HDR profile inside the served JPEG (`1400x350`) |
| **Profile banner** | GIF or APNG | Always flattened into a static JPEG on the server |

## How it solves the problem

Everything runs locally on your machine with no external servers or tracking:

1. **Chrome extension (Manifest V3):** reads the raw file bytes locally, tells you upfront what will survive LinkedIn's transcoder, and swaps the body of the display `PUT` request during your normal upload. Auth, validation, and saving stay untouched.
2. **Media CLI:** turns short clips or iPhone Live Photos (`.mov`) into **seamless boomerang GIFs** (forward and reverse without frame jumps or pauses, sized for LinkedIn avatars), and can extract up to 5 `1584x396` slides for LinkedIn Premium Business banner slideshows.

## Install the extension

1. Download and unzip `linkedin-animado-chrome-v1.0.0.zip` from **Releases**.
2. Open `chrome://extensions`, turn on **Developer mode**, and click **Load unpacked** pointing to the unzipped folder.
3. Open your LinkedIn profile and click the **LinkedIn Animado** toolbar icon.
4. Drop your GIF (for avatar) or HDR PNG (for avatar or banner). Once the status turns **Armado**, update your photo on LinkedIn as usual, ignore the static preview, and hit **Save**.

## Prepare a seamless looping GIF (PowerShell)

Requires `ffmpeg` in your `PATH`:

```powershell
cargo run -p linkedin-animado-cli -- avatar "C:\path\to\clip.mov" --out "avatar.gif" --fps 16 --size 320
```

Other handy commands:

```powershell
cargo run -p linkedin-animado-cli -- inspect "avatar.gif" --mode avatar
cargo run -p linkedin-animado-cli -- banner-slides "animation.gif" --out-dir "banner-slides" --count 5 --bg "#000000"
```

## Build from source (PowerShell)

```powershell
rustup target add wasm32-unknown-unknown
cargo nextest run --workspace
cargo run -p linkedin-animado-cli -- pack-ext --out dist/chrome-mv3 --zip dist/linkedin-animado-chrome-v1.0.0.zip
```

## Privacy and license

All file inspection and upload swapping happen strictly inside your browser. No files, cookies, or session tokens are ever collected or sent anywhere else.

Built by **Isllan Toso** under the MIT License ([LICENSE](LICENSE)).
