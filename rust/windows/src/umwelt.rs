//! Beobachter im Hintergrund (wie `claudecode.js`, `watchDesktop`, `watchDownloads` und das Lesen der
//! DesktopFlora-Datei in `main.js`): alle 1,5 s nachsehen, Ergebnisse als Ereignisse ans Fenster schicken.
//! Liest nur Änderungszeiten, Dateinamen-Anzahl und das Ende der Claude-Code-Verläufe; nichts wird verschickt.

use buddy_core::claude::{self, Tracker};
use buddy_core::pet::Claude;
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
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
    Claude(Claude),
    ClaudeDone(f64),
    Desktop,
    Download,
    Messy(usize),
    /// DesktopFlora: Wetter und je Fenster-Handle (Schnee, Blätter)
    Flora(String, HashMap<String, (f64, f64)>),
}

pub static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());
/// Schalter aus den Einstellungen
pub static CLAUDE_ON: AtomicBool = AtomicBool::new(true);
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

/// Claude-Code-Ordner (`CLAUDE_CONFIG_DIR` oder `%USERPROFILE%\.claude`)
pub fn claude_dir() -> Option<PathBuf> {
    std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from).or_else(|| std::env::var_os("USERPROFILE").map(|h| Path::new(&h).join(".claude")))
}

fn read_tail(file: &str) -> Option<(f64, String)> {
    let mut f = std::fs::File::open(file).ok()?;
    let meta = f.metadata().ok()?;
    let mtime = ms(meta.modified().ok()?);
    let len = meta.len().min(claude::TAIL);
    f.seek(SeekFrom::Start(meta.len() - len)).ok()?;
    let mut buf = Vec::with_capacity(len as usize);
    f.take(len).read_to_end(&mut buf).ok()?;
    Some((mtime, String::from_utf8_lossy(&buf).into_owned()))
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
    let mut tracker = Tracker::default();
    let mut was_on = true;
    let mut scan_at = Instant::now() - Duration::from_secs(60);
    let mut sig_size: Option<u64> = None;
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
        // ---------- Claude Code ----------
        let on = CLAUDE_ON.load(Ordering::Relaxed);
        if on {
            if let Some(dir) = claude_dir() {
                let projects = dir.join("projects");
                // laufende Sitzungen alle 15 s suchen (Projekt\Sitzung.jsonl, keine Unteragenten)
                if scan_at.elapsed() > Duration::from_secs(15) {
                    scan_at = Instant::now();
                    let t = now_ms();
                    for p in std::fs::read_dir(&projects).into_iter().flatten().flatten() {
                        for f in std::fs::read_dir(p.path()).into_iter().flatten().flatten() {
                            let path = f.path();
                            if path.extension().is_some_and(|e| e == "jsonl")
                                && f.metadata().ok().and_then(|m| m.modified().ok()).is_some_and(|m| t - ms(m) < claude::STALE_AFTER)
                            {
                                tracker.touch(&path.to_string_lossy());
                            }
                        }
                    }
                }
                // Signal-Datei der Hooks: neue Wörter lesen
                let sig = dir.join(claude::MARK);
                let size = std::fs::metadata(&sig).map(|m| m.len()).unwrap_or(0);
                let before = *sig_size.get_or_insert(size);
                if size != before {
                    let from = if size < before { 0 } else { before };
                    if let Ok(mut f) = std::fs::File::open(&sig) {
                        let len = (size - from).min(4096);
                        let mut buf = Vec::new();
                        if f.seek(SeekFrom::Start(size - len)).is_ok() && f.take(len).read_to_end(&mut buf).is_ok() {
                            let t = now_ms();
                            for w in String::from_utf8_lossy(&buf).split_whitespace() {
                                if w == "fertig" || w == "warten" {
                                    for d in tracker.signal(w, t) {
                                        push(Event::ClaudeDone(d));
                                    }
                                }
                            }
                        }
                    }
                    sig_size = Some(size);
                    if size > 32 * 1024 && std::fs::write(&sig, "").is_ok() {
                        sig_size = Some(0);
                    }
                }
                let r = tracker.tick(now_ms(), &|f: &str| read_tail(f));
                if let Some(s) = r.changed {
                    push(Event::Claude(s));
                }
                for d in r.done {
                    push(Event::ClaudeDone(d));
                }
            }
        } else if was_on {
            tracker = Tracker::default();
            push(Event::Claude(Claude::Idle));
        }
        was_on = on;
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

// ---------- Genauer mit Claude Code verbinden ----------

/// sind die Hooks eingetragen?
pub fn hooks_installed() -> bool {
    let Some(file) = claude_dir().map(|d| d.join("settings.json")) else { return false };
    std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()).is_some_and(|v| claude::hooks_installed(&v))
}

/// Hooks ein- oder austragen; kaputte Einstellungen: nichts überschreiben
pub fn set_hooks(on: bool) -> Result<(), String> {
    let dir = claude_dir().ok_or("Kein Benutzerordner")?;
    let file = dir.join("settings.json");
    let mut v = match std::fs::read_to_string(&file) {
        Ok(t) => serde_json::from_str(&t).map_err(|_| "Die Claude-Code-Einstellungen ließen sich nicht lesen. Nichts geändert.")?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => serde_json::json!({}),
        Err(_) => return Err("Die Claude-Code-Einstellungen ließen sich nicht lesen. Nichts geändert.".into()),
    };
    if file.exists() {
        let _ = std::fs::copy(&file, dir.join("settings.json.buddy-backup"));
    }
    claude::set_hooks(&mut v, on);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())? + "\n";
    std::fs::write(&file, text).map_err(|e| e.to_string())?;
    if hooks_installed() == on { Ok(()) } else { Err("Eintragen hat nicht geklappt.".into()) }
}
