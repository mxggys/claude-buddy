//! Updates der Rust-Vorschau und der Fehlerbericht, plattformunabhängig: die Antwort von GitHub lesen,
//! Prüfsummen vergleichen, Base64 für den gespeicherten Schlüssel, Schlüssel aus Texten entfernen.

use serde_json::Value;

/// Repository und Release der Vorschau (die .exe wird bei jedem Build ersetzt)
pub const REPOSITORY: &str = "clavicular-alt/claude-buddy";
pub const RELEASE_TAG: &str = "rust-vorschau";
pub const ASSET: &str = "ClaudeBuddy-Rust-Vorschau.exe";

/// die .exe im Release
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    /// API-Adresse (privates Repository: nur mit Schlüssel)
    pub url: String,
    /// SHA-256 (klein geschrieben), wie GitHub sie zum Upload angibt
    pub digest: Option<String>,
    pub updated: String,
    pub size: u64,
}

/// die Vorschau-.exe aus der Antwort auf `/releases/tags/rust-vorschau`
pub fn preview_asset(json: &str) -> Option<Asset> {
    let v: Value = serde_json::from_str(json).ok()?;
    let a = v.get("assets")?.as_array()?.iter().find(|a| a.get("name").and_then(|n| n.as_str()) == Some(ASSET))?;
    let url = a.get("url")?.as_str()?.to_string();
    if !url.starts_with("https://api.github.com/") || !url.contains("/releases/assets/") {
        return None;
    }
    Some(Asset {
        url,
        digest: a.get("digest").and_then(|d| d.as_str()).and_then(|d| d.strip_prefix("sha256:")).map(str::to_ascii_lowercase),
        updated: a.get("updated_at").and_then(|d| d.as_str()).unwrap_or_default().to_string(),
        size: a.get("size").and_then(|d| d.as_u64()).unwrap_or(0),
    })
}

/// gibt es etwas Neues? (andere Prüfsumme als die laufende .exe)
pub fn differs(asset: &Asset, own_digest: &str) -> bool {
    asset.digest.as_deref().is_some_and(|d| !d.eq_ignore_ascii_case(own_digest))
}

/// `https://host/path` → (host, path)
pub fn split_url(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("https://")?;
    let slash = rest.find('/')?;
    Some((&rest[..slash], &rest[slash..]))
}

/// Schlüssel und ähnliches aus einem Text entfernen (für den Fehlerbericht)
pub fn redact(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    'outer: while !rest.is_empty() {
        for prefix in ["ghp_", "gho_", "ghu_", "ghs_", "github_pat_", "Bearer "] {
            if rest.starts_with(prefix) {
                out.push_str(prefix);
                out.push_str("***");
                let skip =
                    rest[prefix.len()..].find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')).unwrap_or(rest.len() - prefix.len());
                rest = &rest[prefix.len() + skip..];
                continue 'outer;
            }
        }
        let c = rest.chars().next().unwrap_or_default();
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let text = text.trim().trim_end_matches('=');
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for c in text.bytes() {
        let v = B64.iter().position(|&b| b == c)? as u32;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_lesen() {
        let json = r#"{"tag_name":"rust-vorschau","assets":[
            {"name":"other.zip","url":"https://api.github.com/repos/a/b/releases/assets/1"},
            {"name":"ClaudeBuddy-Rust-Vorschau.exe","url":"https://api.github.com/repos/a/b/releases/assets/2",
             "digest":"sha256:ABCDEF","updated_at":"2026-12-22T10:00:00Z","size":1234}]}"#;
        let a = preview_asset(json).unwrap();
        assert_eq!(a.url, "https://api.github.com/repos/a/b/releases/assets/2");
        assert_eq!(a.digest.as_deref(), Some("abcdef"));
        assert_eq!(a.size, 1234);
        assert!(differs(&a, "123456"));
        assert!(!differs(&a, "ABCDEF"));
        // fremde Adresse: nicht nehmen
        assert!(preview_asset(&json.replace("api.github.com/repos/a/b/releases/assets/2", "evil.example/x")).is_none());
        assert!(preview_asset("{}").is_none());
        assert_eq!(split_url("https://api.github.com/repos/x"), Some(("api.github.com", "/repos/x")));
    }

    #[test]
    fn schluessel_entfernen_und_base64() {
        assert_eq!(redact("Fehler: Bearer ghp_abc123 und github_pat_11AA_bb ok"), "Fehler: Bearer *** und github_pat_*** ok");
        assert_eq!(redact("ghp_XYZ."), "ghp_***.");
        assert_eq!(redact("Grüße ✓"), "Grüße ✓");
        for s in ["", "f", "fo", "foo", "foob", "fooba", "foobar"] {
            assert_eq!(base64_decode(&base64_encode(s.as_bytes())).unwrap(), s.as_bytes());
        }
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_decode("Zm9vYg==").unwrap(), b"foob");
        assert!(base64_decode("!!").is_none());
    }
}
