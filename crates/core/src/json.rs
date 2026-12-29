use crate::rules::InspectionReport;

fn escape_json(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn report_to_json(r: &InspectionReport) -> String {
    let mut checks_json = String::from("[");
    for (idx, item) in r.checks.iter().enumerate() {
        if idx > 0 {
            checks_json.push(',');
        }
        checks_json.push_str(&format!(
            "{{\"tone\":\"{}\",\"text\":\"{}\"}}",
            item.tone.as_str(),
            escape_json(&item.text)
        ));
    }
    checks_json.push(']');

    format!(
        "{{\"format\":\"{}\",\"label\":\"{}\",\"mime\":\"{}\",\"width\":{},\"height\":{},\"frames\":{},\"animated\":{},\"hdr\":{},\"loopsForever\":{},\"bytes\":{},\"mode\":\"{}\",\"blocked\":{},\"checks\":{}}}",
        r.info.format.as_str(),
        escape_json(&r.info.label),
        r.info.mime,
        r.info.width,
        r.info.height,
        r.info.frames,
        r.info.animated,
        r.info.hdr,
        r.info.loops_forever,
        r.bytes,
        r.mode.as_str(),
        r.blocked,
        checks_json
    )
}
