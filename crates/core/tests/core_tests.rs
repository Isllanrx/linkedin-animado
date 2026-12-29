use linkedin_animado_core::json::report_to_json;
use linkedin_animado_core::{ImageFormat, TargetMode, Tone, inspect_bytes, sniff_image};

fn make_gif_two_frames(with_loop: bool) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"GIF89a");
    out.extend_from_slice(&320u16.to_le_bytes());
    out.extend_from_slice(&320u16.to_le_bytes());
    out.extend_from_slice(&[0x00, 0x00, 0x00]);
    if with_loop {
        out.extend_from_slice(&[0x21, 0xff, 0x0b]);
        out.extend_from_slice(b"NETSCAPE2.0");
        out.extend_from_slice(&[0x03, 0x01, 0x00, 0x00, 0x00]);
    }
    for _ in 0..2 {
        out.push(0x2c);
        out.extend_from_slice(&[0, 0, 0, 0, 1, 0, 1, 0, 0, 0x02, 0x02, 0x4c, 0x01, 0x00]);
    }
    out.push(0x3b);
    out
}

fn make_png(width: u32, height: u32, extra_chunk: Option<&[u8; 4]>) -> Vec<u8> {
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    out.extend_from_slice(&13u32.to_be_bytes());
    out.extend_from_slice(b"IHDR");
    out.extend_from_slice(&width.to_be_bytes());
    out.extend_from_slice(&height.to_be_bytes());
    out.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
    if let Some(tag) = extra_chunk {
        out.extend_from_slice(&4u32.to_be_bytes());
        out.extend_from_slice(tag);
        out.extend_from_slice(&2u32.to_be_bytes());
        out.extend_from_slice(&0u32.to_be_bytes());
    }
    out.extend_from_slice(&0u32.to_be_bytes());
    out.extend_from_slice(b"IEND");
    out.extend_from_slice(&0u32.to_be_bytes());
    out
}

#[test]
fn detects_animated_gif_with_infinite_loop() {
    let bytes = make_gif_two_frames(true);
    let info = sniff_image(&bytes);
    assert_eq!(info.format, ImageFormat::Gif);
    assert_eq!((info.width, info.height, info.frames), (320, 320, 2));
    assert!(info.animated);
    assert!(info.loops_forever);

    let report = inspect_bytes(&bytes, TargetMode::Avatar);
    assert!(!report.blocked);
    assert!(report.checks.iter().any(|c| c.tone == Tone::Ok));

    let json = report_to_json(&report);
    assert!(json.contains("\"format\":\"gif\""));
    assert!(json.contains("\"loopsForever\":true"));
}

#[test]
fn warns_when_gif_has_no_infinite_loop() {
    let bytes = make_gif_two_frames(false);
    let report = inspect_bytes(&bytes, TargetMode::Avatar);
    assert!(!report.blocked);
    assert!(
        report
            .checks
            .iter()
            .any(|c| c.tone == Tone::Warn && c.text.contains("loop infinito"))
    );
}

#[test]
fn detects_hdr_png_and_blocks_apng() {
    let hdr = make_png(1584, 396, Some(b"cICP"));
    let report = inspect_bytes(&hdr, TargetMode::Banner);
    assert_eq!(report.info.format, ImageFormat::Png);
    assert!(report.info.hdr);
    assert!(!report.blocked);
    assert!(report.checks.iter().all(|c| c.tone == Tone::Ok));

    let apng = make_png(400, 400, Some(b"acTL"));
    let apng_report = inspect_bytes(&apng, TargetMode::Avatar);
    assert_eq!(apng_report.info.format, ImageFormat::Apng);
    assert!(apng_report.blocked);
}

#[test]
fn rejects_unsupported_formats_and_banner_gif_warning() {
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>";
    let svg_report = inspect_bytes(svg, TargetMode::Avatar);
    assert_eq!(svg_report.info.format, ImageFormat::Svg);
    assert!(svg_report.blocked);

    let gif = make_gif_two_frames(true);
    let banner_report = inspect_bytes(&gif, TargetMode::Banner);
    assert!(!banner_report.blocked);
    assert!(
        banner_report
            .checks
            .iter()
            .any(|c| c.tone == Tone::Warn && c.text.contains("JPEG estático"))
    );
}
