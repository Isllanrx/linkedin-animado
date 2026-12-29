use crate::sniff::{ImageFormat, ImageInfo, sniff_image};

pub const WARN_FILE_BYTES: usize = 3_500_000;
pub const HARD_MAX_FILE_BYTES: usize = 10 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetMode {
    Avatar,
    Banner,
}

impl TargetMode {
    pub fn from_code(code: u32) -> Self {
        match code {
            1 => Self::Banner,
            _ => Self::Avatar,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Avatar => "avatar",
            Self::Banner => "banner",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Ok,
    Warn,
    Bad,
}

impl Tone {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Bad => "bad",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckItem {
    pub tone: Tone,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectionReport {
    pub info: ImageInfo,
    pub bytes: usize,
    pub mode: TargetMode,
    pub blocked: bool,
    pub checks: Vec<CheckItem>,
}

pub fn inspect_bytes(bytes: &[u8], mode: TargetMode) -> InspectionReport {
    let info = sniff_image(bytes);
    let mut checks = Vec::new();

    match info.format {
        ImageFormat::Gif => {
            if !info.animated {
                checks.push(CheckItem {
                    tone: Tone::Warn,
                    text: "Apenas 1 frame detectado; este GIF não possui animação.".to_string(),
                });
            } else if mode == TargetMode::Avatar {
                checks.push(CheckItem {
                    tone: Tone::Ok,
                    text: format!(
                        "Mantém animação na foto de perfil ({} frames).",
                        info.frames
                    ),
                });
                if !info.loops_forever {
                    checks.push(CheckItem {
                        tone: Tone::Warn,
                        text: "Bloco de loop infinito ausente; reexporte com -loop 0 ou via CLI linkedin-animado.".to_string(),
                    });
                }
            } else {
                checks.push(CheckItem {
                    tone: Tone::Warn,
                    text: "Na capa, o servidor do LinkedIn converte GIF em JPEG estático. Use PNG HDR ou Slideshow Premium.".to_string(),
                });
            }
        }
        ImageFormat::Png => {
            if info.hdr {
                checks.push(CheckItem {
                    tone: Tone::Ok,
                    text: "Perfil HDR / cor preservado na foto de perfil e na capa.".to_string(),
                });
            } else {
                checks.push(CheckItem {
                    tone: Tone::Warn,
                    text: "PNG comum sem perfil HDR nem animação.".to_string(),
                });
            }
        }
        ImageFormat::Apng => {
            checks.push(CheckItem {
                tone: Tone::Bad,
                text: "APNG é achatado para 1 frame no servidor. Converta para GIF usando a CLI linkedin-animado.".to_string(),
            });
        }
        ImageFormat::Jpeg => {
            checks.push(CheckItem {
                tone: Tone::Warn,
                text: "JPEG estático não precisa de substituição; envie normalmente no LinkedIn."
                    .to_string(),
            });
        }
        ImageFormat::Webp
        | ImageFormat::Avif
        | ImageFormat::Heic
        | ImageFormat::Jxl
        | ImageFormat::Svg => {
            checks.push(CheckItem {
                tone: Tone::Bad,
                text: format!(
                    "LinkedIn rejeita {}. Use GIF animado ou PNG HDR.",
                    info.label
                ),
            });
        }
        ImageFormat::Unknown => {
            checks.push(CheckItem {
                tone: Tone::Bad,
                text: "Arquivo não reconhecido. Selecione um GIF animado ou PNG HDR.".to_string(),
            });
        }
    }

    if bytes.len() > HARD_MAX_FILE_BYTES {
        checks.push(CheckItem {
            tone: Tone::Bad,
            text: format!(
                "{:.1} MB excede o limite de 10 MB.",
                bytes.len() as f64 / 1_048_576.0
            ),
        });
    } else if bytes.len() > WARN_FILE_BYTES {
        checks.push(CheckItem {
            tone: Tone::Warn,
            text: format!(
                "{:.2} MB pode sofrer recompressão severa. Prefira abaixo de 3.5 MB.",
                bytes.len() as f64 / 1_048_576.0
            ),
        });
    }

    if info.width > 0 && info.height > 0 {
        let ratio = f64::from(info.width) / f64::from(info.height);
        let matches_ratio = match mode {
            TargetMode::Avatar => (ratio - 1.0).abs() < 0.08,
            TargetMode::Banner => (ratio - 4.0).abs() < 0.35,
        };
        if !matches_ratio {
            checks.push(CheckItem {
                tone: Tone::Warn,
                text: match mode {
                    TargetMode::Avatar => format!(
                        "{}x{}: ideal 1:1 (ex.: 320x320 ou 400x400) para avatar.",
                        info.width, info.height
                    ),
                    TargetMode::Banner => format!(
                        "{}x{}: ideal 4:1 (1584x396) para capa.",
                        info.width, info.height
                    ),
                },
            });
        }
    }

    let blocked = checks.iter().any(|c| c.tone == Tone::Bad);
    InspectionReport {
        info,
        bytes: bytes.len(),
        mode,
        blocked,
        checks,
    }
}
