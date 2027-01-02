//! Updates aus den GitHub-Releases und der Fehlerbericht, plattformunabhängig: die Antwort von GitHub lesen,
//! Prüfsummen vergleichen, Base64 für den gespeicherten Schlüssel, Schlüssel aus Texten entfernen.

use serde_json::Value;

/// Repository; Updates kommen aus dem neuesten Release (`/releases/latest`)
/// der echte Name bei GitHub (`clavicular-alt/claude-buddy` leitet nur weiter, Weiterleitungen mit Schlüssel folgen wir nicht)
pub const REPOSITORY: &str = "mxggys/claude-buddy";
/// Name der .exe im Release: App und Installer in einem, z. B. `Claude-Desktop-Buddy-Setup-2.0.0.exe`
pub const SETUP_PREFIX: &str = "Claude-Desktop-Buddy-Setup-";

/// ist das der Name der Installer-.exe?
pub fn is_setup_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with(&SETUP_PREFIX.to_ascii_lowercase()) && lower.ends_with(".exe")
}

/// die .exe im Release
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    /// API-Adresse (privates Repository: nur mit Schlüssel)
    pub url: String,
    /// SHA-256 (klein geschrieben), wie GitHub sie zum Upload angibt
    pub digest: Option<String>,
    pub updated: String,
    pub size: u64,
    /// Version ohne „v“, z. B. „2.0.14“
    pub version: String,
    /// was neu ist: die Stichpunkte aus dem Release-Text (höchstens vier)
    pub notes: Vec<String>,
}

/// Stichpunkte aus dem Release-Text (bis zur ersten Trennlinie „---“), gekürzt
pub fn release_notes(body: &str) -> Vec<String> {
    body.lines()
        .take_while(|l| l.trim() != "---")
        .filter_map(|l| l.trim().strip_prefix("- "))
        .map(|l| {
            let l = l.replace("**", "").replace('`', "");
            if l.chars().count() > 90 { format!("{} …", l.chars().take(88).collect::<String>().trim_end()) } else { l }
        })
        .take(4)
        .collect()
}

/// Release der Rust-Fassung? (`v2.0.0` und neuer; `v1.…` sind Electron-Installer)
pub fn is_rust_release(json: &str) -> bool {
    let Ok(v) = serde_json::from_str::<Value>(json) else { return false };
    let tag = v.get("tag_name").and_then(|t| t.as_str()).unwrap_or("");
    tag.trim_start_matches('v').split('.').next().and_then(|m| m.parse::<u32>().ok()).is_some_and(|m| m >= 2)
}

/// die Installer-.exe aus der Antwort auf `/releases/latest` (nur Rust-Releases)
pub fn release_asset(json: &str) -> Option<Asset> {
    if !is_rust_release(json) {
        return None;
    }
    let v: Value = serde_json::from_str(json).ok()?;
    let a = v.get("assets")?.as_array()?.iter().find(|a| a.get("name").and_then(|n| n.as_str()).is_some_and(is_setup_name))?;
    let url = a.get("url")?.as_str()?.to_string();
    if !url.starts_with("https://api.github.com/") || !url.contains("/releases/assets/") {
        return None;
    }
    Some(Asset {
        url,
        digest: a.get("digest").and_then(|d| d.as_str()).and_then(|d| d.strip_prefix("sha256:")).map(str::to_ascii_lowercase),
        updated: a.get("updated_at").and_then(|d| d.as_str()).unwrap_or_default().to_string(),
        size: a.get("size").and_then(|d| d.as_u64()).unwrap_or(0),
        version: v.get("tag_name").and_then(|t| t.as_str()).unwrap_or("").trim_start_matches('v').to_string(),
        notes: release_notes(v.get("body").and_then(|b| b.as_str()).unwrap_or("")),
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
        let json = r#"{"tag_name":"v2.0.0","assets":[
            {"name":"latest.yml","url":"https://api.github.com/repos/a/b/releases/assets/1"},
            {"name":"Claude-Desktop-Buddy-Setup-2.0.0.exe","url":"https://api.github.com/repos/a/b/releases/assets/2",
             "digest":"sha256:ABCDEF","updated_at":"2026-12-22T10:00:00Z","size":1234}]}"#;
        let a = release_asset(json).unwrap();
        assert_eq!(a.url, "https://api.github.com/repos/a/b/releases/assets/2");
        assert_eq!(a.digest.as_deref(), Some("abcdef"));
        assert_eq!(a.size, 1234);
        assert_eq!(a.version, "2.0.0");
        let notes = release_notes("- Neu: **Wetter**\n- Zweites\ntext\n\n---\n- Installieren");
        assert_eq!(notes, vec!["Neu: Wetter".to_string(), "Zweites".to_string()]);
        assert!(differs(&a, "123456"));
        assert!(!differs(&a, "ABCDEF"));
        // fremde Adresse: nicht nehmen
        assert!(release_asset(&json.replace("api.github.com/repos/a/b/releases/assets/2", "evil.example/x")).is_none());
        assert!(release_asset("{}").is_none());
        assert!(is_setup_name("claude-desktop-buddy-setup-2.0.1.EXE") && !is_setup_name("ClaudeBuddy.exe"));
        // Electron-Release und das alte Vorschau-Release: nicht nehmen
        let electron = json.replace("v2.0.0", "v1.71.0");
        assert!(!is_rust_release(&electron) && release_asset(&electron).is_none());
        let preview = r#"{"tag_name":"rust-vorschau","assets":[
            {"name":"Claude-Desktop-Buddy-Setup-Vorschau.exe","url":"https://api.github.com/repos/a/b/releases/assets/3"},
            {"name":"ClaudeBuddy-Rust-Vorschau.exe","url":"https://api.github.com/repos/a/b/releases/assets/4","digest":"sha256:aa"}]}"#;
        assert!(release_asset(preview).is_none());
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
