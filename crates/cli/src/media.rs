use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct AvatarConfig {
    pub input: PathBuf,
    pub output: PathBuf,
    pub fps: u32,
    pub size: u32,
    pub start_secs: Option<f64>,
    pub end_secs: Option<f64>,
    pub crop_y: f64,
    pub boomerang: bool,
}

fn probe_duration(path: &Path) -> Result<f64, String> {
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=nw=1:nk=1",
        ])
        .arg(path)
        .output()
        .map_err(|e| format!("Falha ao executar ffprobe: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "ffprobe falhou: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|d| d.is_finite() && *d > 0.0)
        .ok_or_else(|| "Nao foi possivel determinar a duracao da midia.".to_string())
}

fn run_ffmpeg(args: &[String]) -> Result<(), String> {
    let output = Command::new("ffmpeg")
        .args(args)
        .output()
        .map_err(|e| format!("Falha ao executar ffmpeg: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "ffmpeg falhou: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(())
}

pub fn generate_avatar_gif(cfg: &AvatarConfig) -> Result<u64, String> {
    if !cfg.input.is_file() {
        return Err(format!("Arquivo nao encontrado: {}", cfg.input.display()));
    }
    if cfg.fps == 0 || cfg.fps > 30 {
        return Err("FPS deve estar entre 1 e 30.".to_string());
    }
    if !(64..=800).contains(&cfg.size) {
        return Err("Tamanho deve estar entre 64 e 800 pixels.".to_string());
    }
    if !(0.0..=1.0).contains(&cfg.crop_y) {
        return Err("--crop-y deve estar entre 0.0 e 1.0.".to_string());
    }

    let duration = probe_duration(&cfg.input)?;
    let start = cfg.start_secs.unwrap_or(0.0).clamp(0.0, duration);
    let end = cfg.end_secs.unwrap_or(duration.min(2.5)).min(duration);
    if end <= start + 0.05 {
        return Err(format!(
            "Intervalo invalido ({start:.2}s..{end:.2}s) para duracao total {duration:.2}s."
        ));
    }
    if let Some(parent) = cfg.output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("Erro ao criar diretorio: {e}"))?;
    }

    let palette_path = std::env::temp_dir().join(format!("la-pal-{}.png", std::process::id()));
    let base_filter = format!(
        "trim=start={start:.3}:end={end:.3},setpts=PTS-STARTPTS,fps={},crop=min(iw\\,ih):min(iw\\,ih):0:(ih-iw)*{:.3},scale={}:{}:flags=lanczos",
        cfg.fps, cfg.crop_y, cfg.size, cfg.size
    );
    let fwd_frames = ((end - start) * f64::from(cfg.fps)).round().max(3.0) as u32;
    let chain = if cfg.boomerang {
        format!(
            "[0:v]{base_filter},split[fwd][tmp];[tmp]reverse,trim=start_frame=1:end_frame={},setpts=PTS-STARTPTS[rev];[fwd][rev]concat=n=2:v=1:a=0",
            fwd_frames.saturating_sub(1)
        )
    } else {
        format!("[0:v]{base_filter}")
    };

    let pal_filter = format!("{chain},palettegen=max_colors=192:stats_mode=diff");
    let use_filter =
        format!("{chain}[v];[v][1:v]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle");

    let in_str = cfg.input.to_string_lossy().into_owned();
    let pal_str = palette_path.to_string_lossy().into_owned();
    let out_str = cfg.output.to_string_lossy().into_owned();

    run_ffmpeg(&[
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-i".into(),
        in_str.clone(),
        "-filter_complex".into(),
        pal_filter,
        pal_str.clone(),
    ])?;

    let second = run_ffmpeg(&[
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-i".into(),
        in_str,
        "-i".into(),
        pal_str,
        "-filter_complex".into(),
        use_filter,
        "-loop".into(),
        "0".into(),
        out_str,
    ]);
    let _ = fs::remove_file(&palette_path);
    second?;

    fs::metadata(&cfg.output)
        .map(|m| m.len())
        .map_err(|e| format!("Falha ao ler saida: {e}"))
}

pub fn generate_banner_slides(
    input: &Path,
    out_dir: &Path,
    count: usize,
    bg_hex: &str,
) -> Result<Vec<PathBuf>, String> {
    if !input.is_file() {
        return Err(format!("Arquivo nao encontrado: {}", input.display()));
    }
    if !(1..=5).contains(&count) {
        return Err("O LinkedIn Slideshow suporta entre 1 e 5 slides.".to_string());
    }
    let valid_hex = bg_hex.len() == 7
        && bg_hex.starts_with('#')
        && bg_hex[1..].bytes().all(|b| b.is_ascii_hexdigit());
    if !valid_hex {
        return Err("Cor de fundo invalida; use formato #RRGGBB.".to_string());
    }

    let duration = probe_duration(input)?;
    fs::create_dir_all(out_dir).map_err(|e| format!("Erro ao criar diretorio: {e}"))?;

    let mut generated = Vec::with_capacity(count);
    for idx in 0..count {
        let ts = if count == 1 {
            0.0
        } else {
            (duration * 0.92) * (idx as f64 / (count - 1) as f64)
        };
        let out_file = out_dir.join(format!("slide-{}.png", idx + 1));
        let vf = format!(
            "scale=396:396:force_original_aspect_ratio=decrease,pad=1584:396:(ow-iw)/2:(oh-ih)/2:color={bg_hex}"
        );
        run_ffmpeg(&[
            "-y".into(),
            "-v".into(),
            "error".into(),
            "-ss".into(),
            format!("{ts:.3}"),
            "-i".into(),
            input.to_string_lossy().into_owned(),
            "-vf".into(),
            vf,
            "-frames:v".into(),
            "1".into(),
            out_file.to_string_lossy().into_owned(),
        ])?;
        if out_file.is_file() {
            generated.push(out_file);
        }
    }
    if generated.is_empty() {
        return Err("Nenhum slide foi gerado.".to_string());
    }
    Ok(generated)
}
