//! Fehler-Log: `%APPDATA%\claude-buddy\rust.log`, mit Uhrzeit. Wird über 512 KB zur Hälfte gekürzt.
//! Steht nie ein Schlüssel drin (der Fehlerbericht entfernt trotzdem alles, was danach aussieht).

use std::io::Write;
use std::path::PathBuf;

const LIMIT: u64 = 512 * 1024;

pub fn path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|base| PathBuf::from(base).join("claude-buddy").join("rust.log"))
}

pub fn line(text: &str) {
    let Some(path) = path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > LIMIT) {
        if let Ok(old) = std::fs::read_to_string(&path) {
            let keep = &old[old.len() / 2..];
            let keep = keep.find('\n').map_or(keep, |i| &keep[i + 1..]);
            let _ = std::fs::write(&path, keep);
        }
    }
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    let stamp = format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{stamp}  {text}");
    }
}

/// das Ende des Logs (für den Fehlerbericht)
pub fn tail(lines: usize) -> String {
    let Some(text) = path().and_then(|p| std::fs::read_to_string(p).ok()) else { return "(kein Log)".into() };
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(lines)..].join("\n")
}

/// Abstürze ins Log schreiben
pub fn catch_panics() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        line(&format!("absturz: {info}"));
        before(info);
    }));
}

#[macro_export]
macro_rules! log {
    ($($arg:tt)*) => { $crate::log::line(&format!($($arg)*)) };
}
