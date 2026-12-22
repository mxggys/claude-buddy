//! Updates über WinHttp (Grundlage aus DesktopFlora): fragt GitHub nach der .exe im neuesten Release,
//! vergleicht ihre Prüfsumme mit der laufenden .exe, lädt sie, prüft sie und tauscht die Datei aus.
//! Der Schlüssel kommt aus DPAPI (nie aus dem Code) und geht nur an GitHubs API.

use std::ffi::c_void;
use std::path::PathBuf;

use buddy_core::sha256;
use buddy_core::update::{Asset, PREVIEW_TAG, REPOSITORY, SETUP_PREFIX, differs, is_rust_release, release_asset, split_url};
use windows::Win32::Networking::WinHttp::{
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_DISABLE_REDIRECTS, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_LOCATION, WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders,
    WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts,
};
use windows::core::{HSTRING, PCWSTR, w};

const API: &str = "api.github.com";
const MAX_DOWNLOAD: usize = 64 * 1024 * 1024;

/// Ergebnis einer Prüfung
#[derive(Debug, Clone)]
pub enum Check {
    /// schon aktuell
    Current,
    /// neue Version da
    Newer(Asset),
    /// Schlüssel fehlt, abgelaufen oder ohne Zugriff
    Key(&'static str),
    Failed(String),
}

/// Prüfsumme der laufenden .exe
pub fn own_digest() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(sha256::hex(&std::fs::read(exe).ok()?))
}

pub fn check(token: Option<&str>) -> Check {
    let Some(token) = token.filter(|t| !t.trim().is_empty()) else { return Check::Key("Kein Update-Schlüssel eingetragen.") };
    let get = |path: String| match fetch(API, &path, "application/vnd.github+json", Some(token.trim())) {
        Ok(b) => Ok(String::from_utf8_lossy(&b).into_owned()),
        Err(Fail::Status(401)) => Err(Check::Key("Update-Schlüssel abgelaufen oder ungültig.")),
        Err(Fail::Status(403)) => Err(Check::Key("Update-Schlüssel hat keinen Zugriff auf claude-buddy.")),
        Err(Fail::Status(404)) => Err(Check::Failed("Noch keine Version veröffentlicht.".into())),
        Err(e) => Err(Check::Failed(e.text())),
    };
    // erst das neueste Release; ist das noch die Electron-Fassung, die Vorschau
    let latest = match get(format!("/repos/{REPOSITORY}/releases/latest")) {
        Ok(b) => b,
        Err(c) => return c,
    };
    let body = if is_rust_release(&latest) {
        latest
    } else {
        match get(format!("/repos/{REPOSITORY}/releases/tags/{PREVIEW_TAG}")) {
            Ok(b) => b,
            Err(c) => return c,
        }
    };
    let Some(asset) = release_asset(&body) else { return Check::Failed(format!("{SETUP_PREFIX}….exe fehlt im Release")) };
    let Some(own) = own_digest() else { return Check::Failed("eigene Datei nicht lesbar".into()) };
    if differs(&asset, &own) { Check::Newer(asset) } else { Check::Current }
}

/// lädt die neue .exe, prüft sie und legt sie an die Stelle der laufenden; gibt den Pfad zum Neustart zurück
pub fn install(asset: &Asset, token: &str) -> Result<PathBuf, String> {
    let expected = asset.digest.as_deref().ok_or("Das Release nennt keine Prüfsumme.")?;
    let (host, path) = split_url(&asset.url).ok_or("Download-Adresse ungültig")?;
    let data = fetch(host, path, "application/octet-stream", Some(token.trim())).map_err(|e| e.text())?;
    let actual = sha256::hex(&data);
    if actual != expected {
        return Err(format!("Download passt nicht zur Prüfsumme (erwartet {expected}, bekommen {actual}). Nicht übernommen."));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let fresh = exe.with_extension("neu");
    let old = exe.with_extension("alt");
    std::fs::write(&fresh, &data).map_err(|e| format!("Speichern fehlgeschlagen: {e}"))?;
    let _ = std::fs::remove_file(&old);
    // eine laufende .exe darf umbenannt, aber nicht überschrieben werden
    std::fs::rename(&exe, &old).map_err(|e| format!("Umbenennen fehlgeschlagen: {e}"))?;
    if let Err(e) = std::fs::rename(&fresh, &exe) {
        let _ = std::fs::rename(&old, &exe);
        return Err(format!("Austauschen fehlgeschlagen: {e}"));
    }
    Ok(exe)
}

/// nach einem Update: die alte Datei aufräumen
pub fn clean_up() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(exe.with_extension("alt"));
        let _ = std::fs::remove_file(exe.with_extension("neu"));
    }
}

