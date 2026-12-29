#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndpointKind {
    Validate,
    Put,
    Save,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadTarget {
    Avatar,
    Banner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndpointClass {
    pub kind: EndpointKind,
    pub target: UploadTarget,
}

pub fn safe_url(raw: &str) -> String {
    raw.split('?').next().unwrap_or(raw).to_string()
}

pub fn sanitize_mime(raw: &str) -> Option<String> {
    let cleaned = raw
        .trim()
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let (lhs, rhs) = cleaned.split_once('/')?;
    if lhs.is_empty() || rhs.is_empty() {
        return None;
    }
    let valid = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'+' | b'_'))
    };
    if valid(lhs) && valid(rhs) {
        Some(cleaned)
    } else {
        None
    }
}

pub fn redact_header(name: &str, value: &str) -> String {
    let lower = name.to_ascii_lowercase();
    let sensitive = matches!(
        lower.as_str(),
        "authorization"
            | "cookie"
            | "set-cookie"
            | "csrf-token"
            | "x-csrf-token"
            | "x-li-track"
            | "x-restli-token"
            | "x-li-pem-metadata"
    );
    if sensitive {
        "[redacted]".to_string()
    } else {
        value.chars().take(120).collect()
    }
}

pub fn classify_endpoint(raw_url: &str, raw_method: &str) -> Option<EndpointClass> {
    let method = raw_method.trim().to_ascii_uppercase();
    let full = raw_url.to_ascii_lowercase();
    let path = safe_url(raw_url).to_ascii_lowercase();

    if full.contains("validateanduploadprofilephoto") {
        return Some(EndpointClass {
            kind: EndpointKind::Validate,
            target: UploadTarget::Avatar,
        });
    }
    if full.contains("profileimageregister") || full.contains("validateanduploadprofilebackground")
    {
        return Some(EndpointClass {
            kind: EndpointKind::Validate,
            target: UploadTarget::Banner,
        });
    }
    if full.contains("saveprofilepicture") {
        return Some(EndpointClass {
            kind: EndpointKind::Save,
            target: UploadTarget::Avatar,
        });
    }
    if full.contains("saveprofilebackgroundimage") {
        return Some(EndpointClass {
            kind: EndpointKind::Save,
            target: UploadTarget::Banner,
        });
    }
    if method == "PUT" && path.contains("/profile-uploadedimage/") {
        return Some(EndpointClass {
            kind: EndpointKind::Put,
            target: UploadTarget::Avatar,
        });
    }
    if method == "PUT" && path.contains("/profile-uploadedbackgroundimage/") {
        return Some(EndpointClass {
            kind: EndpointKind::Put,
            target: UploadTarget::Banner,
        });
    }
    None
}
