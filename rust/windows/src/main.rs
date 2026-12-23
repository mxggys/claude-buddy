//! Claude Desktop Buddy (Rust), Etappe 1: die Figur lebt. Fenster folgt der Figur, Ziehen und Werfen,
//! Leerlauf-Aktionen, Schlaf, Tray-Symbol mit Menü, Einstellungen im selben Format wie die Electron-Version,
//! Autostart, Energiesparstufen, Bildrate nur so hoch wie nötig.
#![cfg_attr(windows, windows_subsystem = "windows")]
#![allow(clippy::collapsible_if)]

#[cfg(not(windows))]
fn main() {
    eprintln!("Claude Desktop Buddy (Rust) läuft nur unter Windows.");
}

#[cfg(windows)]
fn main() {
    use buddy_core::umstieg::{Start, start_mode};
    let args: Vec<String> = std::env::args().skip(1).collect();
    let name = std::env::current_exe().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_default();
    match start_mode(&name, &args) {
        Start::Install { silent, run } => install::install(silent, run),
        Start::Uninstall { silent } => install::uninstall(silent),
        Start::App => win::run(),
    }
}

#[cfg(windows)]
mod ask;
#[cfg(windows)]
mod einstellungen;
#[cfg(windows)]
#[macro_use]
mod log;
#[cfg(windows)]
mod install;
#[cfg(windows)]
mod label;
#[cfg(windows)]
mod system;
#[cfg(windows)]
mod update;

mod fenster;

mod umwelt;

mod mikrofon;

#[cfg(windows)]
mod win {
    use std::cell::RefCell;
    use std::mem::size_of;
    use std::time::{Instant, SystemTime, UNIX_EPOCH};

