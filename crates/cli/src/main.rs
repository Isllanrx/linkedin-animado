mod crc;
mod ext;
mod icons;
mod media;
mod pack;
mod zip;

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use linkedin_animado_core::{TargetMode, inspect_bytes};

fn print_usage() {
    println!("linkedin-animado 1.0.0");
    println!("Uso:");
    println!("  linkedin-animado inspect <arquivo> [--mode avatar|banner]");
    println!(
        "  linkedin-animado avatar <video_ou_gif> --out <saida.gif> [--fps 16] [--size 320] [--start <s>] [--end <s>] [--crop-y 0.5] [--no-boomerang]"
    );
    println!("  linkedin-animado banner-slides <gif> --out-dir <pasta> [--count 5] [--bg #000000]");
    println!(
        "  linkedin-animado pack-ext [--out dist/chrome-mv3] [--zip dist/linkedin-animado-chrome-v1.0.0.zip]"
    );
}

fn flag_value(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

fn run_inspect(args: &[String]) -> Result<(), String> {
    let Some(path) = args.first() else {
        return Err("Informe o caminho do arquivo para inspecionar.".to_string());
    };
    let mode = match flag_value(args, "--mode").as_deref() {
        Some("banner") => TargetMode::Banner,
        _ => TargetMode::Avatar,
    };
    let bytes = fs::read(path).map_err(|e| format!("Falha ao ler {path}: {e}"))?;
    let report = inspect_bytes(&bytes, mode);
    println!("Arquivo: {path}");
    println!(
        "Formato: {} ({}) | {}x{} | {} frames | {:.2} MB | loop infinito: {}",
        report.info.label,
        report.info.mime,
        report.info.width,
        report.info.height,
        report.info.frames,
        report.bytes as f64 / 1_048_576.0,
        if report.info.loops_forever {
            "sim"
        } else {
            "nao"
        }
    );
    for item in &report.checks {
        println!("[{}] {}", item.tone.as_str().to_uppercase(), item.text);
    }
    if report.blocked {
        return Err("Arquivo bloqueado pelas regras de compatibilidade do LinkedIn.".to_string());
    }
    Ok(())
}

fn run_avatar(args: &[String]) -> Result<(), String> {
    let Some(input) = args.first() else {
        return Err("Informe o arquivo de entrada (video, Live Photo .mov ou GIF).".to_string());
    };
    let out = flag_value(args, "--out").unwrap_or_else(|| "avatar-animado.gif".to_string());
    let fps: u32 = flag_value(args, "--fps")
        .and_then(|v| v.parse().ok())
        .unwrap_or(16);
    let size: u32 = flag_value(args, "--size")
        .and_then(|v| v.parse().ok())
        .unwrap_or(320);
    let start_secs: Option<f64> = flag_value(args, "--start").and_then(|v| v.parse().ok());
    let end_secs: Option<f64> = flag_value(args, "--end").and_then(|v| v.parse().ok());
    let crop_y: f64 = flag_value(args, "--crop-y")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.5);
    let boomerang = !has_flag(args, "--no-boomerang");

    let cfg = media::AvatarConfig {
        input: PathBuf::from(input),
        output: PathBuf::from(&out),
        fps,
        size,
        start_secs,
        end_secs,
        crop_y,
        boomerang,
    };
    let size_bytes = media::generate_avatar_gif(&cfg)?;
    println!(
        "Avatar GIF gerado em {} ({:.2} MB, {}x{}, {} fps, boomerang={})",
        out,
        size_bytes as f64 / 1_048_576.0,
        size,
        size,
        fps,
        boomerang
    );
    Ok(())
}

fn run_banner_slides(args: &[String]) -> Result<(), String> {
    let Some(input) = args.first() else {
        return Err("Informe o GIF de entrada para extrair os slides 1584x396.".to_string());
    };
    let out_dir = flag_value(args, "--out-dir").unwrap_or_else(|| "banner-slides".to_string());
    let count: usize = flag_value(args, "--count")
        .and_then(|v| v.parse().ok())
        .unwrap_or(5);
    let bg = flag_value(args, "--bg").unwrap_or_else(|| "#000000".to_string());
    let files =
        media::generate_banner_slides(&PathBuf::from(input), &PathBuf::from(&out_dir), count, &bg)?;
    println!("{} slides 1584x396 gerados em {}:", files.len(), out_dir);
    for file in files {
        println!("  {}", file.display());
    }
    Ok(())
}

fn run_pack(args: &[String]) -> Result<(), String> {
    let out_dir =
        PathBuf::from(flag_value(args, "--out").unwrap_or_else(|| "dist/chrome-mv3".to_string()));
    let zip_path = flag_value(args, "--zip").map(PathBuf::from);
    let result = pack::pack_extension(&out_dir, zip_path.as_deref())?;
    println!("Extensao compilada em {}", result.out_dir.display());
    println!("Modulo WASM: {} bytes", result.wasm_bytes);
    if let Some(zp) = result.zip_path {
        println!("Pacote ZIP: {}", zp.display());
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some((cmd, rest)) = args.split_first() else {
        print_usage();
        return ExitCode::SUCCESS;
    };
    let res = match cmd.as_str() {
        "inspect" => run_inspect(rest),
        "avatar" => run_avatar(rest),
        "banner-slides" => run_banner_slides(rest),
        "pack-ext" => run_pack(rest),
        "help" | "--help" | "-h" => {
            print_usage();
            Ok(())
        }
        other => Err(format!("Subcomando desconhecido: {other}")),
    };
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("Erro: {msg}");
            ExitCode::FAILURE
        }
    }
}
