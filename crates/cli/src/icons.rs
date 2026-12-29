use std::fs;
use std::path::Path;

use crate::crc::crc32;

fn adler32(data: &[u8]) -> u32 {
    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &b in data {
        s1 = (s1 + u32::from(b)) % 65_521;
        s2 = (s2 + s1) % 65_521;
    }
    (s2 << 16) | s1
}

fn zlib_store(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() + (raw.len() / 65_535 + 1) * 5 + 6);
    out.extend_from_slice(&[0x78, 0x01]);
    let mut offset = 0usize;
    while offset < raw.len() {
        let end = (offset + 65_535).min(raw.len());
        let is_final = u8::from(end == raw.len());
        let len = (end - offset) as u16;
        out.push(is_final);
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(&raw[offset..end]);
        offset = end;
    }
    out.extend_from_slice(&adler32(raw).to_be_bytes());
    out
}

fn push_chunk(png: &mut Vec<u8>, tag: &[u8; 4], payload: &[u8]) {
    png.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    let start = png.len();
    png.extend_from_slice(tag);
    png.extend_from_slice(payload);
    png.extend_from_slice(&crc32(&png[start..]).to_be_bytes());
}

fn encode_rgba_png(size: u32, rgba: &[u8]) -> Vec<u8> {
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&size.to_be_bytes());
    ihdr.extend_from_slice(&size.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    push_chunk(&mut png, b"IHDR", &ihdr);

    let row_len = (size as usize) * 4;
    let mut raw = Vec::with_capacity((row_len + 1) * (size as usize));
    for y in 0..(size as usize) {
        raw.push(0);
        raw.extend_from_slice(&rgba[y * row_len..(y + 1) * row_len]);
    }
    push_chunk(&mut png, b"IDAT", &zlib_store(&raw));
    push_chunk(&mut png, b"IEND", &[]);
    png
}

fn sample_pixel(u: f32, v: f32) -> [f32; 4] {
    let x = u * 2.0 - 1.0;
    let y = v * 2.0 - 1.0;
    let squircle = x.abs().powf(4.2) + y.abs().powf(4.2);
    if squircle > 0.92 {
        return [0.0, 0.0, 0.0, 0.0];
    }
    let t = (u * 0.65 + v * 0.35).clamp(0.0, 1.0);
    let mut r = 10.0 * (1.0 - t) + 14.0 * t;
    let mut g = 102.0 * (1.0 - t) + 165.0 * t;
    let mut b = 194.0 * (1.0 - t) + 233.0 * t;

    let dist = (x * x + y * y).sqrt();
    let in_ring = (dist - 0.54).abs() < 0.075;
    let in_play = (-0.18..=0.30).contains(&x) && y.abs() <= (0.30 - x) * 0.64;
    if in_ring || in_play {
        r = 255.0;
        g = 255.0;
        b = 255.0;
    }

    let alpha = if squircle > 0.84 {
        ((0.92 - squircle) / 0.08).clamp(0.0, 1.0) * 255.0
    } else {
        255.0
    };
    [r, g, b, alpha]
}

pub fn render_icon(size: u32) -> Vec<u8> {
    let mut rgba = vec![0u8; (size as usize) * (size as usize) * 4];
    let inv = 1.0 / (size as f32);
    for y in 0..size {
        for x in 0..size {
            let mut acc = [0.0f32; 4];
            for sy in 0..2 {
                for sx in 0..2 {
                    let u = (x as f32 + (sx as f32 + 0.5) * 0.5) * inv;
                    let v = (y as f32 + (sy as f32 + 0.5) * 0.5) * inv;
                    let s = sample_pixel(u, v);
                    for c in 0..4 {
                        acc[c] += s[c];
                    }
                }
            }
            let idx = ((y * size + x) as usize) * 4;
            for c in 0..4 {
                rgba[idx + c] = (acc[c] * 0.25).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    encode_rgba_png(size, &rgba)
}

pub fn generate_all_icons(icons_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(icons_dir).map_err(|e| format!("Falha ao criar pasta de icones: {e}"))?;
    for size in [16u32, 32, 48, 96, 128] {
        let path = icons_dir.join(format!("{size}.png"));
        fs::write(&path, render_icon(size))
            .map_err(|e| format!("Falha ao salvar {}: {e}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::render_icon;
    use linkedin_animado_core::{ImageFormat, sniff_image};

    #[test]
    fn generates_valid_png_icon() {
        let bytes = render_icon(48);
        let info = sniff_image(&bytes);
        assert_eq!(info.format, ImageFormat::Png);
        assert_eq!((info.width, info.height), (48, 48));
    }
}
