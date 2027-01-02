//! Beobachter im Hintergrund (wie `watchDesktop`, `watchDownloads` und das Lesen der
//! DesktopFlora-Datei in `main.js`): alle 1,5 s nachsehen, Ergebnisse als Ereignisse ans Fenster schicken.
//! Liest nur Änderungszeiten und Dateinamen-Anzahl; nichts wird verschickt.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Downloads, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::GUID;

/// Ereignisse für das Fenster
#[derive(Debug)]
pub enum Event {
    Desktop,
    Download,
    Messy(usize),
    /// DesktopFlora: Wetter und je Fenster-Handle (Schnee, Blätter)
    Flora(String, HashMap<String, (f64, f64)>),
}

pub static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());
/// Schalter aus den Einstellungen
pub static TIDY_ON: AtomicBool = AtomicBool::new(true);
static WINDOW: AtomicIsize = AtomicIsize::new(0);
const DESKTOP_MESSY: usize = 30;

fn ms(t: SystemTime) -> f64 {
    t.duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}
fn now_ms() -> f64 {
    ms(SystemTime::now())
}

fn known(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _));
        s.map(PathBuf::from)
    }
}

fn push(ev: Event) {
    if let Ok(mut q) = EVENTS.lock() {
        q.push(ev);
    }
    let w = WINDOW.load(Ordering::Relaxed);
    if w != 0 {
        unsafe {
            let _ = PostMessageW(Some(HWND(w as *mut _)), crate::win::WM_ENV, WPARAM(0), LPARAM(0));
        }
    }
}

/// neue Dateien in einem Ordner (Name noch nicht gesehen, gerade erst geändert)
struct Folder {
    dir: Option<PathBuf>,
    seen: HashSet<std::ffi::OsString>,
    ready: bool,
}
impl Folder {
    fn new(dir: Option<PathBuf>) -> Folder {
        Folder { dir, seen: HashSet::new(), ready: false }
    }
    /// neue fertige Dateien seit dem letzten Mal (beim ersten Mal nur merken); Anzahl der Einträge
    fn check(&mut self, skip: impl Fn(&str) -> bool, files_only: bool) -> (usize, usize) {
        let Some(dir) = &self.dir else { return (0, 0) };
        let Ok(rd) = std::fs::read_dir(dir) else { return (0, 0) };
        let mut now = HashSet::new();
        let mut fresh = 0;
        let t = now_ms();
        for e in rd.flatten() {
            let name = e.file_name();
            let s = name.to_string_lossy();
            if skip(&s) {
                continue;
            }
            if self.ready && !self.seen.contains(&name) {
                if let Ok(m) = e.metadata() {
                    let changed = m.modified().map(ms).unwrap_or(0.0).max(m.created().map(ms).unwrap_or(0.0));
                    if t - changed < 15000.0 && (!files_only || (m.is_file() && m.len() > 0)) {
                        fresh += 1;
                    }
                }
            }
            now.insert(name);
        }
        let n = now.len();
        // Dateien, die gerade noch heruntergeladen werden, zählen erst, wenn sie fertig sind
        self.seen = now;
        self.ready = true;
        (fresh, n)
    }
}

/// Beobachter starten (einmal, beim Start)
pub fn start(window: HWND) {
    WINDOW.store(window.0 as isize, Ordering::Relaxed);
    std::thread::spawn(run);
}

fn run() {
    let mut desktop = Folder::new(known(&FOLDERID_Desktop));
    let mut downloads = Folder::new(known(&FOLDERID_Downloads));
    let start = Instant::now();
    let mut messy_at = Instant::now();
    let mut last_messy: Option<Instant> = None;
    let flora_file = std::env::var_os("LOCALAPPDATA").map(|d| Path::new(&d).join("DesktopFlora").join("figures.json"));
    let mut flora_seen = 0.0;
    let mut desk_at = Instant::now();
    loop {
        std::thread::sleep(Duration::from_millis(1500));
        // ---------- Desktop und Downloads (alle 3 s) ----------
        if desk_at.elapsed() >= Duration::from_secs(3) {
            desk_at = Instant::now();
            let (fresh, n) = desktop.check(|s| s.starts_with("~$") || s == "desktop.ini" || s.starts_with('.') || is_partial(s), false);
            if fresh > 0 {
                push(Event::Desktop);
            }
            // Desktop voll: höchstens alle 2 Stunden, erst nach 20 Minuten, dann alle 15 Minuten prüfen
            if TIDY_ON.load(Ordering::Relaxed)
                && start.elapsed() > Duration::from_secs(20 * 60)
                && messy_at.elapsed() > Duration::from_secs(15 * 60)
                && last_messy.is_none_or(|l| l.elapsed() > Duration::from_secs(2 * 3600))
            {
                messy_at = Instant::now();
                if n > DESKTOP_MESSY {
                    last_messy = Some(Instant::now());
                    push(Event::Messy(n));
                }
            }
            let (fresh, _) = downloads.check(|s| s.starts_with('.') || is_partial(s), true);
            if fresh > 0 {
                push(Event::Download);
            }
        }
        // ---------- DesktopFlora ----------
        if let Some(text) = flora_file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()) {
            if let Ok(data) = serde_json::from_str::<serde_json::Value>(&text) {
                let at = data.get("at").and_then(|v| v.as_f64()).unwrap_or(0.0);
                if now_ms() - at < 5000.0 && at != flora_seen {
                    flora_seen = at;
                    let weather = data.get("weather").and_then(|v| v.as_str()).unwrap_or("none").to_string();
                    let mut map = HashMap::new();
                    if let Some(w) = data.get("windows").and_then(|v| v.as_object()) {
                        for (id, v) in w {
                            let n = |k: &str| v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0);
                            map.insert(id.clone(), (n("snow"), n("leaves")));
                        }
                    }
                    push(Event::Flora(weather, map));
                }
            }
        }
    }
}

fn is_partial(name: &str) -> bool {
    let low = name.to_lowercase();
    [".crdownload", ".part", ".partial", ".tmp", ".download", ".opdownload"].iter().any(|e| low.ends_with(e))
}
