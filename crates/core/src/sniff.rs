#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Gif,
    Png,
    Apng,
    Jpeg,
    Webp,
    Avif,
    Heic,
    Jxl,
    Svg,
    Unknown,
}

impl ImageFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gif => "gif",
            Self::Png => "png",
            Self::Apng => "apng",
            Self::Jpeg => "jpeg",
            Self::Webp => "webp",
            Self::Avif => "avif",
            Self::Heic => "heic",
            Self::Jxl => "jxl",
            Self::Svg => "svg",
            Self::Unknown => "unknown",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Gif => "image/gif",
            Self::Png | Self::Apng => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
            Self::Avif => "image/avif",
            Self::Heic => "image/heic",
            Self::Jxl => "image/jxl",
            Self::Svg => "image/svg+xml",
            Self::Unknown => "application/octet-stream",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageInfo {
    pub format: ImageFormat,
    pub label: String,
    pub mime: &'static str,
    pub width: u32,
    pub height: u32,
    pub frames: u32,
    pub animated: bool,
    pub hdr: bool,
    pub loops_forever: bool,
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u16_be(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset + 2)?;
    Some(u16::from_be_bytes([slice[0], slice[1]]))
}

fn read_u32_be(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn parse_gif(bytes: &[u8]) -> ImageInfo {
    let width = u32::from(read_u16_le(bytes, 6).unwrap_or(0));
    let height = u32::from(read_u16_le(bytes, 8).unwrap_or(0));
    let mut pos = 13usize;
    if let Some(&packed) = bytes.get(10)
        && (packed & 0x80) != 0
    {
        pos += 3usize * (1usize << ((packed & 0x07) + 1));
    }

    let mut frames = 0u32;
    let mut loops_forever = false;

    while pos < bytes.len() {
        let intro = bytes[pos];
        pos += 1;
        match intro {
            0x3b => break,
            0x2c => {
                if pos + 9 > bytes.len() {
                    break;
                }
                frames += 1;
                let lp = bytes[pos + 8];
                pos += 9;
                if (lp & 0x80) != 0 {
                    pos += 3usize * (1usize << ((lp & 0x07) + 1));
                }
                if pos >= bytes.len() {
                    break;
                }
                pos += 1;
                while pos < bytes.len() {
                    let sz = usize::from(bytes[pos]);
                    pos += 1;
                    if sz == 0 {
                        break;
                    }
                    pos = pos.saturating_add(sz);
                }
            }
            0x21 => {
                if pos >= bytes.len() {
                    break;
                }
                let ext = bytes[pos];
                pos += 1;
                if ext == 0xff && pos + 12 <= bytes.len() {
                    let block_len = usize::from(bytes[pos]);
                    if block_len == 11
                        && let Some(app_id) = bytes.get(pos + 1..pos + 12)
                        && (app_id == b"NETSCAPE2.0" || app_id == b"ANIMEXTS1.0")
                        && let Some(sub) = bytes.get(pos + 12..pos + 16)
                        && sub[0] == 3
                        && sub[1] == 1
                        && sub[2] == 0
                        && sub[3] == 0
                    {
                        loops_forever = true;
                    }
                }
                while pos < bytes.len() {
                    let sz = usize::from(bytes[pos]);
                    pos += 1;
                    if sz == 0 {
                        break;
                    }
                    pos = pos.saturating_add(sz);
                }
            }
            _ => break,
        }
    }

    let animated = frames > 1;
    let label = if animated {
        format!("GIF animado ({frames} frames)")
    } else {
        "GIF estático".to_string()
    };

    ImageInfo {
        format: ImageFormat::Gif,
        label,
        mime: ImageFormat::Gif.mime(),
        width,
        height,
        frames,
        animated,
        hdr: false,
        loops_forever,
    }
}

fn parse_png(bytes: &[u8]) -> ImageInfo {
    let mut width = 0u32;
    let mut height = 0u32;
    let mut has_actl = false;
    let mut has_hdr = false;
    let mut frames = 1u32;
    let mut pos = 8usize;

    while pos + 8 <= bytes.len() {
        let len = read_u32_be(bytes, pos).unwrap_or(0) as usize;
        let Some(chunk_type) = bytes.get(pos + 4..pos + 8) else {
            break;
        };
        let data_start = pos + 8;
        match chunk_type {
            b"IHDR" if data_start + 8 <= bytes.len() => {
                width = read_u32_be(bytes, data_start).unwrap_or(0);
                height = read_u32_be(bytes, data_start + 4).unwrap_or(0);
            }
            b"acTL" if data_start + 4 <= bytes.len() => {
                has_actl = true;
                frames = read_u32_be(bytes, data_start).unwrap_or(1);
            }
            b"cICP" | b"iCCP" | b"mDCv" | b"cLLi" => {
                has_hdr = true;
            }
            b"IDAT" | b"IEND" => break,
            _ => {}
        }
        let next = pos.saturating_add(12).saturating_add(len);
        if next <= pos || next > bytes.len() {
            break;
        }
        pos = next;
    }

    if has_actl {
        return ImageInfo {
            format: ImageFormat::Apng,
            label: format!("PNG animado ({frames} frames)"),
            mime: ImageFormat::Apng.mime(),
            width,
            height,
            frames,
            animated: true,
            hdr: has_hdr,
            loops_forever: true,
        };
    }

    ImageInfo {
        format: ImageFormat::Png,
        label: if has_hdr {
            "PNG com perfil HDR / cor".to_string()
        } else {
            "PNG".to_string()
        },
        mime: ImageFormat::Png.mime(),
        width,
        height,
        frames: 1,
        animated: false,
        hdr: has_hdr,
        loops_forever: false,
    }
}

fn parse_jpeg(bytes: &[u8]) -> ImageInfo {
    let mut width = 0u32;
    let mut height = 0u32;
    let mut pos = 2usize;

    while pos + 4 <= bytes.len() {
        if bytes[pos] != 0xff {
            pos += 1;
            continue;
        }
        while pos < bytes.len() && bytes[pos] == 0xff {
            pos += 1;
        }
        if pos >= bytes.len() {
            break;
        }
        let marker = bytes[pos];
        pos += 1;
        if marker == 0xd9 || marker == 0xda {
            break;
        }
        if matches!(marker, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf)
            && pos + 7 <= bytes.len()
        {
            height = u32::from(read_u16_be(bytes, pos + 3).unwrap_or(0));
            width = u32::from(read_u16_be(bytes, pos + 5).unwrap_or(0));
            break;
        }
        let seg_len = usize::from(read_u16_be(bytes, pos).unwrap_or(0));
        if seg_len < 2 {
            break;
        }
        pos = pos.saturating_add(seg_len);
    }

    ImageInfo {
        format: ImageFormat::Jpeg,
        label: "JPEG".to_string(),
        mime: ImageFormat::Jpeg.mime(),
        width,
        height,
        frames: 1,
        animated: false,
        hdr: false,
        loops_forever: false,
    }
}

fn parse_webp(bytes: &[u8]) -> ImageInfo {
    let mut animated = false;
    let mut hdr = false;
    let mut width = 0u32;
    let mut height = 0u32;
    if bytes.get(12..16) == Some(b"VP8X") && bytes.len() >= 30 {
        let flags = bytes[20];
        animated = (flags & 0x02) != 0;
        hdr = (flags & 0x20) != 0;
        width =
            1 + (u32::from(bytes[24]) | (u32::from(bytes[25]) << 8) | (u32::from(bytes[26]) << 16));
        height =
            1 + (u32::from(bytes[27]) | (u32::from(bytes[28]) << 8) | (u32::from(bytes[29]) << 16));
    }
    ImageInfo {
        format: ImageFormat::Webp,
        label: if animated { "WebP animado" } else { "WebP" }.to_string(),
        mime: ImageFormat::Webp.mime(),
        width,
        height,
        frames: if animated { 2 } else { 1 },
        animated,
        hdr,
        loops_forever: animated,
    }
}

fn looks_like_svg(bytes: &[u8]) -> bool {
    let head = &bytes[..bytes.len().min(256)];
    let Ok(text) = std::str::from_utf8(head) else {
        return false;
    };
    let lower = text.trim_start().to_ascii_lowercase();
    lower.starts_with("<svg") || (lower.starts_with("<?xml") && lower.contains("<svg"))
}

fn simple_info(format: ImageFormat, label: &str, animated: bool) -> ImageInfo {
    ImageInfo {
        format,
        label: label.to_string(),
        mime: format.mime(),
        width: 0,
        height: 0,
        frames: u32::from(format != ImageFormat::Unknown),
        animated,
        hdr: false,
        loops_forever: false,
    }
}

pub fn sniff_image(bytes: &[u8]) -> ImageInfo {
    if bytes.len() >= 6 && (bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a")) {
        return parse_gif(bytes);
    }
    if bytes.len() >= 8 && bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        return parse_png(bytes);
    }
    if bytes.len() >= 3 && bytes[0] == 0xff && bytes[1] == 0xd8 && bytes[2] == 0xff {
        return parse_jpeg(bytes);
    }
    if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        return parse_webp(bytes);
    }
    if bytes.len() >= 12 && bytes.get(4..8) == Some(b"ftyp") {
        let brand = &bytes[8..12];
        if brand == b"avif" || brand == b"avis" {
            return simple_info(ImageFormat::Avif, "AVIF", brand == b"avis");
        }
        if matches!(
            brand,
            b"heic" | b"heix" | b"hevc" | b"hevx" | b"mif1" | b"msf1"
        ) {
            return simple_info(ImageFormat::Heic, "HEIC", false);
        }
    }
    if (bytes.len() >= 2 && bytes[0] == 0xff && bytes[1] == 0x0a)
        || (bytes.len() >= 12 && bytes.get(4..8) == Some(b"JXL "))
    {
        return simple_info(ImageFormat::Jxl, "JPEG XL", false);
    }
    if looks_like_svg(bytes) {
        return simple_info(ImageFormat::Svg, "SVG", false);
    }
    simple_info(ImageFormat::Unknown, "Formato desconhecido", false)
}
