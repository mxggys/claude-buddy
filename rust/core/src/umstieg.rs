//! Umstieg von der Electron-Fassung: wo ihre Daten liegen und wie ihr Update-Schlüssel verpackt ist.
//! Electron (`safeStorage`) verschlüsselt mit AES-256-GCM; der AES-Schlüssel steht DPAPI-geschützt in „Local State“.

use serde_json::Value;

/// Datenordner der Electron-Fassung unter `%APPDATA%`, der älteste vorhandene zuerst (wie `OLD_DATA` in main.js)
pub const ELECTRON_DIRS: [&str; 3] = ["Desktop Ente", "Claude Buddy", "claude-buddy"];
/// Programmnamen der Electron-Fassung (frühere Namen zuerst)
pub const ELECTRON_NAMES: [&str; 3] = ["Desktop Ente", "Claude Buddy", "Claude Desktop Buddy"];
/// Schlüssel in den Einstellungen: Electron und Rust
pub const ELECTRON_TOKEN: &str = "updateTokenEnc";
pub const RUST_TOKEN: &str = "updateSchluesselRust";

/// DPAPI-Blob des AES-Schlüssels aus „Local State“ (`os_crypt.encrypted_key`, Base64 mit Vorsatz „DPAPI“)
pub fn electron_key_blob(local_state: &str) -> Option<Vec<u8>> {
    let v: Value = serde_json::from_str(local_state).ok()?;
    let raw = crate::update::base64_decode(v.get("os_crypt")?.get("encrypted_key")?.as_str()?)?;
    raw.strip_prefix(b"DPAPI").map(<[u8]>::to_vec)
}

/// verschlüsselter Wert `v10` + 12 Byte Nonce + Geheimtext + 16 Byte Prüfwert → (Nonce, Geheimtext, Prüfwert)
pub fn split_v10(data: &[u8]) -> Option<(&[u8], &[u8], &[u8])> {
    let rest = data.strip_prefix(b"v10")?;
    if rest.len() < 12 + 16 {
        return None;
    }
    let (nonce, rest) = rest.split_at(12);
    let (cipher, tag) = rest.split_at(rest.len() - 16);
    Some((nonce, cipher, tag))
}

/// Befehl eines Autostart-Eintrags gehört zur Electron-Fassung?
pub fn is_electron_autostart(name: &str, command: &str) -> bool {
    let n = name.to_ascii_lowercase();
    ELECTRON_NAMES.iter().any(|e| n == format!("electron.app.{}", e.to_ascii_lowercase()))
        || (n.starts_with("electron.app.") && command.to_ascii_lowercase().contains("claude"))
}

/// Befehlszeile wie `"C:\\a b\\x.exe" /S` → (Programm, Rest)
pub fn split_command(cmd: &str) -> Option<(&str, &str)> {
    let cmd = cmd.trim();
    if let Some(rest) = cmd.strip_prefix('"') {
        let end = rest.find('"')?;
        return Some((&rest[..end], rest[end + 1..].trim()));
    }
    let end = cmd.to_ascii_lowercase().find(".exe")? + 4;
    Some((&cmd[..end], cmd[end..].trim()))
}

/// Wie die .exe gestartet wurde: als Installer (Name `Claude-Desktop-Buddy-Setup-…`, `--install` oder von
/// electron-updater mit `--updated`), zum Entfernen (`--uninstall`) oder als App
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    App,
    /// still: keine Meldungen; run: danach starten
    Install {
        silent: bool,
        run: bool,
    },
    Uninstall {
        silent: bool,
    },
}

pub fn start_mode(exe_name: &str, args: &[String]) -> Start {
    let has = |a: &str| args.iter().any(|x| x.eq_ignore_ascii_case(a));
    let silent = has("/S") || has("--silent");
    if has("--uninstall") {
        return Start::Uninstall { silent };
    }
    if has("--install") || has("--updated") || crate::update::is_setup_name(exe_name) {
        // electron-updater: still mit „--force-run“ = danach starten; beim Beenden ohne, dann nicht
        return Start::Install { silent, run: !silent || has("--force-run") };
    }
    Start::App
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::base64_encode;

    #[test]
    fn electron_schluessel_auspacken() {
        let blob = [b"DPAPI".as_slice(), &[1, 2, 3]].concat();
        let state = format!(r#"{{"os_crypt":{{"encrypted_key":"{}"}},"x":1}}"#, base64_encode(&blob));
        assert_eq!(electron_key_blob(&state), Some(vec![1, 2, 3]));
        assert!(electron_key_blob("{}").is_none());
        assert!(electron_key_blob(&format!(r#"{{"os_crypt":{{"encrypted_key":"{}"}}}}"#, base64_encode(b"XX123"))).is_none());
        let mut v = b"v10".to_vec();
        v.extend(0..12u8);
        v.extend([7u8; 5]);
        v.extend([9u8; 16]);
        let (n, c, t) = split_v10(&v).unwrap();
        assert_eq!((n.len(), c, t.len()), (12, [7u8; 5].as_slice(), 16));
        assert!(split_v10(b"v10short").is_none() && split_v10(&v[1..]).is_none());
        assert!(is_electron_autostart("electron.app.Claude Desktop Buddy", "x"));
        assert!(is_electron_autostart("electron.app.Desktop Ente", "x"));
        assert!(!is_electron_autostart("electron.app.Slack", "C:\\slack.exe"));
        assert!(!is_electron_autostart("ClaudeBuddy", "x"));
        assert_eq!(split_command(r#""C:\a b\U x.exe" /currentuser /S"#), Some((r"C:\a b\U x.exe", "/currentuser /S")));
        assert_eq!(split_command(r"C:\u.exe /S"), Some((r"C:\u.exe", "/S")));
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(start_mode("ClaudeBuddy.exe", &args(&[])), Start::App);
        assert_eq!(start_mode("Claude-Desktop-Buddy-Setup-2.0.0.exe", &args(&[])), Start::Install { silent: false, run: true });
        assert_eq!(start_mode("x.exe", &args(&["--updated", "/S", "--force-run"])), Start::Install { silent: true, run: true });
        assert_eq!(start_mode("x.exe", &args(&["--updated", "/S"])), Start::Install { silent: true, run: false });
        assert_eq!(start_mode("ClaudeBuddy.exe", &args(&["--uninstall", "--silent"])), Start::Uninstall { silent: true });
    }
}
