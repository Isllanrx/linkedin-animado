use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::icons::generate_all_icons;

pub struct PackResult {
    pub out_dir: PathBuf,
    pub wasm_bytes: u64,
    pub zip_path: Option<PathBuf>,
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("Falha ao criar {}: {e}", dst.display()))?;
    for entry in fs::read_dir(src).map_err(|e| format!("Falha ao ler {}: {e}", src.display()))? {
        let entry = entry.map_err(|e| format!("Erro de leitura em {}: {e}", src.display()))?;
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &target)?;
        } else {
            fs::copy(&path, &target)
                .map_err(|e| format!("Falha ao copiar {}: {e}", path.display()))?;
        }
    }
    Ok(())
}

fn find_workspace_root() -> Result<PathBuf, String> {
    let mut cur = env::current_dir().map_err(|e| format!("Erro ao obter cwd: {e}"))?;
    loop {
        if cur.join("Cargo.toml").is_file() && cur.join("extension").is_dir() {
            return Ok(cur);
        }
        if !cur.pop() {
            return Err(
                "Execute pack-ext a partir da raiz do repositorio linkedin-animado.".to_string(),
            );
        }
    }
}

fn create_zip(src_dir: &Path, zip_path: &Path) -> Result<(), String> {
    if let Some(parent) = zip_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("Erro ao criar pasta do zip: {e}"))?;
    }
    if zip_path.exists() {
        fs::remove_file(zip_path).map_err(|e| format!("Erro ao substituir zip: {e}"))?;
    }
    if cfg!(windows) {
        let script = format!(
            "Compress-Archive -Path '{}' -DestinationPath '{}' -Force",
            src_dir.join("*").display(),
            zip_path.display()
        );
        let status = Command::new("pwsh")
            .args(["-NoProfile", "-Command", &script])
            .status()
            .or_else(|_| {
                Command::new("powershell")
                    .args(["-NoProfile", "-Command", &script])
                    .status()
            })
            .map_err(|e| format!("Falha ao compactar zip no Windows: {e}"))?;
        if !status.success() {
            return Err("Falha ao criar arquivo .zip da extensao.".to_string());
        }
        return Ok(());
    }
    let status = Command::new("zip")
        .current_dir(src_dir)
        .args(["-r", "-q", &zip_path.to_string_lossy(), "."])
        .status()
        .map_err(|e| format!("Falha ao executar zip: {e}"))?;
    if !status.success() {
        return Err("Falha ao criar arquivo .zip da extensao.".to_string());
    }
    Ok(())
}

pub fn pack_extension(out_dir: &Path, zip_path: Option<&Path>) -> Result<PackResult, String> {
    let root = find_workspace_root()?;
    let target_dir = env::var("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| root.join("target"));

    let status = Command::new("cargo")
        .current_dir(&root)
        .args([
            "build",
            "-p",
            "linkedin-animado-wasm",
            "--target",
            "wasm32-unknown-unknown",
            "--release",
        ])
        .status()
        .map_err(|e| format!("Falha ao executar cargo build wasm: {e}"))?;
    if !status.success() {
        return Err("Compilacao do modulo WASM falhou.".to_string());
    }

    let wasm_src = target_dir
        .join("wasm32-unknown-unknown")
        .join("release")
        .join("linkedin_animado_wasm.wasm");
    if !wasm_src.is_file() {
        return Err(format!(
            "Artefato WASM nao encontrado em {}",
            wasm_src.display()
        ));
    }

    let abs_out = if out_dir.is_absolute() {
        out_dir.to_path_buf()
    } else {
        root.join(out_dir)
    };
    if abs_out.exists() {
        fs::remove_dir_all(&abs_out).map_err(|e| format!("Falha ao limpar saida: {e}"))?;
    }
    copy_dir_recursive(&root.join("extension"), &abs_out)?;

    let wasm_dir = abs_out.join("wasm");
    fs::create_dir_all(&wasm_dir).map_err(|e| format!("Falha ao criar pasta wasm: {e}"))?;
    let wasm_dst = wasm_dir.join("linkedin_animado_wasm.wasm");
    fs::copy(&wasm_src, &wasm_dst).map_err(|e| format!("Falha ao copiar WASM: {e}"))?;
    let wasm_bytes = fs::metadata(&wasm_dst)
        .map_err(|e| format!("Erro ao ler tamanho do WASM: {e}"))?
        .len();

    generate_all_icons(&abs_out.join("icons"))?;

    let final_zip = if let Some(zp) = zip_path {
        let abs_zip = if zp.is_absolute() {
            zp.to_path_buf()
        } else {
            root.join(zp)
        };
        create_zip(&abs_out, &abs_zip)?;
        Some(abs_zip)
    } else {
        None
    };

    Ok(PackResult {
        out_dir: abs_out,
        wasm_bytes,
        zip_path: final_zip,
    })
}
