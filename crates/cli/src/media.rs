use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct AvatarConfig {
    pub input: PathBuf,
    pub output: PathBuf,
    pub fps: u32,
    pub size: u32,
    pub start_secs: f64,
    pub end_secs: f64,
    pub boomerang: bool,
}

fn run_ffmpeg(args: &[String]) -> Result<(), String> {
    let output = Command::new("ffmpeg")
        .args(args)
        .output()
        .map_err(|e| format!("Falha ao executar ffmpeg (verifique se esta no PATH): {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!("ffmpeg retornou erro: {}", err.trim()));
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
    if cfg.size < 64 || cfg.size > 800 {
        return Err("Tamanho deve estar entre 64 e 800 pixels.".to_string());
    }
    if cfg.end_secs <= cfg.start_secs {
        return Err("--end deve ser maior que --start.".to_string());
    }
    if let Some(parent) = cfg.output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("Erro ao criar diretorio: {e}"))?;
    }

    let palette_path = std::env::temp_dir().join(format!("la-pal-{}.png", std::process::id()));
    let base_filter = format!(
        "trim=start={:.3}:end={:.3},setpts=PTS-STARTPTS,fps={},crop=min(iw\\,ih):min(iw\\,ih):0:(ih-iw)*0.58,scale={}:{}:flags=lanczos",
        cfg.start_secs, cfg.end_secs, cfg.fps, cfg.size, cfg.size
    );
    let total_fwd_frames = ((cfg.end_secs - cfg.start_secs) * f64::from(cfg.fps))
        .round()
        .max(3.0) as u32;
    let chain = if cfg.boomerang {
        format!(
            "[0:v]{base_filter},split[fwd][tmp];[tmp]reverse,trim=start_frame=1:end_frame={},setpts=PTS-STARTPTS[rev];[fwd][rev]concat=n=2:v=1:a=0",
            total_fwd_frames.saturating_sub(1)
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

    let meta = fs::metadata(&cfg.output).map_err(|e| format!("Falha ao ler saida: {e}"))?;
    Ok(meta.len())
}

pub fn generate_banner_slides(
    input: &Path,
    out_dir: &Path,
    count: usize,
) -> Result<Vec<PathBuf>, String> {
    if !input.is_file() {
        return Err(format!("Arquivo nao encontrado: {}", input.display()));
    }
    if !(1..=5).contains(&count) {
        return Err("O LinkedIn Slideshow suporta entre 1 e 5 slides.".to_string());
    }
    fs::create_dir_all(out_dir).map_err(|e| format!("Erro ao criar diretorio: {e}"))?;

    let pattern = out_dir.join("slide-%d.png");
    let vf = format!(
        "fps={}/3,scale=396:396:force_original_aspect_ratio=decrease,pad=1584:396:(ow-iw)/2:(oh-ih)/2:color=#232323",
        count
    );
    run_ffmpeg(&[
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-i".into(),
        input.to_string_lossy().into_owned(),
        "-vf".into(),
        vf,
        "-frames:v".into(),
        count.to_string(),
        pattern.to_string_lossy().into_owned(),
    ])?;

    let mut generated = Vec::new();
    for idx in 1..=count {
        let candidate = out_dir.join(format!("slide-{idx}.png"));
        if candidate.is_file() {
            generated.push(candidate);
        }
    }
    if generated.is_empty() {
        return Err("Nenhum slide foi gerado pelo ffmpeg.".to_string());
    }
    Ok(generated)
}