    use crate::{einstellungen, fenster, log, mikrofon, system, umwelt, update};
    use buddy_core::canvas::Canvas;
    use buddy_core::pet::{self as pt, FocusEvent, Lively, Pet, Phase, classify};
    use buddy_core::scene::{Scene, paint_figure};
    use buddy_core::screen::Screen;
    use buddy_core::settings::{SIZE_PRESETS, Settings, catalog, figure_for, lively_name};
    use buddy_core::stats::{self, KeyEvent};
    use buddy_core::uebersicht;
    use serde_json::json;
    use windows::Win32::Foundation::{COLORREF, ERROR_ALREADY_EXISTS, ERROR_SUCCESS, GetLastError, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
    use windows::Win32::Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateBitmap, CreateCompatibleDC, CreateDIBSection,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, HBITMAP, HDC, HGDIOBJ, ReleaseDC, SelectObject,
    };
    use windows::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleW};
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows::Win32::System::ProcessStatus::K32EmptyWorkingSet;
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW};
    use windows::Win32::System::SystemInformation::{GetLocalTime, GetTickCount};
    use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcess};
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem, GetDpiForWindow, SetProcessDpiAwarenessContext};
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, GetLastInputInfo, LASTINPUTINFO, ReleaseCapture, SetCapture, VK_CONTROL};
    use windows::Win32::UI::Shell::{
        NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW, SHQueryUserNotificationState,
        Shell_NotifyIconW,
    };
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::{HSTRING, PCWSTR, w};

    const TICK: usize = 1;
    const POWER: usize = 2;
    const WATCH: usize = 4;
    const TRIM: usize = 3;
    /// Fenster beobachten, auf dem die Figur sitzt
    const PERCH: usize = 5;
    const WM_TRAY: u32 = WM_APP + 1;
    /// eine Taste wurde gedrückt (vom Tastatur-Hook; nur DASS, nie welche)
    const WM_KEYHIT: u32 = WM_APP + 2;
    /// rechte Maustaste gedrückt bzw. losgelassen (Streicheln; keine Position)
    const WM_RIGHTBUTTON: u32 = WM_APP + 3;
    /// Eingabefenster öffnen (außerhalb des Menüs): 0 = Minuten, 1 = Wecker
    const WM_ASK: u32 = WM_APP + 4;
    const RUN_KEY: PCWSTR = crate::install::RUN;
    const RUN_NAME: PCWSTR = crate::install::RUN_NAME;

    // Menü-Einträge
    const ID_FIGURE: usize = 100;
    const ID_COLOR: usize = 200;
    const ID_SIZE: usize = 300;
    const ID_LIVELY: usize = 400;
    const ID_ENERGY: usize = 410;
    const ID_GRAVITY: usize = 420;
    const ID_WALK: usize = 421;
    const ID_MOUSE: usize = 422;
    const ID_FULLSCREEN: usize = 423;
    const ID_DND: usize = 430;
    const ID_AUTOSTART: usize = 440;
    const ID_RESET: usize = 450;
    const ID_QUIT: usize = 499;
    const ID_FEED: usize = 460;
    /// Zubehör: „nichts“ je Platz, dann je Teil (Index in ITEMS)
    const ID_SLOT_NONE: usize = 590;
    const ID_ITEM: usize = 600;
    const SLOTS: [(&str, &str); 6] =
        [("kopf", "Kopf"), ("hals", "Hals"), ("hand", "Hand"), ("mund", "Mund"), ("begleiter", "Begleiter"), ("effekt", "Effekt")];
    /// Rauchen: von selbst, abbrennen, Wirkung; wie oft (selten, normal, oft)
    const ID_FOCUS: usize = 480;
    const ID_TIMER_MIN: usize = 481; // 481…485: 5, 10, 15, 30, 60 Minuten
    const TIMER_MINUTES: [f64; 5] = [5.0, 10.0, 15.0, 30.0, 60.0];
    const ID_ASK_MIN: usize = 486;
    const ID_ASK_ALARM: usize = 487;
    const ID_RING_DEMO: usize = 488;
    const ID_DRINK: usize = 489;
    const ID_PAUSES: usize = 490;
    const ID_TIMER_CANCEL: usize = 900;
    const ID_SETTINGS: usize = 491;
    const ID_STATS: usize = 492;
    const ID_UPDATE_INSTALL: usize = 493;
    /// Einstellungsfenster öffnen (wParam: Seite + 1, 0 = zuletzt offene)
    const WM_SETTINGS: u32 = WM_APP + 5;
    /// Ergebnis einer Update-Prüfung oder -Installation liegt bereit
    const WM_UPDATE: u32 = WM_APP + 6;
    /// Wetter oder Ortssuche fertig
    const WM_WEATHER: u32 = WM_APP + 7;
    /// Ereignisse der Beobachter (Claude Code, Desktop, Downloads, DesktopFlora)
    pub(crate) const WM_ENV: u32 = WM_APP + 8;
    /// Morgengruß kurz nach dem Start
    const GREET: usize = 6;
    /// Wiedersehen kurz nach dem Aufwachen
    const RESUME: usize = 7;
    /// Feiertage & Wetter: Schalter (je Eintrag in `EXTRA_BOOLS`), Geburtstag, Ort, Wetter neu, Vorschau
    const ID_EXTRA: usize = 500;
    const ID_BIRTHDAY: usize = 520;
    const ID_PLACE: usize = 521;
    const ID_WEATHER_NOW: usize = 522;
    const ID_PREVIEW: usize = 523;
    const ID_BALL: usize = 524;
    const ID_HOOP: usize = 525;
    const EXTRA_LABELS: [(&str, &str); 11] = [
        ("weihnachten", "Weihnachtsmütze im Dezember"),
        ("silvester", "Partyhut an Silvester und Neujahr"),
        ("saison", "Saison-Teile (Lichterkette, Wunderkerze, Blumenkranz …)"),
        ("laterne", "Laterne am Abend"),
        ("outfits", "Morgens Kaffee, abends Schlafmütze"),
        ("ostern", "Hasenohren und Osterei an Ostern"),
        ("halloween", "Kürbis und Fledermäuse an Halloween"),
        ("winterschnee", "Schnee im Winter (Schneemann, Dez. bis Feb.)"),
        ("geburtstag", "Geburtstag: Partyhut und Konfetti"),
        ("wetter", "Wetter (Schirm, Sonnenbrille, Regen, Schnee)"),
        ("temperatur", "Wetter-Schild neben der Figur (mit Regenrisiko)"),
    ];
    /// Schlüssel für den Update-Schlüssel in `einstellungen.json` (mit DPAPI verschlüsselt, Base64)
    const TOKEN_KEY: &str = "updateSchluesselRust";
    const ID_SMOKE_SELF: usize = 470;
    const ID_SMOKE_BURN: usize = 471;
    const ID_SMOKE_HIGH: usize = 472;
    const ID_SMOKE_RATE: usize = 475;
    const RATES: [(&str, &str, f64); 3] = [("selten", "Selten", 0.4), ("normal", "Normal", 1.0), ("oft", "Oft", 2.2)];

    /// Bildpuffer für UpdateLayeredWindow (bleibt bestehen, solange die Größe gleich ist)
    struct Surface {
        dc: HDC,
        bitmap: HBITMAP,
        old: HGDIOBJ,
        bits: *mut u8,
        w: usize,
        h: usize,
    }

    /// zweite Figur daneben: eigenes Fenster, eigene Figur (lebt immer auf dem Hauptbildschirm)
    struct Second {
        window: HWND,
        pet: Pet,
        screen: Screen,
        surface: Option<Surface>,
        labels: Option<crate::label::Labels>,
        click_through: bool,
        area: RECT,
        dpr: f64,
        /// Figur, Farbe, Größe (neu laden, wenn sich etwas ändert)
        sig: String,
    }
    /// Fenster der zweiten Figur (beim Schließen kein Programmende)
    static SECOND_WINDOW: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
    /// wie oft die Figuren einander Bescheid geben
    const FRIEND_EVERY: f64 = 250.0;

    struct App {
        window: HWND,
        pet: Pet,
        screen: Screen,
        settings: Settings,
        /// Arbeitsbereich in echten Pixeln
        area: RECT,
        dpr: f64,
        start: Instant,
        last: f64,
        interval: u32,
        /// beobachtetes Fenster (sitzt drauf oder springt hin) und dessen letzte Lage
        perch_watch: Option<(u64, Option<pt::Rect>)>,
        /// auf Ausflug: Arbeitsbereich drüben und Seite, von der sie dort hereinkam
        visit: Option<(RECT, i32)>,
        second: Option<Second>,
        friend_at: f64,
        /// gesperrt oder Ruhezustand seit (ms seit 1970), Fehler beim Hooks-Eintragen
        away_since: f64,
        cc_error: String,
        /// Fenstertitel für DesktopFlora (Umriss der Figur), zuletzt gemeldet
        surface_at: f64,
        click_through: bool,
        /// über Spielen und Videos im Vollbild ausgeblendet
        hidden: bool,
        last_raise: f64,
        surface: Option<Surface>,
        icon: HICON,
        taskbar_created: u32,
        labels: Option<crate::label::Labels>,
        /// Fenstertitel im Vordergrund (für Programm-Art und Wechsel) und letzte Zählung der PC-Zeit
        fg_title: String,
        pc_tick: f64,
        full: bool,
        /// Erinnerungen und Wecker: (klingelt um, Text), nach Zeit sortiert
        timers: Vec<(f64, String)>,
        /// Fokus-Timer: Phase, Ende, Runde
        focus: Option<(Phase, f64, u32)>,
        /// Updates: Stand als Text, neue Datei, zuletzt geprüft (Uhrzeit, ms), läuft gerade
        update_text: String,
        update_asset: Option<buddy_core::update::Asset>,
        update_checked: f64,
        update_busy: bool,
        report_copied: bool,
        /// letzte Runde Schere, Stein, Papier (für die Startseite)
        rps_last: String,
        /// Wetter: zuletzt geholt (ms), läuft gerade, Problem als Text
        weather_at: f64,
        weather_busy: bool,
        weather_problem: String,
    }

    /// Ergebnis aus dem Wetter-Faden
    enum WeatherMsg {
        Weather(Result<buddy_core::wetter::Weather, String>),
        Place(String, Result<Option<buddy_core::kalender::Place>, String>),
    }
    static WEATHER_RESULT: std::sync::Mutex<Option<WeatherMsg>> = std::sync::Mutex::new(None);

    /// Ergebnis aus dem Update-Faden
    enum UpdateMsg {
        Checked(update::Check),
        Installed(Result<std::path::PathBuf, String>),
    }
    static UPDATE_RESULT: std::sync::Mutex<Option<UpdateMsg>> = std::sync::Mutex::new(None);
    /// funktionierender Ersatz-Schlüssel aus der Electron-Fassung, wird beim nächsten Ergebnis gespeichert
    static FOUND_TOKEN: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

    // Tastatur-Hook: gedrückt gehaltene Tasten (Wiederholung) nur einmal zählen
    thread_local! {
        static HOOK_WINDOW: std::cell::Cell<HWND> = const { std::cell::Cell::new(HWND(std::ptr::null_mut())) };
        static KEYS_DOWN: RefCell<[bool; 256]> = const { RefCell::new([false; 256]) };
    }

    unsafe extern "system" fn key_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code == HC_ACTION as i32 {
            let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
            let vk = (info.vkCode & 0xff) as usize;
            let msg = wparam.0 as u32;
            let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
            let fresh = KEYS_DOWN.with(|k| {
                let mut k = k.borrow_mut();
                let was = k[vk];
                k[vk] = down;
                down && !was
            });
            if fresh {
                let w = HOOK_WINDOW.with(|h| h.get());
                unsafe {
                    let _ = PostMessageW(Some(w), WM_KEYHIT, WPARAM(0), LPARAM(0));
                }
            }
        }
        unsafe { CallNextHookEx(None, code, wparam, lparam) }
    }

    unsafe extern "system" fn mouse_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code == HC_ACTION as i32 {
            let msg = wparam.0 as u32;
            if msg == WM_RBUTTONDOWN || msg == WM_RBUTTONUP {
                let w = HOOK_WINDOW.with(|h| h.get());
                unsafe {
                    let _ = PostMessageW(Some(w), WM_RIGHTBUTTON, WPARAM((msg == WM_RBUTTONDOWN) as usize), LPARAM(0));
                }
            }
        }
        unsafe { CallNextHookEx(None, code, wparam, lparam) }
    }

    thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; }

    fn epoch_ms() -> f64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)
    }
    fn c_usize(b: bool) -> usize {
        b as usize
    }
    /// Minuten seit Mitternacht (Ortszeit, mit Sekunden)
    fn local_minutes() -> f64 {
        let t = unsafe { GetLocalTime() };
        t.wHour as f64 * 60.0 + t.wMinute as f64 + t.wSecond as f64 / 60.0
    }
    /// Uhrzeit (Ortszeit) eines Zeitpunkts, „HH:MM“
    fn clock(at_epoch: f64) -> String {
        let m = (local_minutes() + (at_epoch - epoch_ms()) / 60000.0).floor().rem_euclid(1440.0) as u32;
        format!("{:02}:{:02}", m / 60, m % 60)
    }
    fn local_hour() -> f64 {
        let t = unsafe { GetLocalTime() };
        t.wHour as f64 + t.wMinute as f64 / 60.0
    }
    fn local_date() -> buddy_core::kalender::Date {
        let t = unsafe { GetLocalTime() };
        buddy_core::kalender::Date {
            year: t.wYear as i32,
            month: t.wMonth as u32,
            day: t.wDay as u32,
            hour: t.wHour as f64 + t.wMinute as f64 / 60.0,
        }
    }
    fn local_day() -> i64 {
        let t = unsafe { GetLocalTime() };
        t.wYear as i64 * 400 + t.wMonth as i64 * 32 + t.wDay as i64
    }
    /// „2026-12-22“
    fn day_key() -> String {
        let t = unsafe { GetLocalTime() };
        format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay)
    }
    /// Sekunden ohne Maus und Tastatur
    fn idle_secs() -> f64 {
        let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        unsafe {
            if !GetLastInputInfo(&mut info).as_bool() {
                return 0.0;
            }
            GetTickCount().wrapping_sub(info.dwTime) as f64 / 1000.0
        }
    }
    fn window_title(w: HWND) -> String {
        let mut buf = [0u16; 512];
        let n = unsafe { GetWindowTextW(w, &mut buf) }.max(0) as usize;
        String::from_utf16_lossy(&buf[..n])
    }
    fn settings_path() -> std::path::PathBuf {
        let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
        std::path::Path::new(&base).join("claude-buddy").join("einstellungen.json")
    }
    fn work_area() -> RECT {
        let mut r = RECT::default();
        unsafe {
            let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some((&mut r as *mut RECT).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
        }
        r
    }
    fn on_battery() -> bool {
        let mut s = SYSTEM_POWER_STATUS::default();
        unsafe { GetSystemPowerStatus(&mut s).is_ok() && s.ACLineStatus == 0 }
    }

    fn autostart_on() -> bool {
        unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, RRF_RT_REG_SZ, None, None, None) == ERROR_SUCCESS }
    }
    fn set_autostart(on: bool) {
        unsafe {
            if on {
                let mut buf = [0u16; 1024];
                let n = GetModuleFileNameW(None, &mut buf) as usize;
                let cmd: Vec<u16> = format!("\"{}\"", String::from_utf16_lossy(&buf[..n])).encode_utf16().chain(Some(0)).collect();
                let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, REG_SZ.0, Some(cmd.as_ptr().cast()), (cmd.len() * 2) as u32);
            } else {
                let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME);
            }
        }
    }

    pub fn run() {
        unsafe {
            // nur einmal starten
            log::catch_panics();
            update::clean_up();
            // nach einem Update wartet die neue Version, bis die alte beendet ist
            let mut tries = if std::env::args().any(|a| a == "--nach-update" || a == "--nach-absturz") { 50 } else { 1 };
            loop {
                let held = CreateMutexW(None, true, w!("ClaudeBuddyRust.einmal"));
                if held.is_ok() && GetLastError() == ERROR_ALREADY_EXISTS {
                    if let Ok(h) = held {
                        let _ = windows::Win32::Foundation::CloseHandle(h);
                    }
                    tries -= 1;
                    if tries == 0 {
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    continue;
                }
                break;
            }
            log!("start {} ({})", env!("CARGO_PKG_VERSION"), system::windows_version());
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let instance = GetModuleHandleW(None).unwrap_or_default();
            let class = w!("ClaudeBuddyRust");
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(proc_),
                hInstance: instance.into(),
                hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(),
                lpszClassName: class,
                ..Default::default()
            };
            RegisterClassExW(&wc);
            let settings = Settings::load(&settings_path());
            let area = work_area();
            let dpr = GetDpiForSystem().max(96) as f64 / 96.0;
            let window = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
                class,
                w!("Claude Desktop Buddy (Rust) [flora-surface none]"),
                WS_POPUP,
                area.right - 300,
                area.bottom - 200,
                300,
                200,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .expect("Fenster");
            let dpr = match GetDpiForWindow(window) {
                0 => dpr,
                d => d as f64 / 96.0,
            };
            let t = 0.0;
            let mut opt = settings.options();
            opt.on_battery = on_battery();
            let (aw, ah) = ((area.right - area.left) as f64 / dpr, (area.bottom - area.top) as f64 / dpr);
            let bottom = if opt.gravity { None } else { settings.home_bottom() };
            let seed = epoch_ms() as u64;
            let mut pet = Pet::new(settings.figure(), opt, aw, ah, settings.home_x(), bottom, t, seed);
            pet.hour = local_hour();
            pet.saison.date = local_date();
            pet.saison.started = Some(local_date());
            pet.dnd_until = settings.dnd_until() - epoch_ms();
            pet.win.desk = Some(Box::new(fenster::Windows { area, dpr }));
            pet.trip.neighbors = fenster::neighbors().into_iter().map(|n| n.0).collect();
            apply_day_settings(&mut pet, &settings);
            pet.gift.ready = stats::gift_ready(&settings, &day_key());
            pet.gift.gold = pet.gift.ready && stats::golden_today(&settings, &day_key());
            if let Some(d) = settings.data.get("dosenturm") {
                if d.get("day").and_then(|v| v.as_i64()) == Some(local_day()) {
                    pet.day.stack_day = local_day();
                    pet.day.stack_keys = d.get("keys").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                }
            }
            let screen = Screen::new(pet.opt.size, dpr);
            let taskbar_created = RegisterWindowMessageW(w!("TaskbarCreated"));
            APP.with(|a| {
                *a.borrow_mut() = Some(App {
                    window,
                    pet,
                    screen,
                    settings,
                    area,
                    dpr,
                    start: Instant::now(),
                    last: 0.0,
                    interval: 16,
                    perch_watch: None,
                    visit: None,
                    second: None,
                    friend_at: 0.0,
                    away_since: 0.0,
                    cc_error: String::new(),
                    surface_at: 0.0,
                    click_through: true,
                    hidden: false,
                    last_raise: 0.0,
                    surface: None,
                    icon: HICON::default(),
                    taskbar_created,
                    labels: crate::label::Labels::new(),
                    fg_title: String::new(),
                    pc_tick: 0.0,
                    full: false,
                    timers: Vec::new(),
                    focus: None,
                    update_text: "Noch nicht geprüft".into(),
                    update_asset: None,
                    update_checked: 0.0,
                    update_busy: false,
                    report_copied: false,
                    rps_last: String::new(),
                    weather_at: 0.0,
                    weather_busy: false,
                    weather_problem: String::new(),
                })
            });
            umwelt::start(window);
            let _ = windows::Win32::System::RemoteDesktop::WTSRegisterSessionNotification(window, 0);
            if (5.0..11.0).contains(&local_hour()) {
                SetTimer(Some(window), GREET, 4000, None);
            }
            with(|app| {
                app.add_tray();
                app.focus_restore();
                app.sync_second();
                app.tick();
            });
            let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
            // „--einstellungen=3“: gleich eine Seite der Einstellungen öffnen (0 = Start; für Bilder aus der CI)
            if let Some(page) = std::env::args().find_map(|a| a.strip_prefix("--einstellungen=").and_then(|n| n.parse::<usize>().ok())) {
                let _ = PostMessageW(Some(window), WM_SETTINGS, WPARAM(page + 1), LPARAM(0));
            }
            SetTimer(Some(window), TICK, 16, None);
            SetTimer(Some(window), POWER, 30_000, None);
            SetTimer(Some(window), WATCH, 1_000, None);
            // nach dem Start einmal aufräumen: was nur beim Laden gebraucht wurde, gibt Windows wieder frei
            SetTimer(Some(window), TRIM, 5_000, None);
            HOOK_WINDOW.with(|h| h.set(window));
            let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(key_hook), Some(instance.into()), 0).ok();
            let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), Some(instance.into()), 0).ok();
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            for h in [hook, mouse].into_iter().flatten() {
                let _ = UnhookWindowsHookEx(h);
            }
            with(|app| {
                app.save_stack();
                app.settings.flush();
                app.remove_tray();
            });
        }
    }

    /// Alltags-Einstellungen (wie in der Electron-Version)
    /// Gold-Teile, die gerade golden sein sollen (ohne die, bei denen Gold ausgeschaltet ist)
    fn gold_list(s: &Settings) -> Vec<String> {
        let list = |k: &str| -> Vec<String> {
            s.data.get(k).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default()
        };
        let off = list("goldAus");
        list("goldTeile").into_iter().filter(|g| !off.contains(g)).collect()
    }

    /// Schalter, die von Anfang an aus sind
    fn default_on(key: &str) -> bool {
        !matches!(key, "fangen" | "aufFenstern" | "fensterSpringen" | "mikrofon" | "plaudern")
    }

    fn apply_day_settings(pet: &mut Pet, s: &Settings) {
        pet.saison.extras = buddy_core::kalender::Extras::from_settings(s);
        pet.spiel.catch_on = s.bool_or("fangen", false);
        pet.env.trait_ = stats::trait_of(s);
        umwelt::CLAUDE_ON.store(s.bool_or("claudeCode", true), std::sync::atomic::Ordering::Relaxed);
        umwelt::TIDY_ON.store(s.bool_or("aufraeumen", true), std::sync::atomic::Ordering::Relaxed);
        // Mikrofon: im harten Energiesparen aus
        let mic = s.bool_or("mikrofon", false) && s.energy() < 3;
        pet.env.mic_on = mic;
        mikrofon::set(mic);
        pet.win.sit_on_windows = s.bool_or("aufFenstern", false);
        pet.win.window_jumps = s.bool_or("fensterSpringen", false);
        pet.win.parkour_on = s.bool_or("parkour", true);
        // alles aus: losgelassen und fällt runter
        if !pet.win.sit_on_windows && !pet.win.window_jumps && !pet.win.parkour_on && pet.perched() {
            pet.win.perch = None;
            pet.on_ground = false;
        }
        pet.spiel.pet_name = s.str_or("name", "").to_string();
        pet.day.typing_on = s.bool_or("mittippen", true);
        pet.day.app_reactions = s.bool_or("appReaktionen", true);
        pet.day.pc_reactions = s.bool_or("pcZeit", true);
        pet.day.auto_rest = s.bool_or("autoRuhe", true);
        pet.day.symbols = s.bool_or("symbole", true);
        pet.day.chatty = s.bool_or("plaudern", false);
        pet.when.drink_on = s.bool_or("trinken", true);
        pet.when.pauses = s.bool_or("pausen", true);
        pet.day.name = s.str_or("name", "").to_string();
        let item = |k: &str| s.data.get(k).and_then(|v| v.as_str()).and_then(buddy_core::scene::item);
        pet.items.hat = item("zubehoer");
        pet.items.hals = item("zubehoerHals");
        pet.items.hand = item("zubehoerHand");
        pet.items.mouth = item("zubehoerMund");
        pet.items.buddy = item("zubehoerBegleiter");
        pet.items.effect = item("zubehoerEffekt");
        pet.smoke.effect = pet.items.effect;
        let r = s.data.get("rauchen").cloned().unwrap_or_default();
        let on = |k: &str| r.get(k).and_then(|v| v.as_bool()) != Some(false);
        pet.smoke.by_itself = on("selbst");
        pet.smoke.burn = on("abbrennen");
        pet.smoke.high = on("effekt");
        let rate = r.get("oft").and_then(|v| v.as_str()).unwrap_or("normal");
        pet.smoke.rate = RATES.iter().find(|x| x.0 == rate).map_or(1.0, |x| x.2);
        pet.set_gold(gold_list(s), s.figure());
        pet.care.mood_on = s.bool_or("launeAn", true);
        pet.care.mood_value = s.num("laune").unwrap_or(70.0);
    }

    /// Bild der Figur ins durchsichtige Fenster bringen
    fn present_layered(
        window: HWND,
        screen: &Screen,
        surface: &mut Option<Surface>,
        labels_out: &mut Option<crate::label::Labels>,
        pet: &Pet,
        (area, dpr): (RECT, f64),
        t: f64,
    ) {
        let labels = screen.labels(pet, t);
        let img = &screen.img;
        let (w, h) = (img.width, img.height);
        if w == 0 || h == 0 {
            return;
        }
        unsafe {
            let screen_dc = GetDC(None);
            if surface.as_ref().is_none_or(|s| s.w != w || s.h != h) {
                if let Some(s) = surface.take() {
                    SelectObject(s.dc, s.old);
                    let _ = DeleteObject(HGDIOBJ(s.bitmap.0));
                    let _ = DeleteDC(s.dc);
                }
                let dc = CreateCompatibleDC(Some(screen_dc));
                let info = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: w as i32,
                        biHeight: -(h as i32),
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB.0,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut bits = std::ptr::null_mut();
                if let Ok(bitmap) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
                    let old = SelectObject(dc, HGDIOBJ(bitmap.0));
                    *surface = Some(Surface { dc, bitmap, old, bits: bits.cast(), w, h });
                } else {
                    let _ = DeleteDC(dc);
                }
            }
            if let Some(s) = surface.as_ref() {
                let out = std::slice::from_raw_parts_mut(s.bits, w * h * 4);
                for (d, c) in out.as_chunks_mut::<4>().0.iter_mut().zip(img.data.as_chunks::<4>().0) {
                    let a = c[3] as u32;
                    d[0] = (c[2] as u32 * a / 255) as u8;
                    d[1] = (c[1] as u32 * a / 255) as u8;
                    d[2] = (c[0] as u32 * a / 255) as u8;
                    d[3] = c[3];
                }
                if let Some(l) = labels_out.as_mut() {
                    for b in &labels {
                        let _ = l.draw(s.dc, w as i32, h as i32, b);
                    }
                }
                let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
                let pos = POINT { x: area.left + (screen.view.0 * dpr).round() as i32, y: area.top + (screen.view.1 * dpr).round() as i32 };
                let size = SIZE { cx: w as i32, cy: h as i32 };
                let _ = UpdateLayeredWindow(
                    window,
                    Some(screen_dc),
                    Some(&pos),
                    Some(&size),
                    Some(s.dc),
                    Some(&POINT::default()),
                    COLORREF(0),
                    Some(&blend),
                    ULW_ALPHA,
                );
            }
            ReleaseDC(None, screen_dc);
        }
    }

    /// „Claude Desktop Buddy [flora-surface x,y,w,h]“ (DIP relativ zum Fenster) oder „… none“, nur bei Änderung
    fn set_surface_title(window: HWND, screen: &Screen, pet: &Pet, t: f64) {
        let img = &screen.img;
        let dpr = screen.dpr.max(0.1);
        let mut rect = None;
        if t >= pet.env.surface_hold_until && !pet.dragging && img.width > 0 {
            // nur die Spalten der Figur selbst (mit Hut), nicht Begleiter daneben
            let c0 = (((pet.x - screen.view.0) * dpr).floor().max(0.0) as usize).min(img.width);
            let c1 = (((pet.x + pet.dw - screen.view.0) * dpr).ceil().max(0.0) as usize).min(img.width);
            let (mut top, mut bottom, mut left, mut right) = (usize::MAX, 0, usize::MAX, 0);
            for y in 0..img.height {
                let row = y * img.width * 4;
                for x in c0..c1 {
                    if img.data[row + x * 4 + 3] < 128 {
                        continue;
                    }
                    top = top.min(y);
                    bottom = y;
                    left = left.min(x);
                    right = right.max(x);
                }
            }
            if top != usize::MAX {
                let r = |v: f64| (v / dpr).round() as i64;
                rect = Some(format!("{},{},{},{}", r(left as f64), r(top as f64), r((right - left + 1) as f64), r((bottom - top + 1) as f64)));
            }
        }
        let title = format!("Claude Desktop Buddy [flora-surface {}]", rect.as_deref().unwrap_or("none"));
        if window_title(window) != title {
            let wide: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
            unsafe {
                let _ = SetWindowTextW(window, PCWSTR(wide.as_ptr()));
            }
        }
    }

    /// Mauszeiger in DIP relativ zu einem Arbeitsbereich
    fn cursor_in(area: RECT, dpr: f64) -> (f64, f64) {
        let mut p = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut p);
        }
        ((p.x - area.left) as f64 / dpr, (p.y - area.top) as f64 / dpr)
    }

    /// Fenster für die zweite Figur (gleiche Fensterklasse)
    fn create_second_window() -> Option<HWND> {
        unsafe {
            let instance = GetModuleHandleW(None).ok()?;
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
                w!("ClaudeBuddyRust"),
                w!("Claude Desktop Buddy (Rust, zweite Figur)"),
                WS_POPUP,
                0,
                0,
                10,
                10,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .ok()
        }
    }

    /// Einstellungen der zweiten Figur: wie die erste, aber eigener Name; Fenster, Fangen, Trinken und
    /// Pausen-Erinnerungen macht nur die erste
    fn apply_second_settings(pet: &mut Pet, s: &Settings) {
        apply_day_settings(pet, s);
        pet.spiel.catch_on = false;
        pet.spiel.pet_name = s.str_or("name2", "").to_string();
        pet.win.sit_on_windows = false;
        pet.win.window_jumps = false;
        pet.win.parkour_on = false;
        pet.when.drink_on = false;
        pet.when.pauses = false;
        pet.friends.two_pets = true;
        pet.friends.second = true;
        pet.friends.play_together = s.bool_or("zusammenSpielen", true);
    }

    fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
        APP.with(|a| a.try_borrow_mut().ok().and_then(|mut b| b.as_mut().map(f)))
    }

    impl App {
        // ---------- Einstellungsfenster ----------

        fn settings_view(&self) -> Option<einstellungen::View> {
            let s = &self.settings;
            let t = self.now();
            let cat = catalog();
            let entry = cat.iter().find(|c| c.id == s.figur());
            let figure_name = entry.map_or("Claude Desktop Buddy", |c| c.name.as_str()).split(" (").next().unwrap_or("").to_string();
            let name = if s.str_or("name", "").is_empty() { figure_name } else { s.str_or("name", "").to_string() };
            let mood = if s.bool_or("launeAn", true) {
                let v = s.num("laune").unwrap_or(70.0);
                format!("{} ({} %)", stats::mood_word(v), v.round())
            } else {
                String::new()
            };
            let focus = self.focus.map(|(ph, until, round)| {
                let left = ((until - epoch_ms()) / 1000.0).max(0.0).round() as u64;
                format!(
                    "{}: noch {}:{:02} · bis {} · Runde {round}",
                    if ph == Phase::Work { "Fokus" } else { "Pause" },
                    left / 60,
                    left % 60,
                    clock(until)
                )
            });
            let checked = if self.update_checked > 0.0 { format!(" · zuletzt geprüft um {}", clock(self.update_checked)) } else { String::new() };
            Some(einstellungen::View {
                name,
                version: env!("CARGO_PKG_VERSION"),
                mood,
                data: s.data.clone(),
                figure_id: s.figur().to_string(),
                figures: cat.iter().map(|c| (c.id.clone(), c.name.clone())).collect(),
                colors: entry.map(|e| e.farben.clone()).unwrap_or_default(),
                focus,
                timers: self.timers.iter().map(|(at, l)| (l.replace(" sind um", ""), clock(*at))).collect(),
                dnd: self.pet.dnd(t).then(|| clock(s.dnd_until())),
                update: format!("{}{checked}", self.update_text),
                update_ready: self.update_asset.is_some(),
                has_token: self.token().is_some(),
                autostart: autostart_on(),
                overview: buddy_core::uebersicht::overview(s, &day_key()),
                report_copied: self.report_copied,
                weather: self.weather_lines().0,
                weather_more: self.weather_lines().1,
                ball_on: self.pet.ball_on(),
                cc_hooks: umwelt::hooks_installed(),
                cc_error: self.cc_error.clone(),
                rps_last: self.rps_last.clone(),
                colors2: cat.iter().find(|c| c.id == s.str_or("zweiteFigur", "")).map(|e| e.farben.clone()).unwrap_or_default(),
            })
        }

        /// Bilder für das Einstellungsfenster
        fn picture(&self, key: &str) -> Option<Canvas> {
            let s = &self.settings;
            if key.starts_with("figur:aktuell") || key.starts_with("figur:gross") {
                let fig = figure_for(s.figur(), s.farbe(), 1.0);
                let mut fig = fig;
                buddy_core::scene::apply_gold(&mut fig, &gold_list(s));
                let scene = Scene { items: self.pet.items.clone(), ..Scene::plain("idle", false) };
                let scene = if key.ends_with("aktuell") { Scene::plain("idle", false) } else { scene };
                return Some(paint_figure(&fig, &scene));
            }
            if let Some(id) = key.strip_prefix("figur:") {
                return Some(paint_figure(&figure_for(id, "original", 1.0), &Scene::plain("idle", false)));
            }
            if let Some(rest) = key.strip_prefix("teil:") {
                let (name, gold) = rest.split_once(':').unwrap_or((rest, ""));
                let fig = figure_for("claude", "original", 1.0);
                return buddy_core::scene::item_picture(&fig, name, gold == "gold");
            }
            None
        }

        fn settings_action(&mut self, a: einstellungen::Action) {
            use einstellungen::Action as A;
            let t = self.now();
            let cat = catalog();
            self.report_copied = false;
            match a {
                A::Toggle(key) => {
                    let id = match key {
                        "laufen" => Some(ID_WALK),
                        "schwerkraft" => Some(ID_GRAVITY),
                        "mausReaktionen" => Some(ID_MOUSE),
                        "imVollbild" => Some(ID_FULLSCREEN),
                        "trinken" => Some(ID_DRINK),
                        "pausen" => Some(ID_PAUSES),
                        _ => None,
                    };
                    if let Some(id) = id {
                        self.command(id, &cat);
                    } else {
                        let on = self.settings.bool_or(key, default_on(key));
                        self.settings.set(key, json!(!on));
                        apply_day_settings(&mut self.pet, &self.settings);
                        if let Some(sec) = self.second.as_mut() {
                            apply_second_settings(&mut sec.pet, &self.settings);
                        }
                    }
                }
                A::Rauchen(key) => {
                    let id = match key {
                        "selbst" => ID_SMOKE_SELF,
                        "abbrennen" => ID_SMOKE_BURN,
                        _ => ID_SMOKE_HIGH,
                    };
                    self.command(id, &cat);
                }
                A::RauchenOft(k) => {
                    if let Some(i) = RATES.iter().position(|r| r.0 == k) {
                        self.command(ID_SMOKE_RATE + i, &cat);
                    }
                }
                A::Figure(id) => {
                    if let Some(i) = cat.iter().position(|c| c.id == id) {
                        self.command(ID_FIGURE + i, &cat);
                    }
                }
                A::Color(k) => {
                    if let Some(i) = cat.iter().find(|e| e.id == self.settings.figur()).and_then(|e| e.farben.iter().position(|(c, _)| *c == k)) {
                        self.command(ID_COLOR + i, &cat);
                    }
                }
                A::Size(v) => self.set_size(v),
                A::Lively(name) => {
                    let i = ["ruhig", "normal", "lebhaft"].iter().position(|n| *n == name).unwrap_or(0);
                    self.command(ID_LIVELY + i, &cat);
                }
                A::Energy(n) => self.command(ID_ENERGY + n as usize, &cat),
                A::Slot(slot, item) => {
                    self.settings.set(stats::slot_key(slot), item.map_or(serde_json::Value::Null, |i| json!(i)));
                    apply_day_settings(&mut self.pet, &self.settings);
                    einstellungen::forget_pictures();
                }
                A::Gold(item, on) => {
                    let mut off: Vec<String> = self
                        .settings
                        .data
                        .get("goldAus")
                        .and_then(|v| v.as_array())
                        .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                        .unwrap_or_default();
                    off.retain(|g| *g != item);
                    if !on {
                        off.push(item);
                    }
                    self.settings.set("goldAus", json!(off));
                    apply_day_settings(&mut self.pet, &self.settings);
                    einstellungen::forget_pictures();
                }
                A::Feed => self.command(ID_FEED, &cat),
                A::Dnd => self.command(ID_DND, &cat),
                A::Focus => self.command(ID_FOCUS, &cat),
                A::Timer(m) => {
                    if let Some(i) = TIMER_MINUTES.iter().position(|x| *x == m) {
                        self.command(ID_TIMER_MIN + i, &cat);
                    }
                }
                A::CancelTimer(i) => self.command(ID_TIMER_CANCEL + i, &cat),
                A::Ring => self.pet.ring(t),
                A::Autostart => self.command(ID_AUTOSTART, &cat),
                A::Reset => self.command(ID_RESET, &cat),
                A::UpdateCheck => self.update_check(),
                A::UpdateInstall => self.update_install(),
                A::Recap => self.show_recap(),
                A::Report => {
                    self.report_copied = system::copy_text(&self.report());
                    log!("fehlerbericht kopiert");
                }
                A::OpenLog => {
                    if let Some(p) = log::path() {
                        if !p.exists() {
                            log!("log geöffnet");
                        }
                        system::open(&p.to_string_lossy());
                    }
                }
                A::Extra(k) => self.toggle_extra(k),
                A::Ball => self.command(ID_BALL, &cat),
                A::Hoop => self.command(ID_HOOP, &cat),
                A::Rps(you) => self.rps(you, t),
                A::NewsSeen => self.settings.set("gesehenVersion", json!(env!("CARGO_PKG_VERSION"))),
                A::Preview => self.pet.start_preview(t),
                A::WeatherNow => self.weather_refresh(),
                A::SecondFigure(id) => {
                    self.settings.set("zweiteFigur", id.map_or(serde_json::Value::Null, |i| json!(i)));
                    self.settings.set("farbe2", json!("original"));
                    einstellungen::forget_pictures();
                }
                A::Color2(k) => self.settings.set("farbe2", json!(k)),
                A::CcHooks(on) => {
                    self.cc_error = match umwelt::set_hooks(on) {
                        Ok(()) => {
                            log::line(if on { "claude code hooks an" } else { "claude code hooks aus" });
                            String::new()
                        }
                        Err(e) => e,
                    };
                }
                A::Name | A::Name2 | A::Token | A::AskMinutes | A::AskAlarm | A::Birthday | A::Place | A::Quit => {}
            }
            self.kick();
        }

        // ---------- Feiertage & Wetter ----------

        fn set_extra(&mut self, key: &str, value: serde_json::Value) {
            let mut e = self.settings.data.get("extras").cloned().filter(|v| v.is_object()).unwrap_or_else(|| json!({}));
            e[key] = value;
            self.settings.set("extras", e);
            apply_day_settings(&mut self.pet, &self.settings);
        }

        fn toggle_extra(&mut self, key: &str) {
            let on = self.settings.data.get("extras").and_then(|e| e.get(key)).and_then(|v| v.as_bool()).unwrap_or(key != "wetter");
            self.set_extra(key, json!(!on));
            if key == "wetter" {
                if on {
                    self.pet.saison.weather = None;
                } else {
                    self.weather_refresh();
                }
            }
        }

        fn set_birthday(&mut self, text: &str) {
            let text = text.trim();
            let mut parts = text.split('.').map(|p| p.trim().parse::<u32>().ok());
            match (parts.next().flatten(), parts.next().flatten()) {
                (Some(d), Some(m)) if (1..=31).contains(&d) && (1..=12).contains(&m) => {
                    self.set_extra("geburtstagDatum", json!(format!("{d:02}.{m:02}.")))
                }
                _ if text.is_empty() => self.set_extra("geburtstagDatum", json!("")),
                _ => self.balloon("Geburtstag", "Bitte als TT.MM. eingeben, zum Beispiel 17.03."),
            }
        }

        /// Zeile und Zusatz fürs Menü und die Einstellungen
        fn weather_lines(&self) -> (String, String) {
            let e = &self.pet.saison.extras;
            let place = e.ort.as_ref().map(|o| o.name.clone());
            let mut line = place.clone().unwrap_or_else(|| "Kein Ort eingetragen".into());
            let mut more = String::new();
            if let (Some(w), Some(p), true) = (&self.pet.saison.weather, &place, e.wetter) {
                line = w.line(p);
                more = w.more();
            }
            if !self.weather_problem.is_empty() {
                line = self.weather_problem.clone();
            }
            (line, more)
        }

        /// aktuelles Wetter im Hintergrund holen
        fn weather_refresh(&mut self) {
            let Some(place) = self.pet.saison.extras.ort.clone().filter(|_| self.pet.saison.extras.wetter) else { return };
            if self.weather_busy {
                return;
            }
            self.weather_busy = true;
            self.weather_at = epoch_ms();
            let window = self.window.0 as usize;
            std::thread::spawn(move || {
                let r = update::get_text(&buddy_core::wetter::weather_url(&place))
                    .and_then(|json| buddy_core::wetter::parse_weather(&json).ok_or_else(|| "Antwort unverständlich".to_string()));
                if let Ok(mut m) = WEATHER_RESULT.lock() {
                    *m = Some(WeatherMsg::Weather(r));
                }
                unsafe {
                    let _ = PostMessageW(Some(HWND(window as *mut _)), WM_WEATHER, WPARAM(0), LPARAM(0));
                }
            });
        }

        /// Ort suchen (Open-Meteo), danach Wetter einschalten
        fn find_place(&mut self, query: &str) {
            if query.is_empty() {
                return;
            }
            let query = query.to_string();
            let window = self.window.0 as usize;
            std::thread::spawn(move || {
                let r = update::get_text(&buddy_core::wetter::place_url(&query)).map(|json| buddy_core::wetter::parse_place(&json));
                if let Ok(mut m) = WEATHER_RESULT.lock() {
                    *m = Some(WeatherMsg::Place(query, r));
                }
                unsafe {
                    let _ = PostMessageW(Some(HWND(window as *mut _)), WM_WEATHER, WPARAM(0), LPARAM(0));
                }
            });
        }

        fn weather_done(&mut self, msg: WeatherMsg) {
            match msg {
                WeatherMsg::Weather(r) => {
                    self.weather_busy = false;
                    match r {
                        Ok(w) if self.pet.saison.extras.wetter => {
                            self.pet.saison.weather = Some(w);
                            self.weather_problem.clear();
                        }
                        Ok(_) => {}
                        Err(e) => {
                            self.weather_problem = "Wetter gerade nicht erreichbar".into();
                            log!("wetter: {e}");
                        }
                    }
                }
                WeatherMsg::Place(query, Ok(Some(place))) => {
                    self.weather_problem.clear();
                    self.set_extra("ort", json!({ "name": place.name, "lat": place.lat, "lon": place.lon }));
                    self.set_extra("wetter", json!(true));
                    log!("wetter-ort: {}", query.len());
                    self.weather_busy = false;
                    self.weather_refresh();
                }
                WeatherMsg::Place(query, Ok(None)) => self.weather_problem = format!("„{query}“ nicht gefunden"),
                WeatherMsg::Place(_, Err(e)) => {
                    self.weather_problem = "Wetter gerade nicht erreichbar".into();
                    log!("wetter: {e}");
                }
            }
            self.kick();
        }

        // ---------- Updates und Fehlerbericht ----------

        /// Update-Schlüssel aus DPAPI
        fn token(&self) -> Option<String> {
            let blob = buddy_core::update::base64_decode(self.settings.str_or(TOKEN_KEY, ""))?;
            let plain = system::unprotect(&blob)?;
            String::from_utf8(plain).ok().filter(|t| !t.is_empty())
        }

        fn set_token(&mut self, token: &str) {
            if token.is_empty() {
                self.settings.set(TOKEN_KEY, serde_json::Value::Null);
                log!("update-schlüssel gelöscht");
                return;
            }
            match system::protect(token.as_bytes()) {
                Some(blob) => {
                    self.settings.set(TOKEN_KEY, json!(buddy_core::update::base64_encode(&blob)));
                    log!("update-schlüssel gespeichert");
                }
                None => {
                    self.update_text = "Schlüssel ließ sich nicht verschlüsselt speichern.".into();
                    log!("dpapi fehlgeschlagen");
                }
            }
        }

        fn update_check(&mut self) {
            if self.update_busy {
                return;
            }
            self.update_busy = true;
            self.update_checked = epoch_ms();
            self.update_text = "Suche nach Updates …".into();
            let token = self.token();
            // Schlüssel der Electron-Fassung als Ersatz, falls der gespeicherte abgelaufen ist (nur im Speicher)
            let electron = crate::install::electron_token_now().filter(|e| Some(e) != token.as_ref());
            let window = self.window.0 as usize;
            std::thread::spawn(move || {
                let mut r = update::check(token.as_deref());
                if let (update::Check::Key(_), Some(alt)) = (&r, electron) {
                    let second = update::check(Some(&alt));
                    if !matches!(second, update::Check::Key(_)) {
                        log!("update: gespeicherter schlüssel abgelehnt, nehme den der electron-fassung");
                        if let Ok(mut m) = FOUND_TOKEN.lock() {
                            *m = Some(alt);
                        }
                        r = second;
                    }
                }
                if let Ok(mut m) = UPDATE_RESULT.lock() {
                    *m = Some(UpdateMsg::Checked(r));
                }
                unsafe {
                    let _ = PostMessageW(Some(HWND(window as *mut _)), WM_UPDATE, WPARAM(0), LPARAM(0));
                }
            });
        }

        fn update_install(&mut self) {
            let (Some(asset), Some(token)) = (self.update_asset.clone(), self.token()) else { return };
            if self.update_busy {
                return;
            }
            self.update_busy = true;
            self.update_text = "Lade die neue Version …".into();
            let window = self.window.0 as usize;
            std::thread::spawn(move || {
                let r = update::install(&asset, &token);
                if let Ok(mut m) = UPDATE_RESULT.lock() {
                    *m = Some(UpdateMsg::Installed(r));
                }
                unsafe {
                    let _ = PostMessageW(Some(HWND(window as *mut _)), WM_UPDATE, WPARAM(0), LPARAM(0));
                }
            });
        }

        fn update_done(&mut self, msg: UpdateMsg) {
            self.update_busy = false;
            if let Some(t) = FOUND_TOKEN.lock().ok().and_then(|mut m| m.take()) {
                self.set_token(&t);
            }
            match msg {
                UpdateMsg::Checked(update::Check::Current) => {
                    self.update_asset = None;
                    self.update_text = "Auf dem neuesten Stand.".into();
                }
                UpdateMsg::Checked(update::Check::Newer(asset)) => {
                    let when = asset.updated.get(..10).unwrap_or("").to_string();
                    self.update_text = format!("Neue Version vom {when} ist bereit.");
                    if self.update_asset.is_none() {
                        self.balloon("Claude Desktop Buddy", "Eine neue Version ist bereit. Rechtsklick auf die Figur → installieren.");
                    }
                    self.update_asset = Some(asset);
                }
                UpdateMsg::Checked(update::Check::Key(text)) => {
                    self.update_asset = None;
                    self.update_text = text.into();
                }
                UpdateMsg::Checked(update::Check::Failed(e)) => {
                    self.update_text = "Update-Prüfung fehlgeschlagen.".into();
                    log!("update-prüfung: {e}");
                }
                UpdateMsg::Installed(Ok(exe)) => {
                    log!("update installiert, starte neu");
                    self.settings.flush();
                    if std::process::Command::new(&exe).arg("--nach-update").spawn().is_ok() {
                        unsafe { PostQuitMessage(0) };
                    } else {
                        self.update_text = "Update installiert. Bitte neu starten.".into();
                    }
                }
                UpdateMsg::Installed(Err(e)) => {
                    self.update_text = format!("Update fehlgeschlagen: {e}");
                    log!("update: {e}");
                }
            }
            self.settings.flush();
        }

        /// Fehlerbericht: Version, System, wichtige Einstellungen, Ende des Logs (ohne Schlüssel, Fenstertitel, Ort)
        fn report(&self) -> String {
            let s = &self.settings;
            let text = [
                format!("Claude Desktop Buddy {} · Windows {}", env!("CARGO_PKG_VERSION"), system::windows_version()),
                format!(
                    "Figur {} · Farbe {} · Größe {} · Energiesparen {} · lebhaft {} · Update: {}",
                    s.figur(),
                    s.farbe(),
                    s.size(),
                    s.energy(),
                    s.str_or("lebhaft", "ruhig"),
                    self.update_text
                ),
                format!("Speicher {:.0} MB · läuft seit {} min", system::memory_mb(), (self.start.elapsed().as_secs() / 60)),
                String::new(),
                "--- Fehler-Log (Ende) ---".into(),
                log::tail(80),
            ]
            .join("\n");
            buddy_core::update::redact(&text)
        }

        fn now(&self) -> f64 {
            self.start.elapsed().as_secs_f64() * 1000.0
        }
        /// Mauszeiger in DIP relativ zum Arbeitsbereich
        fn cursor(&self) -> (f64, f64) {
            cursor_in(self.area, self.dpr)
        }

        fn tick(&mut self) {
            let t = self.now();
            let dt = ((t - self.last) / 1000.0).clamp(0.0, 0.15);
            self.last = t;
            let (cx, cy) = self.cursor();
            self.pet.pointer_move(cx, cy, t, local_day());
            if self.pet.env.mic_on {
                let level = mikrofon::level();
                self.pet.set_mic_level(level);
                if let Some(sec) = self.second.as_mut() {
                    sec.pet.set_mic_level(level);
                }
            }
            self.pet.update(dt, t);
            self.handle_requests(t);
            self.watch_perch_timer();
            self.tick_second(t, dt);
            self.report_surface(t);
            self.screen.follow(&self.pet);
            self.screen.render(&mut self.pet, t);
            if !self.hidden {
                self.present(t);
            }
            // Zeiger über der Figur: wieder ganz nach vorne (die Taskleiste schiebt sich sonst nach einem Klick darüber)
            if self.pet.over(cx, cy) && t - self.last_raise > 400.0 {
                self.last_raise = t;
                unsafe {
                    let _ = SetWindowPos(self.window, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                }
            }
            // durchklickbar, außer der Zeiger liegt auf der Figur
            let through = !self.pet.holding() && !self.pet.over(cx, cy) && !self.pet.over_gift(cx, cy) && !self.pet.over_ball(cx, cy);
            if through != self.click_through {
                self.click_through = through;
                unsafe {
                    let ex = GetWindowLongPtrW(self.window, GWL_EXSTYLE);
                    let bit = WS_EX_TRANSPARENT.0 as isize;
                    SetWindowLongPtrW(self.window, GWL_EXSTYLE, if through { ex | bit } else { ex & !bit });
                }
            }
            let fps = self.pet.target_fps(t).max(self.second.as_ref().map_or(1, |s| s.pet.target_fps(t))).max(1);
            let interval = (1000 / fps).max(10);
            if interval != self.interval {
                self.interval = interval;
                unsafe {
                    SetTimer(Some(self.window), TICK, interval, None);
                }
            }
        }

        /// Fenster-Beobachtung an- oder abschalten (alle 40 ms, beim harten Energiesparen 250 ms)
        fn watch_perch_timer(&mut self) {
            let id = self.pet.watched_window();
            if id == self.perch_watch.map(|w| w.0) {
                return;
            }
            unsafe {
                match id {
                    Some(id) => {
                        let last = fenster::Windows { area: self.area, dpr: self.dpr }.rect_of(id);
                        self.perch_watch = Some((id, last));
                        SetTimer(Some(self.window), PERCH, if self.pet.opt.energy >= 3 { 250 } else { 40 }, None);
                    }
                    None => {
                        self.perch_watch = None;
                        let _ = KillTimer(Some(self.window), PERCH);
                    }
                }
            }
        }
        /// Fenster unter der Figur bewegt, geschlossen oder minimiert?
        fn watch_perch(&mut self) {
            let Some((id, last)) = self.perch_watch else { return };
            if self.pet.watched_window() != Some(id) {
                self.watch_perch_timer();
                return;
            }
            let now = fenster::Windows { area: self.area, dpr: self.dpr }.rect_of(id);
            if now == last {
                return;
            }
            self.perch_watch = Some((id, now));
            let t = self.now();
            self.pet.on_window(now, t);
            if now.is_none() {
                self.watch_perch_timer();
            }
            self.tick();
        }

        /// Wünsche der Figur ausführen (Stammplatz speichern, Menü, Größe)
        fn handle_requests(&mut self, t: f64) {
            // Ausflug: ganz draußen angekommen, Bildschirm wechseln
            if let Some(side) = self.pet.trip.want_visit.take() {
                let enter = if side == 0 {
                    // drüben links hinaus = daheim von rechts herein
                    let from = self.visit.take().map_or(-1, |v| v.1);
                    -from
                } else if let Some(n) = fenster::neighbors().into_iter().find(|n| n.0 == side) {
                    self.visit = Some((n.1, -side));
                    log::line(if side < 0 { "ausflug links" } else { "ausflug rechts" });
                    -side
                } else {
                    -side // Bildschirm inzwischen weg: wieder hereinlaufen
                };
                self.refresh_area();
                self.pet.enter_from(enter, self.visit.is_some(), t);
            }
            for d in std::mem::take(&mut self.pet.care.want_mood) {
                stats::change_mood(&mut self.settings, d, epoch_ms());
                self.pet.care.mood_value = self.settings.num("laune").unwrap_or(70.0);
            }
            if std::mem::take(&mut self.pet.gift.want_open) {
                let mut seed = epoch_ms() as u64 | 1;
                let rand = move || {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    (seed >> 11) as f64 / (1u64 << 53) as f64
                };
                let got = stats::open_gift(&mut self.settings, &day_key(), epoch_ms(), rand);
                let (item, golden) = got.map_or((None, false), |g| (g.0, g.1));
                self.pet.on_gift(item, golden, t);
                if got.is_some_and(|g| g.2) {
                    // Gold-Variante: Farben gleich umstellen
                    self.pet.set_gold(gold_list(&self.settings), self.settings.figure());
                    einstellungen::forget_pictures();
                }
                self.pet.care.mood_value = self.settings.num("laune").unwrap_or(70.0);
            }
            for key in std::mem::take(&mut self.pet.care.want_stat) {
                if stats::count_stat(&mut self.settings, key, &day_key()) {
                    self.pet.celebrate_badge(t);
                }
            }
            if let Some((x, bottom)) = self.pet.save_home.take() {
                self.settings.set("homeX", json!(x));
                self.settings.set("homeBottom", bottom.map_or(serde_json::Value::Null, |b| json!(b)));
            }
            if let Some(size) = self.pet.want_size.take() {
                self.set_size(size);
            }
            if self.pet.spiel.want_wide.take().is_some() {
                self.screen = self.make_screen();
            }
            if std::mem::take(&mut self.pet.want_menu) {
                // Rechtsklick auf die Figur: Einstellungen auf der Startseite (wie in Electron)
                unsafe {
                    let _ = PostMessageW(Some(self.window), WM_SETTINGS, WPARAM(1), LPARAM(0));
                }
            }
            let _ = t;
        }

        /// Fensterbild: normal klein, beim Ballspiel ein breiter Streifen
        fn make_screen(&self) -> Screen {
            if self.pet.ball_on() { Screen::new_wide(self.pet.opt.size, self.dpr, self.pet.area_w) } else { Screen::new(self.pet.opt.size, self.dpr) }
        }

        fn set_size(&mut self, size: f64) {
            self.settings.set("groesse", json!(size));
            let fig = figure_for(self.settings.figur(), self.settings.farbe(), size);
            if fig.key != self.pet.fig.key {
                self.pet.set_figure(fig);
            }
            self.pet.set_size(size);
            self.screen = self.make_screen();
            self.sync_second();
        }

        // ---------- Beobachter ----------

        /// Ereignis eines Beobachters an beide Figuren
        fn on_env(&mut self, ev: umwelt::Event) {
            let t = self.now();
            let main_id = (self.window.0 as usize).to_string();
            let second_id = self.second.as_ref().map(|s| (s.window.0 as usize).to_string());
            if let umwelt::Event::ClaudeDone(_) = ev {
                stats::trait_point(&mut self.settings, "fleiss", 2.0, &day_key());
            }
            let each = |pet: &mut Pet, id: &str| match &ev {
                umwelt::Event::Claude(c) => pet.on_claude(*c, t),
                umwelt::Event::ClaudeDone(ms) => pet.claude_done(*ms, t),
                umwelt::Event::Desktop => pet.desktop_file(t),
                umwelt::Event::Download => pet.download_done(t),
                umwelt::Event::Messy(n) => pet.on_messy(*n, t),
                umwelt::Event::Flora(w, map) => {
                    let (snow, leaves) = map.get(id).copied().unwrap_or((0.0, 0.0));
                    pet.on_flora(w, snow, leaves, t);
                }
            };
            each(&mut self.pet, &main_id);
            if let (Some(sec), Some(id)) = (self.second.as_mut(), second_id) {
                each(&mut sec.pet, &id);
            }
        }

        /// zurück am PC: Wiedersehensfreude je nach Abwesenheit
        /// Schere, Stein, Papier: Figur wählt zufällig, Spielstand und Laune wie in Electron
        fn rps(&mut self, you: u8, t: f64) {
            use std::hash::{BuildHasher, Hasher};
            let pick = (std::collections::hash_map::RandomState::new().build_hasher().finish() % 3) as u8;
            let result = buddy_core::pet::rps_result(you, pick);
            let key = match result {
                1 => "du",
                -1 => "buddy",
                _ => "gleich",
            };
            let mut score = self.settings.data.get("schnick").cloned().unwrap_or_else(|| json!({ "du": 0, "buddy": 0, "gleich": 0 }));
            let n = score.get(key).and_then(|n| n.as_u64()).unwrap_or(0) + 1;
            score[key] = json!(n);
            self.settings.set("schnick", score);
            let names = ["Schere", "Stein", "Papier"];
            let pet_name = self.settings.str_or("name", "");
            let pet_name = if pet_name.is_empty() { "Buddy".to_string() } else { pet_name.to_string() };
            let outcome = match result {
                1 => "Du gewinnst!",
                -1 => "Verloren!",
                _ => "Unentschieden",
            };
            self.rps_last = format!("Du: {} · {pet_name}: {} – {outcome}", names[you as usize % 3], names[pick as usize]);
            self.pet.play_rps(you, pick, t);
            if result != -1 {
                stats::change_mood(&mut self.settings, 2.0, epoch_ms());
            }
        }

        fn welcome(&mut self) {
            let away = if self.away_since > 0.0 { epoch_ms() - self.away_since } else { 0.0 };
            self.away_since = 0.0;
            let t = self.now();
            self.pet.on_welcome(away, t);
            if let Some(sec) = self.second.as_mut() {
                sec.pet.on_welcome(away, t);
            }
            self.kick();
        }

        /// Für DesktopFlora: sichtbarer Umriss der Figur im Fenstertitel (höchstens 5-mal pro Sekunde)
        fn report_surface(&mut self, t: f64) {
            if t - self.surface_at < 200.0 {
                return;
            }
            self.surface_at = t;
            set_surface_title(self.window, &self.screen, &self.pet, t);
            if let Some(sec) = &self.second {
                set_surface_title(sec.window, &sec.screen, &sec.pet, t);
            }
        }

        // ---------- Zweite Figur ----------

        /// zweite Figur an- oder ausschalten, Figur, Farbe, Größe und Schalter übernehmen
        fn sync_second(&mut self) {
            let want = self.settings.str_or("zweiteFigur", "").to_string();
            let cat = catalog();
            if want.is_empty() || !cat.iter().any(|c| c.id == want) {
                if let Some(sec) = self.second.take() {
                    SECOND_WINDOW.store(0, std::sync::atomic::Ordering::Relaxed);
                    unsafe {
                        if let Some(su) = sec.surface {
                            SelectObject(su.dc, su.old);
                            let _ = DeleteObject(HGDIOBJ(su.bitmap.0));
                            let _ = DeleteDC(su.dc);
                        }
                        let _ = DestroyWindow(sec.window);
                    }
                }
                self.pet.friends.two_pets = false;
                return;
            }
            let farbe = self.settings.str_or("farbe2", "original").to_string();
            let size = self.settings.size();
            let sig = format!("{want}|{farbe}|{size}");
            let t = self.now();
            if self.second.is_none() {
                let Some(window) = create_second_window() else { return };
                SECOND_WINDOW.store(window.0 as isize, std::sync::atomic::Ordering::Relaxed);
                let area = work_area();
                let dpr = fenster::dpr_of(&area).unwrap_or(self.dpr);
                let (aw, ah) = ((area.right - area.left) as f64 / dpr, (area.bottom - area.top) as f64 / dpr);
                let mut opt = self.settings.options();
                opt.on_battery = self.pet.opt.on_battery;
                let home = self.settings.num("home2X");
                let mut pet = Pet::new(figure_for(&want, &farbe, size), opt, aw, ah, home, None, t, epoch_ms() as u64 ^ 0x9e37_79b9);
                if home.is_none() {
                    // neben der ersten Figur
                    pet.x = (pet.x - pet.dw - 60.0 * size.max(0.6)).max(0.0);
                    pet.home_x = pet.x;
                }
                pet.hour = self.pet.hour;
                pet.saison.date = self.pet.saison.date;
                pet.saison.started = self.pet.saison.started;
                pet.saison.weather = self.pet.saison.weather.clone();
                let screen = Screen::new(size, dpr);
                self.second = Some(Second {
                    window,
                    pet,
                    screen,
                    surface: None,
                    labels: crate::label::Labels::new(),
                    click_through: true,
                    area,
                    dpr,
                    sig: sig.clone(),
                });
                unsafe {
                    let _ = ShowWindow(window, if self.hidden { SW_HIDE } else { SW_SHOWNOACTIVATE });
                }
            }
            let Some(sec) = self.second.as_mut() else { return };
            if sec.sig != sig {
                sec.sig = sig;
                sec.pet.set_figure(figure_for(&want, &farbe, size));
                sec.pet.set_size(size);
                sec.screen = Screen::new(size, sec.dpr);
            }
            let on_battery = sec.pet.opt.on_battery;
            sec.pet.opt = self.settings.options();
            sec.pet.opt.on_battery = on_battery;
            sec.pet.dnd_until = self.pet.dnd_until;
            apply_second_settings(&mut sec.pet, &self.settings);
            self.pet.friends.two_pets = true;
            self.pet.friends.play_together = self.settings.bool_or("zusammenSpielen", true);
        }

        /// zweite Figur: bewegen, malen, Zustand mit der ersten tauschen, Wünsche erfüllen
        fn tick_second(&mut self, t: f64, dt: f64) {
            let Some(sec) = self.second.as_mut() else { return };
            let (cx, cy) = cursor_in(sec.area, sec.dpr);
            sec.pet.pointer_move(cx, cy, t, local_day());
            sec.pet.update(dt, t);
            // einander Bescheid geben, gemeinsames Spiel weiterreichen
            if t - self.friend_at > FRIEND_EVERY {
                self.friend_at = t;
                let (mine, other) = (self.pet.friend_state(t), sec.pet.friend_state(t));
                // auf Ausflug: die andere ist nicht da
                if self.visit.is_none() {
                    self.pet.on_friend(other, t);
                    sec.pet.on_friend(mine, t);
                }
            }
            if let Some(plan) = self.pet.friends.want_duo.take() {
                sec.pet.play_duo(plan, false, t);
            }
            sec.pet.friends.want_duo = None;
            if let Some((x, _)) = sec.pet.save_home.take() {
                self.settings.set("home2X", json!(x));
            }
            for d in std::mem::take(&mut sec.pet.care.want_mood) {
                stats::change_mood(&mut self.settings, d, epoch_ms());
            }
            let mood = self.settings.num("laune").unwrap_or(70.0);
            sec.pet.care.mood_value = mood;
            self.pet.care.mood_value = mood;
            for key in std::mem::take(&mut sec.pet.care.want_stat) {
                if stats::count_stat(&mut self.settings, key, &day_key()) {
                    sec.pet.celebrate_badge(t);
                }
            }
            let want_size = sec.pet.want_size.take();
            if sec.pet.spiel.want_wide.take().is_some() {
                sec.screen = if sec.pet.ball_on() {
                    Screen::new_wide(sec.pet.opt.size, sec.dpr, sec.pet.area_w)
                } else {
                    Screen::new(sec.pet.opt.size, sec.dpr)
                };
            }
            let menu = std::mem::take(&mut sec.pet.want_menu);
            sec.screen.follow(&sec.pet);
            sec.screen.render(&mut sec.pet, t);
            if !self.hidden {
                present_layered(sec.window, &sec.screen, &mut sec.surface, &mut sec.labels, &sec.pet, (sec.area, sec.dpr), t);
            }
            let through = !sec.pet.holding() && !sec.pet.over(cx, cy) && !sec.pet.over_ball(cx, cy);
            if through != sec.click_through {
                sec.click_through = through;
                unsafe {
                    let ex = GetWindowLongPtrW(sec.window, GWL_EXSTYLE);
                    let bit = WS_EX_TRANSPARENT.0 as isize;
                    SetWindowLongPtrW(sec.window, GWL_EXSTYLE, if through { ex | bit } else { ex & !bit });
                }
            }
            if let Some(size) = want_size {
                self.set_size(size);
            }
            if menu {
                unsafe {
                    let _ = PostMessageW(Some(self.window), WM_SETTINGS, WPARAM(1), LPARAM(0));
                }
            }
        }

        /// Figur unter dem Fenster einer Maus-Nachricht, mit dem Zeiger in ihrem Arbeitsbereich
        fn target(&mut self, window: HWND) -> (&mut Pet, f64, f64) {
            match self.second.as_mut() {
                Some(sec) if sec.window == window => {
                    let (x, y) = cursor_in(sec.area, sec.dpr);
                    (&mut sec.pet, x, y)
                }
                _ => {
                    let (x, y) = cursor_in(self.area, self.dpr);
                    (&mut self.pet, x, y)
                }
            }
        }

        fn kick(&mut self) {
            self.sync_second();
            unsafe {
                SetTimer(Some(self.window), TICK, 1, None);
            }
            self.interval = 1;
        }

        fn present(&mut self, t: f64) {
            present_layered(self.window, &self.screen, &mut self.surface, &mut self.labels, &self.pet, (self.area, self.dpr), t);
        }

        /// Spiel, Video oder Präsentation im Vollbild: Figur ausblenden (außer „Auch im Vollbild zeigen“)
        /// jede Sekunde: Programm im Vordergrund, Zeit am PC, Tagesbilanz
        fn watch_apps(&mut self) {
            let t = self.now();
            let fg = unsafe { GetForegroundWindow() };
            if fg != self.window && !fg.is_invalid() {
                let title = window_title(fg);
                let cat = classify(&title, self.full);
                if cat != self.pet.day.app || self.full != self.pet.day.app_full {
                    self.pet.set_app(cat, self.full, t);
                }
                if title != self.fg_title {
                    self.fg_title = title;
                    self.pet.app_switch(t);
                }
            }
            let dt = if self.pc_tick > 0.0 { ((t - self.pc_tick) / 1000.0).min(30.0) } else { 0.0 };
            self.pc_tick = t;
            let day = day_key();
            stats::add_pc_time(&mut self.settings, &day, self.pet.day.app, dt, idle_secs());
            if let Some(text) = stats::due_summary(&mut self.settings, &day, local_hour()) {
                self.pet.show_summary(&text, t);
                self.kick();
            }
            // Wochenrückblick: Sonntag ab 18 Uhr oder, falls verpasst, Montag bis Mittwoch, einmal pro Woche
            let today = uebersicht::day_number(&day).unwrap_or(0);
            if let Some(sunday) = uebersicht::recap_sunday(today, local_hour() as u32) {
                let key = uebersicht::day_key_of(sunday);
                if self.settings.bool_or("plaudern", false) && self.settings.data.get("rueckblick").and_then(|v| v.as_str()) != Some(key.as_str()) {
                    self.settings.set("rueckblick", serde_json::json!(key));
                    self.show_recap();
                }
            }
        }

        fn show_recap(&mut self) {
            let today = uebersicht::day_number(&day_key()).unwrap_or(0);
            let lines = uebersicht::week_lines(&self.settings, today);
            let name = self.settings_view().map_or_else(|| "Buddy".to_string(), |v| v.name);
            self.balloon(&format!("Wochenrückblick mit {name}"), &lines.join("\n"));
            let t = self.now();
            self.pet.celebrate_badge(t);
            self.kick();
            log!("wochenrückblick");
        }

        fn on_key(&mut self) {
            let t = self.now();
            let day = local_day();
            self.pet.on_key(t, day);
            if let Some(sec) = self.second.as_mut() {
                sec.pet.on_key(t, day);
            }
            for ev in stats::count_key(&mut self.settings, &day_key()) {
                match ev {
                    KeyEvent::Badge(_) => self.pet.celebrate_badge(t),
                    KeyEvent::Record => self.pet.react("cheer", t),
                }
            }
            if self.pet.day.stack_keys.is_multiple_of(25) {
                self.save_stack();
            }
            self.kick();
        }

        fn save_stack(&mut self) {
            self.settings.set_later("dosenturm", json!({ "day": self.pet.day.stack_day, "keys": self.pet.day.stack_keys }));
        }

        fn watch_fullscreen(&mut self) {
            let full = unsafe { SHQueryUserNotificationState() }.is_ok_and(|q| q.0 == 2 || q.0 == 3 || q.0 == 4);
            self.full = full;
            let hide = full && !self.settings.flag("imVollbild");
            if hide == self.hidden {
                return;
            }
            self.hidden = hide;
            unsafe {
                let _ = ShowWindow(self.window, if hide { SW_HIDE } else { SW_SHOWNOACTIVATE });
                if let Some(sec) = &self.second {
                    let _ = ShowWindow(sec.window, if hide { SW_HIDE } else { SW_SHOWNOACTIVATE });
                }
            }
        }

        /// Bildschirm oder Skalierung geändert
        fn refresh_area(&mut self) {
            let near = fenster::neighbors();
            self.pet.trip.neighbors = near.iter().map(|n| n.0).collect();
            // auf Ausflug: Bildschirm drüben noch da?
            if let Some((_, from)) = self.visit {
                let side = -from;
                match near.iter().find(|n| n.0 == side) {
                    Some(n) => self.visit = Some((n.1, from)),
                    None => {
                        self.visit = None;
                        let t = self.now();
                        self.pet.enter_from(1, false, t);
                    }
                }
            }
            self.area = self.visit.map_or_else(work_area, |v| v.0);
            if let Some(dpr) = fenster::dpr_of(&self.area) {
                self.dpr = dpr;
            } else {
                let dpi = unsafe { GetDpiForWindow(self.window) };
                if dpi > 0 {
                    self.dpr = dpi as f64 / 96.0;
                }
            }
            let (aw, ah) = ((self.area.right - self.area.left) as f64 / self.dpr, (self.area.bottom - self.area.top) as f64 / self.dpr);
            self.pet.set_area(aw, ah);
            self.pet.win.desk = Some(Box::new(fenster::Windows { area: self.area, dpr: self.dpr }));
            self.screen = self.make_screen();
            if let Some(sec) = self.second.as_mut() {
                sec.area = work_area();
                sec.dpr = fenster::dpr_of(&sec.area).unwrap_or(self.dpr);
                sec.pet.set_area((sec.area.right - sec.area.left) as f64 / sec.dpr, (sec.area.bottom - sec.area.top) as f64 / sec.dpr);
                sec.screen = if sec.pet.ball_on() {
                    Screen::new_wide(sec.pet.opt.size, sec.dpr, sec.pet.area_w)
                } else {
                    Screen::new(sec.pet.opt.size, sec.dpr)
                };
            }
        }

        // ---------- Tray ----------
        fn tray_data(&self) -> NOTIFYICONDATAW {
            let mut nid = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: self.window,
                uID: 1,
                uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
                uCallbackMessage: WM_TRAY,
                hIcon: self.icon,
                ..Default::default()
            };
            for (d, c) in nid.szTip.iter_mut().zip("Claude Desktop Buddy".encode_utf16()) {
                *d = c;
            }
            nid
        }
        fn add_tray(&mut self) {
            self.make_icon();
            unsafe {
                let _ = Shell_NotifyIconW(NIM_ADD, &self.tray_data());
            }
        }
        fn remove_tray(&mut self) {
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &self.tray_data());
            }
        }
        /// Tray-Symbol aus der Figur (32 × 32)
        fn make_icon(&mut self) {
            let fig = &self.pet.fig;
            let scene = Scene::plain("idle", false);
            let sprite = paint_figure(fig, &scene);
            let pad = fig.pad.max(0) as usize;
            let mut body = Canvas::new(fig.width, fig.height);
            for y in 0..fig.height {
                for x in 0..fig.width {
                    let c = sprite.get((x + pad) as i32, (y + pad) as i32);
                    if c[3] > 0 {
                        body.set(x as i32, y as i32, [c[0], c[1], c[2]]);
                    }
                }
            }
            const N: usize = 32;
            let k = (N as f64 / fig.width.max(fig.height) as f64).min(1e9);
            let (w, h) = ((fig.width as f64 * k).round() as usize, (fig.height as f64 * k).round() as usize);
            let (ox, oy) = ((N - w.min(N)) / 2, (N - h.min(N)) / 2);
            let mut px = vec![0u8; N * N * 4];
            for y in 0..h.min(N) {
                for x in 0..w.min(N) {
                    let step = 1.0 / k;
                    let c = if step > 1.0 {
                        body.average((x as f64 + 0.5) * step, (y as f64 + 0.5) * step, step, step)
                    } else {
                        body.get(((x as f64 + 0.5) * step) as i32, ((y as f64 + 0.5) * step) as i32)
                    };
                    let i = ((y + oy) * N + x + ox) * 4;
                    let a = c[3] as u32;
                    px[i] = (c[2] as u32 * a / 255) as u8;
                    px[i + 1] = (c[1] as u32 * a / 255) as u8;
                    px[i + 2] = (c[0] as u32 * a / 255) as u8;
                    px[i + 3] = c[3];
                }
            }
            unsafe {
                let color = CreateBitmap(N as i32, N as i32, 1, 32, Some(px.as_ptr().cast()));
                let mask_bits = [0u8; N * N / 8];
                let mask = CreateBitmap(N as i32, N as i32, 1, 1, Some(mask_bits.as_ptr().cast()));
                let info = ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
                if let Ok(icon) = CreateIconIndirect(&info) {
                    if !self.icon.is_invalid() {
                        let _ = DestroyIcon(self.icon);
                    }
                    self.icon = icon;
                }
                let _ = DeleteObject(HGDIOBJ(color.0));
                let _ = DeleteObject(HGDIOBJ(mask.0));
            }
        }

        // ---------- Menü ----------
        fn show_menu(&mut self) {
            let t = self.now();
            let s = &self.settings;
            let cat = catalog();
            unsafe {
                let Ok(menu) = CreatePopupMenu() else { return };
                let item = |m: HMENU, id: usize, text: &str, checked: bool| {
                    let flags = if checked { MF_STRING | MF_CHECKED } else { MF_STRING };
                    let _ = AppendMenuW(m, flags, id, &HSTRING::from(text));
                };
                let sub = |m: HMENU, text: &str, child: HMENU| {
                    let _ = AppendMenuW(m, MF_POPUP, child.0 as usize, &HSTRING::from(text));
                };
                let sep = |m: HMENU| {
                    let _ = AppendMenuW(m, MF_SEPARATOR, 0, PCWSTR::null());
                };
                let current = cat.iter().find(|c| c.id == s.figur());
                let figure = current.map_or("Claude Desktop Buddy", |c| c.name.as_str());
                let name = if s.str_or("name", "").is_empty() { figure.to_string() } else { format!("{} ({figure})", s.str_or("name", "")) };
                let title = if s.bool_or("launeAn", true) { format!("{name} · {}", stats::mood_word(s.num("laune").unwrap_or(70.0))) } else { name };
                let _ = AppendMenuW(menu, MF_STRING | MF_GRAYED, 1, &HSTRING::from(title));
                sep(menu);
                item(menu, ID_FEED, "Füttern", false);
                item(menu, ID_BALL, if self.pet.ball_on() { "Ball wegräumen" } else { "Ball zum Spielen" }, false);
                let focus_text = match self.focus {
                    Some((ph, until, round)) => {
                        format!("{} bis {} · Runde {round} – beenden", if ph == Phase::Work { "Fokus" } else { "Pause" }, clock(until))
                    }
                    None => "Fokus-Timer (25 Min.)".into(),
                };
                item(menu, ID_FOCUS, &focus_text, self.focus.is_some());
                if let Ok(m) = CreatePopupMenu() {
                    for (i, min) in TIMER_MINUTES.iter().enumerate() {
                        item(m, ID_TIMER_MIN + i, &format!("In {}", pt::minutes_text(*min)), false);
                    }
                    item(m, ID_ASK_MIN, "Eigene Minuten …", false);
                    item(m, ID_ASK_ALARM, "Wecker stellen …", false);
                    if !self.timers.is_empty() {
                        sep(m);
                        for (i, (at, label)) in self.timers.iter().enumerate() {
                            item(
                                m,
                                ID_TIMER_CANCEL + i,
                                &format!("{} – klingelt um {} (abbrechen)", label.replace(" sind um", ""), clock(*at)),
                                false,
                            );
                        }
                    }
                    sep(m);
                    item(m, ID_DRINK, "Trinken-Erinnerung", s.bool_or("trinken", true));
                    item(m, ID_PAUSES, "Pausen-Erinnerung", s.bool_or("pausen", true));
                    item(m, ID_RING_DEMO, "Klingeln kurz zeigen", false);
                    let title = match self.timers.first() {
                        Some((at, _)) => format!("Erinnerung (nächste um {})", clock(*at)),
                        None => "Erinnerung / Wecker".into(),
                    };
                    sub(menu, &title, m);
                }
                if let Ok(m) = CreatePopupMenu() {
                    let owned: Vec<String> = s
                        .data
                        .get("sammlung")
                        .and_then(|v| v.as_array())
                        .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                        .unwrap_or_default();
                    for (si, (slot, label)) in SLOTS.iter().enumerate() {
                        let Ok(sm) = CreatePopupMenu() else { continue };
                        let key = stats::slot_key(slot);
                        let now = s.str_or(key, "");
                        item(sm, ID_SLOT_NONE + si, "Nichts", now.is_empty());
                        let all = buddy_core::scene::ITEMS.iter().filter(|i| i.2 == *slot).count();
                        let mut mine = 0;
                        for (ii, it) in buddy_core::scene::ITEMS.iter().enumerate() {
                            if it.2 == *slot && owned.iter().any(|o| o == it.0) {
                                mine += 1;
                                item(sm, ID_ITEM + ii, it.1, now == it.0);
                            }
                        }
                        let name = buddy_core::scene::ITEMS.iter().find(|i| i.0 == now).map_or("nichts", |i| i.1);
                        sub(m, &format!("{label}: {name}   ({mine}/{all})"), sm);
                    }
                    sub(menu, "Zubehör", m);
                }
                if let Ok(m) = CreatePopupMenu() {
                    let r = s.data.get("rauchen").cloned().unwrap_or_default();
                    let on = |k: &str| r.get(k).and_then(|v| v.as_bool()) != Some(false);
                    item(m, ID_SMOKE_SELF, "Raucht von selbst", on("selbst"));
                    let rate = r.get("oft").and_then(|v| v.as_str()).unwrap_or("normal").to_string();
                    for (i, (k, label, _)) in RATES.iter().enumerate() {
                        item(m, ID_SMOKE_RATE + i, &format!("   {label}"), rate == *k);
                    }
                    item(m, ID_SMOKE_BURN, "Zigarette brennt ab", on("abbrennen"));
                    item(m, ID_SMOKE_HIGH, "Wirkung (rote Augen, Heißhunger)", on("effekt"));
                    sub(menu, "Rauchen", m);
                }
                if let Ok(m) = CreatePopupMenu() {
                    let e = buddy_core::kalender::Extras::from_settings(s);
                    let ex = s.data.get("extras").cloned().unwrap_or_default();
                    let on = |k: &str| ex.get(k).and_then(|v| v.as_bool()).unwrap_or(k != "wetter");
                    for (i, (k, label)) in EXTRA_LABELS.iter().enumerate() {
                        if *k == "wetter" {
                            let label = if e.geburtstag_datum.is_empty() {
                                "Geburtstag eintragen …".to_string()
                            } else {
                                format!("Geburtstag ändern … ({})", e.geburtstag_datum)
                            };
                            item(m, ID_BIRTHDAY, &label, false);
                            sep(m);
                        }
                        item(m, ID_EXTRA + i, label, on(k));
                        if *k == "wetter" {
                            let (line, more) = self.weather_lines();
                            let _ = AppendMenuW(m, MF_STRING | MF_GRAYED, 1, &HSTRING::from(line.as_str()));
                            if !more.is_empty() {
                                let _ = AppendMenuW(m, MF_STRING | MF_GRAYED, 1, &HSTRING::from(more.as_str()));
                                item(m, ID_WEATHER_NOW, "Wetter jetzt aktualisieren", false);
                            }
                            item(m, ID_PLACE, if e.ort.is_some() { "Ort ändern …" } else { "Ort eintragen …" }, false);
                        }
                    }
                    sep(m);
                    item(m, ID_PREVIEW, "Extras kurz zeigen", false);
                    sub(menu, "Feiertage & Wetter", m);
                }
                sep(menu);
                if let Ok(m) = CreatePopupMenu() {
                    for (i, c) in cat.iter().enumerate() {
                        item(m, ID_FIGURE + i, &c.name, c.id == s.figur());
                    }
                    sub(menu, "Figur", m);
                }
                if let (Some(c), Ok(m)) = (current, CreatePopupMenu()) {
                    for (i, (k, label)) in c.farben.iter().enumerate() {
                        item(m, ID_COLOR + i, label, k == s.farbe());
                    }
                    sub(menu, if c.farben.len() > 7 || c.farben.first().is_some_and(|f| f.1 != "Original") { "Sorte" } else { "Farbe" }, m);
                }
                if let Ok(m) = CreatePopupMenu() {
                    for (i, v) in SIZE_PRESETS.iter().enumerate() {
                        item(m, ID_SIZE + i, &format!("{} %", (v * 100.0).round()), (v - s.size()).abs() < 0.001);
                    }
                    sub(menu, &format!("Größe ({} %)", (s.size() * 100.0).round()), m);
                }
                if let Ok(m) = CreatePopupMenu() {
                    for (i, l) in [Lively::Ruhig, Lively::Normal, Lively::Lebhaft].iter().enumerate() {
                        let name = lively_name(*l);
                        let label = format!("{}{}", name[..1].to_uppercase(), &name[1..]);
                        item(m, ID_LIVELY + i, &label, s.lively() == *l);
                    }
                    sub(menu, "Wie lebhaft", m);
                }
                if let Ok(m) = CreatePopupMenu() {
                    for (i, label) in ["Aus", "Leicht", "Mittel", "Hart"].iter().enumerate() {
                        item(m, ID_ENERGY + i, label, s.energy() as usize == i);
                    }
                    sub(menu, "Energiesparen", m);
                }
                item(menu, ID_GRAVITY, "Schwerkraft", self.pet.opt.gravity);
                item(menu, ID_WALK, "Läuft herum", self.pet.opt.walking);
                item(menu, ID_MOUSE, "Reagiert auf die Maus", self.pet.opt.mouse_reactions);
                item(menu, ID_FULLSCREEN, "Auch im Vollbild zeigen", s.flag("imVollbild"));
                sep(menu);
                let dnd = self.pet.dnd(t);
                item(menu, ID_DND, if dnd { "Nicht stören – aufheben" } else { "Nicht stören (1 Stunde)" }, dnd);
                item(menu, ID_AUTOSTART, "Mit Windows starten", autostart_on());
                item(menu, ID_RESET, "Zurück an den Platz", false);
                sep(menu);
                if self.update_asset.is_some() {
                    item(menu, ID_UPDATE_INSTALL, "Neue Version installieren und neu starten", false);
                }
                item(menu, ID_STATS, "Tagesbilanz ansehen", false);
                item(menu, ID_SETTINGS, "Einstellungen …", false);
                sep(menu);
                item(menu, ID_QUIT, "Beenden", false);
                let mut p = POINT::default();
                let _ = GetCursorPos(&mut p);
                let _ = SetForegroundWindow(self.window);
                let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, p.x, p.y, None, self.window, None).0 as usize;
                let _ = PostMessageW(Some(self.window), WM_NULL, WPARAM(0), LPARAM(0));
                let _ = DestroyMenu(menu);
                if cmd != 0 {
                    self.command(cmd, &cat);
                }
            }
        }

        /// Meldung am Taskleisten-Symbol
        fn balloon(&self, title: &str, text: &str) {
            let mut nid = self.tray_data();
            nid.uFlags |= NIF_INFO;
            nid.dwInfoFlags = NIIF_INFO;
            for (d, c) in nid.szInfoTitle.iter_mut().zip(title.encode_utf16().take(63)) {
                *d = c;
            }
            for (d, c) in nid.szInfo.iter_mut().zip(text.encode_utf16().take(255)) {
                *d = c;
            }
            unsafe {
                let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
            }
        }

        fn add_timer(&mut self, at: f64, label: String) {
            self.timers.push((at, label));
            self.timers.sort_by(|a, b| a.0.total_cmp(&b.0));
        }

        /// jede Sekunde: fällige Erinnerungen klingeln lassen, Fokus-Phase wechseln
        fn check_timers(&mut self) {
            let now = epoch_ms();
            let t = self.now();
            while self.timers.first().is_some_and(|x| x.0 <= now) {
                let (_, label) = self.timers.remove(0);
                self.pet.ring(t);
                self.balloon("Claude Desktop Buddy", &label);
                self.kick();
            }
            if let Some((phase, until, round)) = self.focus
                && until <= now
            {
                let done = phase == Phase::Work;
                let text = if done {
                    stats::trait_point(&mut self.settings, "fleiss", 4.0, &day_key());
                    format!("Runde {round} geschafft – {} Minuten Pause.", pt::phase_minutes(Phase::Break, round))
                } else {
                    "Pause vorbei – weiter geht’s.".to_string()
                };
                self.balloon("Fokus-Timer", &text);
                if done {
                    self.focus_phase(Phase::Break, round, FocusEvent::Done, 0.0);
                } else {
                    self.focus_phase(Phase::Work, round + 1, FocusEvent::Resume, 0.0);
                }
            }
        }

        fn focus_phase(&mut self, phase: Phase, round: u32, event: FocusEvent, until: f64) {
            let now = epoch_ms();
            let until = if until > 0.0 { until } else { now + pt::phase_minutes(phase, round) * 60000.0 };
            self.focus = Some((phase, until, round));
            let name = if phase == Phase::Work { "arbeit" } else { "pause" };
            self.settings.set("fokus", json!({ "phase": name, "runde": round, "until": until }));
            let t = self.now();
            self.pet.on_focus(Some((phase, t + (until - now), round)), event, t);
            self.kick();
        }

        /// nach dem Start: laufenden Fokus weiterführen (abgelaufen, während das Programm zu war: beenden)
        fn focus_restore(&mut self) {
            let Some(f) = self.settings.data.get("fokus").cloned().filter(|f| f.is_object()) else { return };
            let phase = match f.get("phase").and_then(|v| v.as_str()) {
                Some("arbeit") => Some(Phase::Work),
                Some("pause") => Some(Phase::Break),
                _ => None,
            };
            let until = f.get("until").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let round = f.get("runde").and_then(|v| v.as_u64()).unwrap_or(1).max(1) as u32;
            match phase {
                Some(p) if until > epoch_ms() => self.focus_phase(p, round, FocusEvent::Restore, until),
                _ => self.settings.set("fokus", serde_json::Value::Null),
            }
        }

        fn focus_toggle(&mut self) {
            if self.focus.take().is_some() {
                self.settings.set("fokus", serde_json::Value::Null);
                let t = self.now();
                self.pet.on_focus(None, FocusEvent::Stop, t);
                return;
            }
            self.focus_phase(Phase::Work, 1, FocusEvent::Start, 0.0);
        }

        fn command(&mut self, cmd: usize, cat: &[buddy_core::settings::CatalogEntry]) {
            let t = self.now();
            match cmd {
                c if (ID_FIGURE..ID_FIGURE + cat.len()).contains(&c) => {
                    let id = cat[c - ID_FIGURE].id.clone();
                    self.settings.set("figur", json!(id));
                    // Farbe behalten, wenn es sie bei der neuen Figur gibt
                    if !cat[c - ID_FIGURE].farben.iter().any(|(k, _)| k == self.settings.farbe()) {
                        self.settings.set("farbe", json!("original"));
                    }
                    self.change_figure();
                }
                c if (ID_COLOR..ID_COLOR + 64).contains(&c) => {
                    if let Some(entry) = cat.iter().find(|e| e.id == self.settings.figur()) {
                        if let Some((k, _)) = entry.farben.get(c - ID_COLOR) {
                            self.settings.set("farbe", json!(k));
                            self.change_figure();
                        }
                    }
                }
                c if (ID_SIZE..ID_SIZE + SIZE_PRESETS.len()).contains(&c) => self.set_size(SIZE_PRESETS[c - ID_SIZE]),
                c if (ID_LIVELY..ID_LIVELY + 3).contains(&c) => {
                    let l = [Lively::Ruhig, Lively::Normal, Lively::Lebhaft][c - ID_LIVELY];
                    self.settings.set("lebhaft", json!(lively_name(l)));
                    self.pet.opt.lively = l;
                }
                c if (ID_ENERGY..ID_ENERGY + 4).contains(&c) => {
                    self.settings.set("energiesparen", json!(c - ID_ENERGY));
                    self.pet.opt.energy = (c - ID_ENERGY) as u8;
                    apply_day_settings(&mut self.pet, &self.settings);
                }
                ID_GRAVITY => {
                    let on = !self.pet.opt.gravity;
                    self.settings.set("schwerkraft", json!(on));
                    self.pet.opt.gravity = on;
                    if on {
                        self.pet.rest_bottom = None;
                        self.settings.set("homeBottom", serde_json::Value::Null);
                        self.pet.on_ground = false;
                    }
                }
                ID_WALK => {
                    let on = !self.pet.opt.walking;
                    self.settings.set("laufen", json!(on));
                    self.pet.opt.walking = on;
                }
                ID_FULLSCREEN => {
                    let on = !self.settings.flag("imVollbild");
                    self.settings.set("imVollbild", json!(on));
                    self.watch_fullscreen();
                }
                ID_MOUSE => {
                    let on = !self.pet.opt.mouse_reactions;
                    self.settings.set("mausReaktionen", json!(on));
                    self.pet.opt.mouse_reactions = on;
                }
                ID_DND => {
                    let until = if self.pet.dnd(t) { 0.0 } else { epoch_ms() + 3_600_000.0 };
                    self.settings.set("nichtStoerenBis", json!(until));
                    self.pet.set_dnd(if until > 0.0 { t + 3_600_000.0 } else { 0.0 }, t);
                }
                ID_AUTOSTART => set_autostart(!autostart_on()),
                ID_RESET => self.pet.reset(t),
                ID_FEED => self.pet.feed(t, local_day()),
                ID_FOCUS => self.focus_toggle(),
                c if (ID_TIMER_MIN..ID_TIMER_MIN + TIMER_MINUTES.len()).contains(&c) => {
                    let m = TIMER_MINUTES[c - ID_TIMER_MIN];
                    self.add_timer(epoch_ms() + m * 60000.0, format!("{} sind um", pt::minutes_text(m)));
                }
                ID_ASK_MIN | ID_ASK_ALARM => unsafe {
                    let _ = PostMessageW(Some(self.window), WM_ASK, WPARAM(c_usize(cmd == ID_ASK_ALARM)), LPARAM(0));
                },
                ID_RING_DEMO => self.pet.ring(t),
                ID_DRINK | ID_PAUSES => {
                    let key = if cmd == ID_DRINK { "trinken" } else { "pausen" };
                    let on = self.settings.bool_or(key, default_on(key));
                    self.settings.set(key, json!(!on));
                    apply_day_settings(&mut self.pet, &self.settings);
                }
                c if c >= ID_TIMER_CANCEL && c < ID_TIMER_CANCEL + self.timers.len() => {
                    self.timers.remove(c - ID_TIMER_CANCEL);
                }
                c if c == ID_SMOKE_SELF || c == ID_SMOKE_BURN || c == ID_SMOKE_HIGH || (ID_SMOKE_RATE..ID_SMOKE_RATE + 3).contains(&c) => {
                    let mut r = self.settings.data.get("rauchen").cloned().filter(|v| v.is_object()).unwrap_or_else(|| json!({}));
                    let flip = |r: &mut serde_json::Value, k: &str| {
                        let on = r.get(k).and_then(|v| v.as_bool()) != Some(false);
                        r[k] = json!(!on);
                    };
                    match c {
                        ID_SMOKE_SELF => flip(&mut r, "selbst"),
                        ID_SMOKE_BURN => flip(&mut r, "abbrennen"),
                        ID_SMOKE_HIGH => flip(&mut r, "effekt"),
                        _ => r["oft"] = json!(RATES[c - ID_SMOKE_RATE].0),
                    }
                    self.settings.set("rauchen", r);
                    apply_day_settings(&mut self.pet, &self.settings);
                }
                c if (ID_SLOT_NONE..ID_SLOT_NONE + SLOTS.len()).contains(&c) => {
                    self.settings.set(stats::slot_key(SLOTS[c - ID_SLOT_NONE].0), serde_json::Value::Null);
                    apply_day_settings(&mut self.pet, &self.settings);
                }
                c if (ID_ITEM..ID_ITEM + buddy_core::scene::ITEMS.len()).contains(&c) => {
                    let it = buddy_core::scene::ITEMS[c - ID_ITEM];
                    self.settings.set(stats::slot_key(it.2), json!(it.0));
                    apply_day_settings(&mut self.pet, &self.settings);
                }
                ID_SETTINGS | ID_STATS => unsafe {
                    let page = if cmd == ID_STATS { einstellungen::PAGE_STATS + 1 } else { 0 };
                    let _ = PostMessageW(Some(self.window), WM_SETTINGS, WPARAM(page), LPARAM(0));
                },
                ID_UPDATE_INSTALL => self.update_install(),
                c if (ID_EXTRA..ID_EXTRA + EXTRA_LABELS.len()).contains(&c) => self.toggle_extra(EXTRA_LABELS[c - ID_EXTRA].0),
                ID_BIRTHDAY => unsafe {
                    let _ = PostMessageW(Some(self.window), WM_ASK, WPARAM(4), LPARAM(0));
                },
                ID_PLACE => unsafe {
                    let _ = PostMessageW(Some(self.window), WM_ASK, WPARAM(5), LPARAM(0));
                },
                ID_WEATHER_NOW => self.weather_refresh(),
                ID_BALL => {
                    let t = self.now();
                    self.pet.toggle_ball(t);
                }
                ID_HOOP => {
                    let t = self.now();
                    if self.pet.spiel.hoop.on {
                        self.pet.stop_ball(t);
                    } else {
                        self.pet.start_hoop(t);
                    }
                }
                ID_PREVIEW => {
                    let t = self.now();
                    self.pet.start_preview(t);
                }
                ID_QUIT => unsafe { PostQuitMessage(0) },
                _ => {}
            }
            self.kick();
            einstellungen::refresh();
        }

        fn change_figure(&mut self) {
            einstellungen::forget_pictures();
            let fig = self.settings.figure();
            self.pet.set_figure(fig);
            apply_day_settings(&mut self.pet, &self.settings);
            self.make_icon();
            unsafe {
                let _ = Shell_NotifyIconW(NIM_MODIFY, &self.tray_data());
            }
        }
    }

    /// Einstellungsfenster öffnen; Daten und Aktionen gehen über die App
    fn open_settings(window: HWND, page: Option<usize>) {
        einstellungen::show(page, || einstellungen::Handlers {
            view: Box::new(|| with(|app| app.settings_view()).flatten()),
            act: Box::new(move |a| match a {
                einstellungen::Action::AskMinutes => unsafe {
                    let _ = PostMessageW(Some(window), WM_ASK, WPARAM(0), LPARAM(0));
                },
                einstellungen::Action::AskAlarm => unsafe {
                    let _ = PostMessageW(Some(window), WM_ASK, WPARAM(1), LPARAM(0));
                },
                einstellungen::Action::Name => unsafe {
                    let _ = PostMessageW(Some(window), WM_ASK, WPARAM(2), LPARAM(0));
                },
                einstellungen::Action::Name2 => unsafe {
                    let _ = PostMessageW(Some(window), WM_ASK, WPARAM(6), LPARAM(0));
                },
                einstellungen::Action::Token => unsafe {
                    let _ = PostMessageW(Some(window), WM_ASK, WPARAM(3), LPARAM(0));
                },
                einstellungen::Action::Birthday => unsafe {
                    let _ = PostMessageW(Some(window), WM_ASK, WPARAM(4), LPARAM(0));
                },
                einstellungen::Action::Place => unsafe {
                    let _ = PostMessageW(Some(window), WM_ASK, WPARAM(5), LPARAM(0));
                },
                einstellungen::Action::Quit => unsafe { PostQuitMessage(0) },
                a => {
                    with(|app| app.settings_action(a));
                }
            }),
            picture: Box::new(|key| with(|app| app.picture(key)).flatten()),
        });
    }

    unsafe extern "system" fn proc_(window: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        let day = local_day();
        match msg {
            WM_TIMER => match wparam.0 {
                TICK => {
                    with(|app| app.tick());
                }
                GREET => {
                    unsafe {
                        let _ = KillTimer(Some(window), GREET);
                    }
                    with(|app| {
                        let t = app.now();
                        app.pet.greet(t);
                        app.kick();
                    });
                }
                RESUME => {
                    unsafe {
                        let _ = KillTimer(Some(window), RESUME);
                    }
                    with(|app| {
                        if app.away_since > 0.0 {
                            app.welcome();
                        }
                    });
                }
                PERCH => {
                    with(|app| app.watch_perch());
                }
                WATCH => {
                    with(|app| {
                        app.watch_fullscreen();
                        app.watch_apps();
                        app.check_timers();
                    });
                }
                POWER => {
                    with(|app| {
                        app.pet.opt.on_battery = on_battery();
                        app.pet.hour = local_hour();
                        app.pet.saison.date = local_date();
                        app.pet.env.trait_ = stats::trait_of(&app.settings);
                        if let Some(sec) = app.second.as_mut() {
                            sec.pet.env.trait_ = app.pet.env.trait_;
                            sec.pet.opt.on_battery = app.pet.opt.on_battery;
                            sec.pet.hour = app.pet.hour;
                            sec.pet.saison.date = app.pet.saison.date;
                            sec.pet.saison.weather = app.pet.saison.weather.clone();
                        }
                        // Wetter alle 15 Minuten
                        if app.pet.saison.extras.wetter && !app.weather_busy && epoch_ms() - app.weather_at > buddy_core::wetter::EVERY_MS {
                            app.weather_refresh();
                        }
                        // neuer Tag: neues Geschenk
                        if !app.pet.gift.ready && app.pet.gift.reveal.is_none() && stats::gift_ready(&app.settings, &day_key()) {
                            app.pet.gift.ready = true;
                            app.pet.gift.gold = stats::golden_today(&app.settings, &day_key());
                        }
                        // Laune sinkt ohne Beachtung; Zähler und Zeiten gesammelt speichern
                        if stats::decay_mood(&mut app.settings, epoch_ms()) {
                            app.pet.care.mood_value = app.settings.num("laune").unwrap_or(70.0);
                        }
                        // zusammen verbrachte Zeit (Minuten, wie die Electron-Version)
                        let run = app.settings.num("laufzeitMin").unwrap_or(0.0) + 0.5;
                        app.settings.set_later("laufzeitMin", json!(run));
                        // nach Updates schauen: kurz nach dem Start, dann alle 6 Stunden
                        if !app.update_busy && epoch_ms() - app.update_checked > 6.0 * 3600.0 * 1000.0 {
                            app.update_check();
                        }
                        app.settings.flush();
                    });
                }
                TRIM => unsafe {
                    let _ = KillTimer(Some(window), TRIM);
                    let _ = K32EmptyWorkingSet(GetCurrentProcess());
                },
                _ => {}
            },
            WM_LBUTTONDOWN => {
                with(|app| {
                    let t = app.now();
                    let (pet, x, y) = app.target(window);
                    if pet.pointer_down(x, y, t, day) {
                        unsafe {
                            SetCapture(window);
                        }
                        app.kick();
                    }
                });
            }
            WM_MOUSEMOVE => {
                with(|app| {
                    let t = app.now();
                    let (pet, x, y) = app.target(window);
                    if pet.holding() {
                        pet.pointer_move(x, y, t, day);
                    }
                });
            }
            WM_LBUTTONUP => {
                with(|app| {
                    let t = app.now();
                    app.target(window).0.pointer_up(t);
                    unsafe {
                        let _ = ReleaseCapture();
                    }
                    app.kick();
                });
            }
            WM_CAPTURECHANGED => {
                with(|app| {
                    let t = app.now();
                    let pet = app.target(window).0;
                    if pet.holding() {
                        pet.pointer_up(t);
                    }
                });
            }
            WM_RBUTTONUP => {
                let open = with(|app| {
                    let (pet, x, y) = app.target(window);
                    let open = pet.right_click(x, y);
                    pet.want_menu = false;
                    open
                });
                if open == Some(true) {
                    // Rechtsklick auf die Figur: Einstellungen auf der Startseite (das kleine Menü gibt es am Tray-Symbol)
                    unsafe {
                        let _ = PostMessageW(Some(window), WM_SETTINGS, WPARAM(1), LPARAM(0));
                    }
                }
            }
            WM_MOUSEWHEEL => {
                let up = ((wparam.0 >> 16) as u16 as i16) > 0;
                let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
                with(|app| {
                    let t = app.now();
                    let (pet, x, y) = app.target(window);
                    pet.wheel(x, y, up, ctrl, t, day);
                    app.kick();
                });
            }
            WM_SETTINGS => {
                open_settings(window, (wparam.0 > 0).then(|| wparam.0 - 1));
            }
            WM_UPDATE => {
                let msg = UPDATE_RESULT.lock().ok().and_then(|mut m| m.take());
                if let Some(msg) = msg {
                    with(|app| app.update_done(msg));
                }
                einstellungen::refresh();
            }
            WM_ENV => {
                let events = umwelt::EVENTS.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default();
                with(|app| {
                    for ev in events {
                        app.on_env(ev);
                    }
                    app.kick();
                });
            }
            WM_WTSSESSION_CHANGE => {
                // 7 = gesperrt, 8 = entsperrt
                with(|app| match wparam.0 {
                    7 if app.away_since == 0.0 => app.away_since = epoch_ms(),
                    8 => app.welcome(),
                    _ => {}
                });
            }
            WM_POWERBROADCAST => {
                with(|app| match wparam.0 as u32 {
                    PBT_APMSUSPEND if app.away_since == 0.0 => app.away_since = epoch_ms(),
                    PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND => unsafe {
                        SetTimer(Some(window), RESUME, 3000, None);
                    },
                    _ => {}
                });
            }
            WM_WEATHER => {
                let msg = WEATHER_RESULT.lock().ok().and_then(|mut m| m.take());
                if let Some(msg) = msg {
                    with(|app| app.weather_done(msg));
                }
                einstellungen::refresh();
            }
            WM_ASK if wparam.0 == 4 => {
                let now = with(|app| buddy_core::kalender::Extras::from_settings(&app.settings).geburtstag_datum).unwrap_or_default();
                if let Some(text) = crate::ask::ask_text("Geburtstag", "Geburtstag (TT.MM.)", "Zum Beispiel 17.03. Leer lassen zum Löschen.", &now) {
                    with(|app| app.set_birthday(&text));
                }
                einstellungen::refresh();
            }
            WM_ASK if wparam.0 == 5 => {
                let now = with(|app| buddy_core::kalender::Extras::from_settings(&app.settings).ort.map(|o| o.name)).flatten().unwrap_or_default();
                let now = now.split(',').next().unwrap_or("").to_string();
                if let Some(text) = crate::ask::ask_text("Wetter-Ort", "Stadt oder Ort", "Das Wetter kommt von Open-Meteo (ohne Konto).", &now) {
                    with(|app| app.find_place(text.trim()));
                }
                einstellungen::refresh();
            }
            WM_ASK if wparam.0 == 6 => {
                let now = with(|app| app.settings.str_or("name2", "").to_string()).unwrap_or_default();
                if let Some(name) = crate::ask::ask_text("Name", "Name der zweiten Figur", "Leer lassen für den normalen Namen.", &now) {
                    with(|app| {
                        app.settings.set("name2", json!(name.trim()));
                        app.kick();
                    });
                }
                einstellungen::refresh();
            }
            WM_ASK if wparam.0 == 2 => {
                let now = with(|app| app.settings.str_or("name", "").to_string()).unwrap_or_default();
                if let Some(name) = crate::ask::ask_text("Name", "Name der Figur", "Leer lassen für den normalen Namen.", &now) {
                    with(|app| {
                        app.settings.set("name", json!(name.trim()));
                        apply_day_settings(&mut app.pet, &app.settings);
                        app.kick();
                    });
                }
                einstellungen::refresh();
            }
            WM_ASK if wparam.0 == 3 => {
                let text = crate::ask::ask_text(
                    "Update-Schlüssel",
                    "Update-Schlüssel (GitHub-Token)",
                    "Wird mit Windows verschlüsselt gespeichert und nur an GitHub geschickt. Leer lassen zum Löschen.",
                    "",
                );
                if let Some(token) = text {
                    with(|app| {
                        app.set_token(token.trim());
                        app.update_check();
                    });
                }
                einstellungen::refresh();
            }
            WM_ASK => {
                if wparam.0 == 1 {
                    let text = crate::ask::ask_text(
                        "Wecker stellen",
                        "Wecker stellen (Uhrzeit)",
                        "Zum Beispiel 7:30 oder 14 – klingelt beim nächsten Mal, wenn es so spät ist.",
                        "",
                    );
                    if let Some((h, m)) = text.as_deref().and_then(pt::parse_clock) {
                        let now = local_minutes();
                        let at = epoch_ms() + pt::minutes_until(now, h, m) * 60000.0;
                        with(|app| app.add_timer(at, format!("Wecker: {h:02}:{m:02}")));
                    }
                } else {
                    let text = crate::ask::ask_text("Erinnerung", "Erinnerung in Minuten", "Zum Beispiel 25 für eine Lern- oder Arbeitsrunde.", "25");
                    if let Some(m) = text.as_deref().and_then(pt::parse_minutes) {
                        with(|app| app.add_timer(epoch_ms() + m * 60000.0, format!("{} sind um", pt::minutes_text((m * 10.0).round() / 10.0))));
                    }
                }
            }
            WM_KEYHIT => {
                with(|app| app.on_key());
            }
            WM_RIGHTBUTTON => {
                with(|app| {
                    app.pet.set_right_button(wparam.0 == 1);
                    if let Some(sec) = app.second.as_mut() {
                        sec.pet.set_right_button(wparam.0 == 1);
                    }
                    app.kick();
                });
            }
            WM_TRAY => {
                let event = (lparam.0 & 0xffff) as u32;
                if event == WM_LBUTTONUP {
                    open_settings(window, Some(0));
                } else if event == WM_RBUTTONUP {
                    // das Menü läuft in einer eigenen Schleife: App dafür kurz herausnehmen
                    let app = APP.with(|a| a.borrow_mut().take());
                    if let Some(mut app) = app {
                        app.show_menu();
                        APP.with(|a| *a.borrow_mut() = Some(app));
                    }
                }
            }
            WM_DISPLAYCHANGE | WM_DPICHANGED => {
                with(|app| app.refresh_area());
            }
            WM_SETTINGCHANGE if wparam.0 == SPI_SETWORKAREA.0 as usize => {
                with(|app| app.refresh_area());
            }
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_DESTROY if window.0 as isize == SECOND_WINDOW.load(std::sync::atomic::Ordering::Relaxed) => {}
            WM_DESTROY => unsafe { PostQuitMessage(0) },
            _ => {
                let created = with(|app| app.taskbar_created).unwrap_or(0);
                if msg == created && created != 0 {
                    with(|app| app.add_tray());
                    return LRESULT(0);
                }
                return unsafe { DefWindowProcW(window, msg, wparam, lparam) };
            }
        }
        LRESULT(0)
    }
}
