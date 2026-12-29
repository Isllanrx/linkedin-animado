mod hooks;
mod manifest;
mod panel;
mod runtime;
mod ui;

use std::fs;
use std::path::Path;

pub fn write_extension_files(out_dir: &Path) -> Result<(), String> {
    let manifest_body = manifest::manifest_json();
    let files: &[(&str, &str)] = &[
        ("manifest.json", &manifest_body),
        ("scripts/injected.js", hooks::INJECTED_JS),
        ("scripts/content.js", hooks::CONTENT_JS),
        ("scripts/background.js", runtime::BACKGROUND_JS),
        ("sidepanel/wasm-bridge.js", runtime::WASM_BRIDGE_JS),
        ("sidepanel/index.html", ui::INDEX_HTML),
        ("sidepanel/style.css", ui::STYLE_CSS),
        ("sidepanel/app.js", panel::APP_JS),
    ];

    for (rel, content) in files {
        let target = out_dir.join(rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Falha ao criar {}: {e}", parent.display()))?;
        }
        fs::write(&target, content)
            .map_err(|e| format!("Falha ao gravar {}: {e}", target.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::manifest::manifest_json;

    #[test]
    fn manifest_contains_version_and_main_world() {
        let body = manifest_json();
        assert!(body.contains(env!("CARGO_PKG_VERSION")));
        assert!(body.contains("\"world\": \"MAIN\""));
        assert!(body.contains("wasm-unsafe-eval"));
    }
}
