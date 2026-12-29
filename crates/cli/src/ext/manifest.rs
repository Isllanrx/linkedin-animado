pub fn manifest_json() -> String {
    let version = env!("CARGO_PKG_VERSION");
    format!(
        r#"{{
  "manifest_version": 3,
  "name": "LinkedIn Animado",
  "short_name": "LinkedIn Animado",
  "version": "{version}",
  "description": "Use GIF animado na foto de perfil e PNG HDR na capa do LinkedIn com analise binaria local em Rust/WebAssembly.",
  "minimum_chrome_version": "114",
  "permissions": ["storage", "sidePanel", "scripting"],
  "host_permissions": ["*://*.linkedin.com/*"],
  "action": {{
    "default_title": "LinkedIn Animado",
    "default_icon": {{
      "16": "icons/16.png",
      "32": "icons/32.png",
      "48": "icons/48.png",
      "128": "icons/128.png"
    }}
  }},
  "side_panel": {{
    "default_path": "sidepanel/index.html"
  }},
  "background": {{
    "service_worker": "scripts/background.js",
    "type": "module"
  }},
  "content_scripts": [
    {{
      "matches": ["*://*.linkedin.com/*"],
      "all_frames": true,
      "run_at": "document_start",
      "js": ["scripts/content.js"]
    }},
    {{
      "matches": ["*://*.linkedin.com/*"],
      "all_frames": true,
      "run_at": "document_start",
      "world": "MAIN",
      "js": ["scripts/injected.js"]
    }}
  ],
  "content_security_policy": {{
    "extension_pages": "script-src 'self' 'wasm-unsafe-eval'; object-src 'self';"
  }},
  "icons": {{
    "16": "icons/16.png",
    "32": "icons/32.png",
    "48": "icons/48.png",
    "96": "icons/96.png",
    "128": "icons/128.png"
  }}
}}
"#
    )
}