#[derive(Debug)]
enum Fail {
    Status(u32),
    Other(String),
}

impl Fail {
    fn text(&self) -> String {
        match self {
            Fail::Status(s) => format!("GitHub antwortet {s}"),
            Fail::Other(t) => t.clone(),
        }
    }
}

struct Handle(*mut c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

/// Text von einer HTTPS-Adresse holen (ohne Schlüssel), z. B. das Wetter
pub fn get_text(url: &str) -> Result<String, String> {
    let (host, path) = buddy_core::update::split_url(url).ok_or("ungültige Adresse")?;
    let body = fetch(host, path, "application/json", None).map_err(|e| e.text())?;
    String::from_utf8(body).map_err(|_| "keine Textantwort".to_string())
}

/// GET über HTTPS. Der Schlüssel geht nur an die API; deren Weiterleitung zur Datei wird ohne Schlüssel verfolgt.
fn fetch(host: &str, path: &str, accept: &str, token: Option<&str>) -> Result<Vec<u8>, Fail> {
    let failed = |what: &str| Fail::Other(format!("{what}: {}", windows::core::Error::from_thread().message()));
    let wide_host = HSTRING::from(host);
    let wide_path = HSTRING::from(path);
    unsafe {
        let session = Handle(WinHttpOpen(w!("Claude-Buddy"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0));
        if session.0.is_null() {
            return Err(failed("Verbindung"));
        }
        let _ = WinHttpSetTimeouts(session.0, 10_000, 10_000, 10_000, 30_000);
        let connection = Handle(WinHttpConnect(session.0, &wide_host, 443, 0));
        if connection.0.is_null() {
            return Err(failed(&format!("Verbinden mit {host}")));
        }
        let request =
            Handle(WinHttpOpenRequest(connection.0, w!("GET"), &wide_path, PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE));
        if request.0.is_null() {
            return Err(failed("Anfrage"));
        }
        let key = token.filter(|t| !t.is_empty() && host == API);
        if key.is_some() {
            let disable: u32 = WINHTTP_DISABLE_REDIRECTS;
            let _ = WinHttpSetOption(Some(request.0), WINHTTP_OPTION_DISABLE_FEATURE, Some(&disable.to_ne_bytes()));
        }
        let headers = match key {
            Some(t) => format!("Accept: {accept}\r\nAuthorization: Bearer {t}\r\nX-GitHub-Api-Version: 2022-11-28\r\n"),
            None => format!("Accept: {accept}\r\n"),
        };
        let headers: Vec<u16> = headers.encode_utf16().collect();
        WinHttpSendRequest(request.0, Some(&headers), None, 0, 0, 0).map_err(|e| Fail::Other(e.message()))?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(|e| Fail::Other(e.message()))?;
        let mut status = 0u32;
        let mut size = 4u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&raw mut status).cast()),
            &mut size,
            std::ptr::null_mut(),
        )
        .map_err(|e| Fail::Other(e.message()))?;
        if key.is_some() && (300..400).contains(&status) {
            let mut size = 0u32;
            let _ = WinHttpQueryHeaders(request.0, WINHTTP_QUERY_LOCATION, PCWSTR::null(), None, &mut size, std::ptr::null_mut());
            let mut buffer = vec![0u16; size as usize / 2 + 1];
            WinHttpQueryHeaders(request.0, WINHTTP_QUERY_LOCATION, PCWSTR::null(), Some(buffer.as_mut_ptr().cast()), &mut size, std::ptr::null_mut())
                .map_err(|e| Fail::Other(e.message()))?;
            let location = String::from_utf16_lossy(&buffer[..size as usize / 2]);
            let (next_host, next_path) = split_url(&location).ok_or(Fail::Other("Download führt an einen unerwarteten Ort".into()))?;
            if next_host == API {
                return Err(Fail::Other("Download führt zurück zur API".into()));
            }
            return fetch(next_host, next_path, accept, None);
        }
        if status != 200 {
            return Err(Fail::Status(status));
        }
        let mut body = Vec::new();
        let mut buffer = vec![0u8; 64 * 1024];
        loop {
            let mut read = 0u32;
            WinHttpReadData(request.0, buffer.as_mut_ptr().cast(), buffer.len() as u32, &mut read).map_err(|e| Fail::Other(e.message()))?;
            if read == 0 {
                break;
            }
            body.extend_from_slice(&buffer[..read as usize]);
            if body.len() > MAX_DOWNLOAD {
                return Err(Fail::Other(format!("{host} schickt mehr als erwartet")));
            }
        }
        Ok(body)
    }
}
