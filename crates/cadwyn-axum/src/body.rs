//! Helpers for deciding whether to buffer a body and for parsing/rebuilding query strings.

use std::collections::HashMap;

use http::{HeaderMap, Uri};

use crate::config::CadwynConfig;

/// Return `true` if the body should be passed through without JSON migration.
///
/// Skips when content-type is non-JSON, when streaming, or when content-length exceeds
/// [`CadwynConfig::max_buffer_bytes`].
pub fn should_skip_body(headers: &HeaderMap, config: &CadwynConfig) -> bool {
    if let Some(ct) = headers.get(http::header::CONTENT_TYPE).and_then(|v| v.to_str().ok()) {
        let ct_lower = ct.to_ascii_lowercase();
        if ct_lower.starts_with("text/event-stream") || ct_lower.starts_with("application/octet-stream") {
            return true;
        }
        let looks_json = ct_lower.contains("json");
        if !looks_json && !config.migrate_non_json {
            return true;
        }
    }
    if let Some(cl) = headers
        .get(http::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<usize>().ok())
    {
        if cl > config.max_buffer_bytes {
            return true;
        }
    }
    false
}

/// Parse a URL-encoded query string into a `HashMap`. Repeated keys keep the last value.
pub fn parse_query(query: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in query.split('&').filter(|s| !s.is_empty()) {
        let mut it = pair.splitn(2, '=');
        let k = decode_percent(it.next().unwrap_or(""));
        let v = decode_percent(it.next().unwrap_or(""));
        map.insert(k, v);
    }
    map
}

/// Rebuild a URI with a new query map. Returns `None` if rebuilding fails.
pub fn rebuild_uri(uri: &Uri, query: &HashMap<String, String>) -> Option<Uri> {
    let path = uri.path();
    let mut builder = Uri::builder();
    if let Some(scheme) = uri.scheme() {
        builder = builder.scheme(scheme.clone());
    }
    if let Some(authority) = uri.authority() {
        builder = builder.authority(authority.clone());
    }
    let path_and_query = if query.is_empty() {
        path.to_owned()
    } else {
        let qs: Vec<String> =
            query.iter().map(|(k, v)| format!("{}={}", encode_percent(k), encode_percent(v))).collect();
        format!("{path}?{}", qs.join("&"))
    };
    builder.path_and_query(path_and_query).build().ok()
}

fn decode_percent(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hi = (bytes[i + 1] as char).to_digit(16);
                let lo = (bytes[i + 2] as char).to_digit(16);
                if let (Some(h), Some(l)) = (hi, lo) {
                    out.push((h * 16 + l) as u8);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn encode_percent(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_simple_query() {
        let q = parse_query("a=1&b=hello+world&c=%2F");
        assert_eq!(q.get("a"), Some(&"1".to_string()));
        assert_eq!(q.get("b"), Some(&"hello world".to_string()));
        assert_eq!(q.get("c"), Some(&"/".to_string()));
    }

    #[test]
    fn skip_octet_stream() {
        let mut h = HeaderMap::new();
        h.insert("content-type", "application/octet-stream".parse().unwrap());
        assert!(should_skip_body(&h, &CadwynConfig::default()));
    }

    #[test]
    fn skip_too_large() {
        let mut h = HeaderMap::new();
        h.insert("content-type", "application/json".parse().unwrap());
        h.insert("content-length", "9999999999".parse().unwrap());
        assert!(should_skip_body(&h, &CadwynConfig::default()));
    }

    #[test]
    fn allow_json() {
        let mut h = HeaderMap::new();
        h.insert("content-type", "application/json".parse().unwrap());
        assert!(!should_skip_body(&h, &CadwynConfig::default()));
    }
}
