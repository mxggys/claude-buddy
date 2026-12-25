//! Das Einstellungsfenster, aufgebaut wie die Einstellungen von Windows 11 (Bausteine aus DesktopFlora): links die
//! Seiten, rechts große Karten, je eine Einstellung mit Name und Erklärung links und Schalter, Auswahl oder Knopf
//! rechts. Liegt auf Mica (wo Windows es hat) und wird mit Direct2D gezeichnet; bei jedem Zeichnen wird alles neu
//! angeordnet und dabei gemerkt, wo welcher Knopf liegt, so findet ein Klick seine Aktion.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::mem::size_of;

use buddy_core::canvas::Canvas;
use buddy_core::pfad::{self, ICONS, Seg};
use buddy_core::uebersicht::{Overview, thousands};
use windows::Win32::Foundation::{ERROR_SUCCESS, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_F, D2D_SIZE_U, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_BEZIER_SEGMENT, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_HOLLOW,
    D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ANTIALIAS_MODE_ALIASED, D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_LARGE, D2D1_ARC_SIZE_SMALL, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
    D2D1_BITMAP_PROPERTIES, D2D1_CAP_STYLE_ROUND, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_ELLIPSE,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT, D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1_LINE_JOIN_ROUND,
    D2D1_PRESENT_OPTIONS_NONE, D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT,
    D2D1_STROKE_STYLE_PROPERTIES, D2D1_SWEEP_DIRECTION_CLOCKWISE, D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
    D2D1CreateFactory, ID2D1Bitmap, ID2D1Factory, ID2D1HwndRenderTarget, ID2D1RenderTarget,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TEXT_METRICS, DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP, DWriteCreateFactory, IDWriteFactory,
};
use windows::Win32::Graphics::Dwm::{
    DWM_SYSTEMBACKDROP_TYPE, DWMSBT_MAINWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmExtendFrameIntoClientArea,
    DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, InvalidateRect, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, ValidateRect};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_ESCAPE};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PCWSTR, Result, w};
use windows_numerics::Vector2;

const CLASS: PCWSTR = w!("ClaudeBuddySettings");
/// Innenmaß des Fensters in DIPs
const WIDTH: f32 = 920.0;
const HEIGHT: f32 = 680.0;
const NAV: f32 = 240.0;
const MARGIN: f32 = 36.0;
const CARD: f32 = 68.0;
const GAP: f32 = 4.0;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WHEEL_STEP: f32 = 56.0;
/// erster Windows-11-Build mit Mica für jedes Fenster
const MICA_BUILD: u32 = 22621;
const TICK_TIMER: usize = 9;
/// Bilder für weiche Übergänge (Schalter, Hervorheben), nur solange sich etwas bewegt
const ANIM_TIMER: usize = 10;
/// Dauer der Übergänge in Sekunden
const EASE_SECS: f32 = 0.15;

/// Seiten mit Zeichen in der Navigation
pub const PAGES: [(&str, &str); 8] = [
    ("⌂", "Start"),
    ("☺", "Figur"),
    ("✦", "Zubehör"),
    ("☍", "Verhalten"),
    ("♨", "Rauchen"),
    ("☂", "Feiertage & Wetter"),
    ("▤", "Statistik"),
    ("⚙", "System & Updates"),
];
/// Seite „Statistik“ (für „Tagesbilanz ansehen“)
pub const PAGE_STATS: usize = 6;

const ICON_QUIT: usize = 8;
const ICON_FEED: usize = 9;
const ICON_BALL: usize = 10;
const ICON_DND: usize = 11;

/// Plätze für Zubehör: Schlüssel, Anzeige, Erklärung
pub const SLOTS: [(&str, &str, &str); 6] = [
    ("kopf", "Kopf", "Sitzt auf dem Kopf."),
    ("mund", "Mund", "Ein Klick auf die Figur benutzt es (Zug nehmen, grinsen …)."),
    ("hand", "Hand", "Hält die Figur in der Hand. Ab und zu macht sie etwas damit."),
    ("hals", "Hals", "Unter dem Gesicht: Schal, Kette."),
    ("begleiter", "Begleiter", "Steht neben der Figur. Ohne Mund-Teil benutzt ein Klick den Begleiter."),
    ("effekt", "Effekt", "Läuft ständig um die Figur herum."),
];

/// Was ein Klick im Fenster möchte
#[derive(Clone, Debug)]
pub enum Action {
    /// Ein/Aus-Einstellung (Schlüssel in `einstellungen.json`, Vorgabe an)
    Toggle(&'static str),
    Rauchen(&'static str),
    RauchenOft(&'static str),
    /// Schalter unter `extras` (Feiertage & Wetter)
    Extra(&'static str),
    Ball,
    Hoop,
    /// Schere, Stein, Papier: 0 = Schere, 1 = Stein, 2 = Papier
    Rps(u8),
    /// Wetter-Spiel an/aus
    Wetter,
    /// „Neu in Version“ gelesen
    NewsSeen,
    Birthday,
    Place,
    Preview,
    WeatherNow,
    Figure(String),
    Color(String),
    Size(f64),
    Lively(&'static str),
    Energy(u8),
    Slot(&'static str, Option<String>),
    Gold(String, bool),
    Name,
    /// zweite Figur (oder aus), ihre Farbe, ihr Name
    SecondFigure(Option<String>),
    Color2(String),
    Name2,
    /// Claude-Code-Hooks eintragen oder entfernen
    CcHooks(bool),
    Feed,
    Dnd,
    Focus,
    Timer(f64),
    AskMinutes,
    AskAlarm,
    CancelTimer(usize),
    Ring,
    Autostart,
    Reset,
    UpdateCheck,
    UpdateInstall,
    Token,
    Report,
    /// Wochenrückblick als Meldung zeigen
    Recap,
    OpenLog,
    Quit,
}

/// was das Fenster zeigt, bei jedem Zeichnen vom Programm geholt
pub struct View {
    pub name: String,
    pub version: &'static str,
    pub mood: String,
    pub data: serde_json::Map<String, serde_json::Value>,
    pub figure_id: String,
    pub figures: Vec<(String, String)>,
    pub colors: Vec<(String, String)>,
    pub focus: Option<String>,
    pub timers: Vec<(String, String)>,
    pub dnd: Option<String>,
    pub update: String,
    pub update_ready: bool,
    pub has_token: bool,
    pub autostart: bool,
    pub overview: Overview,
    pub report_copied: bool,
    /// Wetter: „Berlin: 12 °C, bewölkt“ (oder ein Problem), Zusatz (gefühlt, Regenrisiko, Wind)
    pub weather: String,
    pub weather_more: String,
    /// Ball liegt draußen
    pub ball_on: bool,
    /// Farben der zweiten Figur
    pub colors2: Vec<(String, String)>,
    /// Claude-Code-Hooks eingetragen, Fehler beim Eintragen
    pub cc_hooks: bool,
    pub cc_error: String,
    /// letzte Runde Schere, Stein, Papier
    pub rps_last: String,
    /// Wetter-Spiel läuft
    pub wetter_on: bool,
}

/// Neuigkeiten, einmal nach jedem Update auf der Startseite (wie `CHANGELOG`)
pub const NEWS: &[&str] = &[
    "Wetter-Spiel: Schnee, Regen, Wind und Sonne per Mischpult-Regler, die Figur reagiert (Spielen)",
    "Zubehör aussortiert: 32 Teile raus, 20 Teile und drei Effekte neu gezeichnet",
    "Einstellungen wieder im gewohnten Design, mit Schnell-Kacheln auf der Startseite",
    "Rechtsklick auf die Figur öffnet die Einstellungen, das Tray-Menü ist jetzt kurz",
    "Sprüche aus: nur noch „Claude ist fertig“, „Claude wartet“ und der Fokus-Timer",
];

impl View {
    /// Schalter; fehlt er, gilt die Vorgabe (wie im Programm: Herumlaufen und Vollbild aus, alles andere an)
    fn on(&self, key: &str) -> bool {
        self.data
            .get(key)
            .and_then(|v| v.as_bool())
            .unwrap_or(!matches!(key, "laufen" | "imVollbild" | "fangen" | "aufFenstern" | "fensterSpringen" | "mikrofon" | "plaudern"))
    }
    fn str(&self, key: &str) -> &str {
        self.data.get(key).and_then(|v| v.as_str()).unwrap_or("")
    }
    fn list(&self, key: &str) -> Vec<String> {
        self.data.get(key).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default()
    }
}

/// Bilder für Kacheln: Name → Bild (im Programm gemalt)
pub type Pictures = Box<dyn Fn(&str) -> Option<Canvas>>;

pub struct Handlers {
    pub view: Box<dyn Fn() -> Option<View>>,
    pub act: Box<dyn Fn(Action)>,
    pub picture: Pictures,
}

#[derive(Clone, Debug)]
enum Hit {
    App(Action),
    Page(usize),
    /// Größe ziehen
    Slider,
}

struct Window {
    window: HWND,
    scale: f32,
    mica: bool,
    page: usize,
    pointer: Option<(f32, f32)>,
    hits: Vec<(D2D_RECT_F, Hit)>,
    dragging: Option<(D2D_RECT_F, u32)>,
    scroll: f32,
    scroll_limit: f32,
    handlers: Handlers,
    d2d: ID2D1Factory,
    text: IDWriteFactory,
    target: Option<ID2D1HwndRenderTarget>,
    bitmaps: HashMap<String, Option<(ID2D1Bitmap, f32, f32)>>,
    /// Übergänge: Stand 0…1 je Element, Zeit des letzten Bilds
    anim: HashMap<String, f32>,
    anim_at: Option<std::time::Instant>,
    animating: bool,
}

thread_local! {
    static WINDOW: RefCell<Option<Window>> = const { RefCell::new(None) };
    static LAST_PAGE: Cell<usize> = const { Cell::new(0) };
    /// Symbol der Figur (HICON) für Taskleiste und Fenstertitel
    static ICON: Cell<isize> = const { Cell::new(0) };
}

/// Symbol der Figur für Taskleiste und Fenstertitel (statt des leeren Standard-Symbols)
pub fn set_icon(icon: windows::Win32::UI::WindowsAndMessaging::HICON) {
    ICON.set(icon.0 as isize);
    if let Some(window) = WINDOW.with_borrow(|o| o.as_ref().map(|o| o.window)) {
        apply_icon(window);
    }
}

fn apply_icon(window: HWND) {
    use windows::Win32::UI::WindowsAndMessaging::{ICON_BIG, ICON_SMALL, SendMessageW, WM_SETICON};
    let icon = ICON.get();
    if icon != 0 {
        unsafe {
            for size in [ICON_BIG, ICON_SMALL] {
                SendMessageW(window, WM_SETICON, Some(WPARAM(size as usize)), Some(LPARAM(icon)));
            }
        }
    }
}

/// öffnet das Fenster (auf `page`) oder holt es nach vorn
pub fn show(page: Option<usize>, handlers: impl FnOnce() -> Handlers) {
    if let Some(window) = WINDOW.with_borrow_mut(|open| {
        open.as_mut().map(|o| {
            if let Some(p) = page {
                o.page = p;
                o.scroll = 0.0;
            }
            o.window
        })
    }) {
        unsafe {
            let _ = ShowWindow(window, SW_RESTORE);
            let _ = SetForegroundWindow(window);
        }
        refresh();
        return;
    }
    if let Some(p) = page {
        LAST_PAGE.set(p);
    }
    if let Err(e) = open(handlers()) {
        crate::log!("einstellungen: {e}");
    }
}

/// neu zeichnen (nach einer Änderung von außen)
pub fn refresh() {
    if let Some(window) = WINDOW.with_borrow(|o| o.as_ref().map(|o| o.window)) {
        unsafe {
            let _ = InvalidateRect(Some(window), None, false);
        }
    }
}

/// Bilder neu malen (andere Figur, Farbe, Gold)
pub fn forget_pictures() {
    WINDOW.with_borrow_mut(|o| {
        if let Some(o) = o {
            o.bitmaps.clear();
        }
    });
    refresh();
}

pub fn close() {
    if let Some(window) = WINDOW.with_borrow(|o| o.as_ref().map(|o| o.window)) {
        unsafe {
            let _ = DestroyWindow(window);
        }
    }
}

fn windows_build() -> u32 {
    let mut buf = [0u16; 16];
    let mut size = (buf.len() * 2) as u32;
    let ok = unsafe {
        RegGetValueW(
            windows::Win32::System::Registry::HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
            w!("CurrentBuildNumber"),
            windows::Win32::System::Registry::RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if ok != ERROR_SUCCESS {
        return 0;
    }
    String::from_utf16_lossy(&buf[..(size as usize / 2).saturating_sub(1)]).parse().unwrap_or(0)
}

fn open(handlers: Handlers) -> Result<()> {
    let (scale, origin, outer) = placement();
    let dark = !light_theme();
    let mica = windows_build() >= MICA_BUILD;
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let icon = LoadImageW(Some(instance.into()), PCWSTR(std::ptr::without_provenance(1)), IMAGE_ICON, 0, 0, LR_DEFAULTSIZE).ok();
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedure),
            hInstance: instance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: icon.map(|i| HICON(i.0)).unwrap_or_default(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassExW(&class);
        let window = CreateWindowExW(
            WS_EX_APPWINDOW,
            CLASS,
            w!("Claude Desktop Buddy – Einstellungen"),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            origin.x,
            origin.y,
            outer.0,
            outer.1,
            None,
            None,
            Some(instance.into()),
            None,
        )?;
        let attribute = |kind, value: u32| {
            let _ = DwmSetWindowAttribute(window, kind, (&raw const value).cast(), 4);
        };
        attribute(DWMWA_USE_IMMERSIVE_DARK_MODE, BOOL::from(dark).0 as u32);
        if mica {
            let _ = DwmExtendFrameIntoClientArea(window, &MARGINS { cxLeftWidth: -1, cxRightWidth: -1, cyTopHeight: -1, cyBottomHeight: -1 });
            attribute(DWMWA_SYSTEMBACKDROP_TYPE, DWM_SYSTEMBACKDROP_TYPE(DWMSBT_MAINWINDOW.0).0 as u32);
        }
        WINDOW.set(Some(Window {
            window,
            scale,
            mica,
            page: LAST_PAGE.get(),
            pointer: None,
            hits: Vec::new(),
            dragging: None,
            scroll: 0.0,
            scroll_limit: 0.0,
            handlers,
            d2d: D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?,
            text: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?,
            target: None,
            bitmaps: HashMap::new(),
            anim: HashMap::new(),
            anim_at: None,
            animating: false,
        }));
        apply_icon(window);
        let _ = ShowWindow(window, SW_SHOW);
        let _ = SetForegroundWindow(window);
        // Fokus-Restzeit zählt jede Sekunde mit
        SetTimer(Some(window), TICK_TIMER, 1000, None);
    }
    Ok(())
}

fn placement() -> (f32, POINT, (i32, i32)) {
    unsafe {
        let mut cursor = POINT::default();
        let _ = GetCursorPos(&mut cursor);
        let monitor = MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(monitor, &mut info);
        let (mut dpi, mut _y) = (96, 96);
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut _y);
        let scale = dpi.max(96) as f32 / 96.0;
        let mut frame = RECT { left: 0, top: 0, right: (WIDTH * scale).round() as i32, bottom: (HEIGHT * scale).round() as i32 };
        let _ = windows::Win32::UI::HiDpi::AdjustWindowRectExForDpi(
            &mut frame,
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            false,
            WS_EX_APPWINDOW,
            dpi,
        );
        let outer = (frame.right - frame.left, frame.bottom - frame.top);
        let RECT { left, top, right, bottom } = info.rcWork;
        let x = left + ((right - left - outer.0) / 2).max(0);
        let y = top + ((bottom - top - outer.1) / 2).max(0);
        (scale, POINT { x, y }, outer)
    }
}

fn paint() {
    let result = WINDOW.with_borrow_mut(|open| {
        let open = open.as_mut()?;
        let view = (open.handlers.view)()?;
        Some(open.render(&view))
    });
    if let Some(Err(e)) = result {
        crate::log!("einstellungen zeichnen: {e}");
        WINDOW.with_borrow_mut(|o| {
            if let Some(o) = o {
                o.target = None;
                o.bitmaps.clear();
            }
        });
    }
}

unsafe extern "system" fn procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_PAINT => {
            paint();
            unsafe {
                let _ = ValidateRect(Some(window), None);
            }
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_TIMER if wparam.0 == ANIM_TIMER => {
            paint();
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TICK_TIMER => {
            // nur die Startseite zeigt eine laufende Uhr
            if WINDOW.with_borrow(|o| o.as_ref().is_some_and(|o| o.page == 0)) {
                paint();
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let notches = ((wparam.0 >> 16) & 0xffff) as i16 as f32 / 120.0;
            let moved = WINDOW.with_borrow_mut(|o| {
                let o = o.as_mut()?;
                let scroll = (o.scroll - notches * WHEEL_STEP).clamp(0.0, o.scroll_limit);
                let moved = scroll != o.scroll;
                o.scroll = scroll;
                Some(moved)
            });
            if moved == Some(true) {
                paint();
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe {
                let _ = KillTimer(Some(window), TICK_TIMER);
                let _ = KillTimer(Some(window), ANIM_TIMER);
            }
            if let Some(o) = WINDOW.take() {
                LAST_PAGE.set(o.page);
            }
            // Bilder, Schriften und Zeichenfläche sind weg: Speicher an Windows zurückgeben
            unsafe {
                let _ = windows::Win32::System::ProcessStatus::K32EmptyWorkingSet(windows::Win32::System::Threading::GetCurrentProcess());
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let p = point(lparam);
            let dragged = WINDOW.with_borrow_mut(|o| {
                let o = o.as_mut()?;
                let (track, last) = o.dragging?;
                let v = size_at(&track, p.x as f32 / o.scale);
                (v != last).then(|| {
                    o.dragging = Some((track, v));
                    v
                })
            });
            if let Some(v) = dragged {
                act(Action::Size(v as f64 / 100.0));
                return LRESULT(0);
            }
            let changed = WINDOW.with_borrow_mut(|o| {
                let o = o.as_mut()?;
                let at = (p.x as f32 / o.scale, p.y as f32 / o.scale);
                let before = o.pointer.and_then(|b| o.hits.iter().position(|(r, _)| contains(r, b)));
                let now = o.hits.iter().position(|(r, _)| contains(r, at));
                o.pointer = Some(at);
                Some(before != now)
            });
            if changed == Some(true) {
                let mut track =
                    TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: window, dwHoverTime: 0 };
                unsafe {
                    let _ = TrackMouseEvent(&mut track);
                }
                paint();
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            WINDOW.with_borrow_mut(|o| {
                if let Some(o) = o {
                    o.pointer = None;
                }
            });
            paint();
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let p = point(lparam);
            let pressed = WINDOW.with_borrow_mut(|o| {
                let o = o.as_mut()?;
                let at = (p.x as f32 / o.scale, p.y as f32 / o.scale);
                let track = o.hits.iter().find_map(|(r, h)| matches!(h, Hit::Slider).then_some(*r).filter(|r| contains(r, at)))?;
                let v = size_at(&track, at.0);
                o.dragging = Some((track, v));
                Some(v)
            });
            if let Some(v) = pressed {
                unsafe { windows::Win32::UI::Input::KeyboardAndMouse::SetCapture(window) };
                act(Action::Size(v as f64 / 100.0));
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let p = point(lparam);
            if WINDOW.with_borrow_mut(|o| o.as_mut().and_then(|o| o.dragging.take()).is_some()) {
                unsafe {
                    let _ = windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture();
                }
                return LRESULT(0);
            }
            let hit = WINDOW.with_borrow(|o| {
                let o = o.as_ref()?;
                let at = (p.x as f32 / o.scale, p.y as f32 / o.scale);
                o.hits.iter().find(|(r, _)| contains(r, at)).map(|(_, h)| h.clone())
            });
            match hit {
                Some(Hit::Page(i)) => {
                    WINDOW.with_borrow_mut(|o| {
                        if let Some(o) = o {
                            o.page = i;
                            o.scroll = 0.0;
                        }
                    });
                    paint();
                }
                Some(Hit::App(Action::Quit)) => {
                    close();
                    act(Action::Quit);
                }
                Some(Hit::App(a)) => act(a),
                _ => {}
            }
            LRESULT(0)
        }
        WM_KEYDOWN if wparam.0 as u16 == VK_ESCAPE.0 => {
            close();
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

/// Aktion ausführen, ohne das Fenster dabei ausgeliehen zu halten (sie darf Fenster öffnen oder es schließen)
fn act(action: Action) {
    let handler = WINDOW.with_borrow_mut(|o| o.as_mut().map(|o| std::mem::replace(&mut o.handlers.act, Box::new(|_| {}))));
    if let Some(h) = &handler {
        h(action);
    }
    if let Some(h) = handler {
        WINDOW.with_borrow_mut(|o| {
            if let Some(o) = o {
                o.handlers.act = h;
            }
        });
    }
    paint();
}

fn point(lparam: LPARAM) -> POINT {
    POINT { x: (lparam.0 & 0xffff) as i16 as i32, y: ((lparam.0 >> 16) & 0xffff) as i16 as i32 }
}

fn contains(r: &D2D_RECT_F, (x, y): (f32, f32)) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

/// Größe in Prozent (10 … 300, 10er-Schritte) an der Stelle `x`
fn size_at(track: &D2D_RECT_F, x: f32) -> u32 {
    let k = ((x - track.left) / (track.right - track.left)).clamp(0.0, 1.0);
    ((10.0 + k * 290.0) / 10.0).round() as u32 * 10
}

fn light_theme() -> bool {
    let mut light = 0u32;
    let mut size = 4u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut light).cast()),
            Some(&mut size),
        )
    };
    status == ERROR_SUCCESS && light != 0
}

/// Farben wie im Electron-Einstellungsfenster (Windows-11-Stil in Schwarz-Weiß, folgt hell/dunkel)
struct Palette {
    base: [f32; 4],
    card: [f32; 4],
    /// Rand der Karten
    line: [f32; 3],
    ink: [f32; 3],
    /// Deckkraft der Schrift für Erklärungen
    muted: f32,
    accent: [f32; 3],
    on_accent: [f32; 3],
    gold: [f32; 3],
    warn: [f32; 3],
}

fn hexf(v: u32) -> [f32; 3] {
    [((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]
}

fn palette(_mica: bool) -> Palette {
    if light_theme() {
        let [r, g, b] = hexf(0xfbfbfb);
        let [br, bg, bb] = hexf(0xf3f3f3);
        Palette {
            base: [br, bg, bb, 1.0],
            card: [r, g, b, 1.0],
            line: hexf(0xe5e5e5),
            ink: hexf(0x1b1b1b),
            muted: 0.72,
            accent: hexf(0x1b1b1b),
            on_accent: [1.0; 3],
            gold: hexf(0xc9962a),
            warn: [0.77, 0.2, 0.16],
        }
    } else {
        let [r, g, b] = hexf(0x2b2b2b);
        let [br, bg, bb] = hexf(0x202020);
        Palette {
            base: [br, bg, bb, 1.0],
            card: [r, g, b, 1.0],
            line: hexf(0x1d1d1d),
            ink: [1.0; 3],
            muted: 0.78,
            accent: [1.0; 3],
            on_accent: [0.0; 3],
            gold: hexf(0xe2b33c),
            warn: [1.0, 0.55, 0.5],
        }
    }
}

impl Window {
    fn render(&mut self, view: &View) -> Result<()> {
        if self.target.is_none() {
            let mut client = RECT::default();
            unsafe {
                let _ = GetClientRect(self.window, &mut client);
                let props = D2D1_RENDER_TARGET_PROPERTIES {
                    r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                    pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                    dpiX: 96.0 * self.scale,
                    dpiY: 96.0 * self.scale,
                    usage: D2D1_RENDER_TARGET_USAGE_NONE,
                    minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
                };
                let hwnd = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                    hwnd: self.window,
                    pixelSize: D2D_SIZE_U { width: client.right as u32, height: client.bottom as u32 },
                    presentOptions: D2D1_PRESENT_OPTIONS_NONE,
                };
                self.target = Some(self.d2d.CreateHwndRenderTarget(&props, &hwnd)?);
            }
            self.bitmaps.clear();
        }
        let Some(target) = self.target.clone() else { return Ok(()) };
        unsafe {
            target.BeginDraw();
            target.Clear(Some(&color([0.0; 3], 0.0)));
            target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        }
        let now = std::time::Instant::now();
        let dt = self.anim_at.map_or(1.0, |a| now.duration_since(a).as_secs_f32()).min(0.05);
        self.anim_at = Some(now);
        let mut p = Painter {
            target: &target,
            text: &self.text,
            colors: palette(self.mica),
            hits: Vec::new(),
            pointer: self.pointer,
            washed: false,
            bitmaps: &mut self.bitmaps,
            picture: &self.handlers.picture,
            anim: &mut self.anim,
            dt,
            moving: false,
        };
        let drawn = p.window(view, self.page, self.scroll);
        self.hits = std::mem::take(&mut p.hits);
        let moving = p.moving;
        // weiter zeichnen, bis alle Übergänge angekommen sind
        if moving != self.animating {
            self.animating = moving;
            unsafe {
                if moving {
                    SetTimer(Some(self.window), ANIM_TIMER, 16, None);
                } else {
                    let _ = KillTimer(Some(self.window), ANIM_TIMER);
                }
            }
        }
        unsafe { target.EndDraw(None, None)? };
        let bottom = drawn? + self.scroll;
        self.scroll_limit = (bottom + 24.0 - HEIGHT).max(0.0);
        self.scroll = self.scroll.min(self.scroll_limit);
        Ok(())
    }
}

struct Painter<'a> {
    target: &'a ID2D1RenderTarget,
    text: &'a IDWriteFactory,
    colors: Palette,
    hits: Vec<(D2D_RECT_F, Hit)>,
    pointer: Option<(f32, f32)>,
    washed: bool,
    bitmaps: &'a mut HashMap<String, Option<(ID2D1Bitmap, f32, f32)>>,
    picture: &'a Pictures,
    anim: &'a mut HashMap<String, f32>,
    /// Sekunden seit dem letzten Bild
    dt: f32,
    /// ein Übergang ist noch unterwegs
    moving: bool,
}

/// das Bedienelement rechts auf einer Karte
enum Control {
    Switch(bool, Action),
    Choices(Vec<String>, Option<usize>, Vec<Action>),
    Button(String, Action, bool),
    Size(u32),
}

fn rect(left: f32, top: f32, right: f32, bottom: f32) -> D2D_RECT_F {
    D2D_RECT_F { left, top, right, bottom }
}

impl Painter<'_> {
    fn window(&mut self, view: &View, page: usize, scroll: f32) -> Result<f32> {
        let [r, g, b, a] = self.colors.base;
        self.fill(rect(0.0, 0.0, WIDTH, HEIGHT), 0.0, [r, g, b], a)?;
        // Navigation: Bild und Name der Figur, darunter die Seiten
        self.picture_at("figur:aktuell", 24.0, 18.0, 40.0, 40.0)?;
        self.label(&view.name, rect(72.0, 18.0, NAV - 12.0, 40.0), 15.0, true, self.colors.ink, 1.0, LEADING)?;
        self.label(
            &format!("Version {}", view.version),
            rect(72.0, 38.0, NAV - 12.0, 58.0),
            11.5,
            false,
            self.colors.ink,
            self.colors.muted,
            LEADING,
        )?;
        for (i, (_, name)) in PAGES.iter().enumerate() {
            let top = 84.0 + i as f32 * 42.0;
            let r = rect(12.0, top, NAV - 12.0, top + 38.0);
            if i == page {
                self.fill(r, 6.0, self.colors.ink, 0.08)?;
                self.fill(rect(r.left, r.top + 10.0, r.left + 3.0, r.bottom - 10.0), 1.5, self.colors.accent, 1.0)?;
            }
            self.hit(r, Hit::Page(i), 6.0)?;
            self.icon(i, r.left + 12.0, r.top + 10.0, 18.0, self.colors.ink)?;
            self.label(name, rect(r.left + 48.0, r.top, r.right, r.bottom), 13.5, i == page, self.colors.ink, 1.0, LEADING)?;
        }
        let quit = rect(12.0, HEIGHT - 56.0, NAV - 12.0, HEIGHT - 16.0);
        self.hit(quit, Hit::App(Action::Quit), 6.0)?;
        self.icon(ICON_QUIT, quit.left + 12.0, quit.top + 11.0, 18.0, self.colors.ink)?;
        self.label("Beenden", rect(quit.left + 48.0, quit.top, quit.right, quit.bottom), 13.5, false, self.colors.ink, 1.0, LEADING)?;

        let (left, right) = (NAV + MARGIN - 12.0, WIDTH - MARGIN);
        unsafe { self.target.PushAxisAlignedClip(&rect(NAV, 0.0, WIDTH, HEIGHT), D2D1_ANTIALIAS_MODE_ALIASED) };
        let first = self.hits.len();
        let title = PAGES.get(page).map_or("", |(_, n)| n);
        self.label(title, rect(left, 20.0 - scroll, right, 64.0 - scroll), 26.0, true, self.colors.ink, 1.0, LEADING)?;
        let mut y = 84.0 - scroll;
        let drawn = match page {
            0 => self.start(view, left, right, &mut y),
            1 => self.figure(view, left, right, &mut y),
            2 => self.items(view, left, right, &mut y),
            3 => self.behaviour(view, left, right, &mut y),
            4 => self.smoking(view, left, right, &mut y),
            5 => self.holidays(view, left, right, &mut y),
            6 => self.statistics(view, left, right, &mut y),
            _ => self.system(view, left, right, &mut y),
        };
        unsafe { self.target.PopAxisAlignedClip() };
        let mut i = first;
        while i < self.hits.len() {
            if self.hits[i].0.bottom <= 0.0 || self.hits[i].0.top >= HEIGHT {
                self.hits.remove(i);
            } else {
                i += 1;
            }
        }
        drawn?;
        // Bildlaufleiste
        let content = y + scroll;
        if content > HEIGHT - 24.0 {
            let share = (HEIGHT / (content + 24.0)).min(1.0);
            let length = (HEIGHT - 16.0) * share;
            let along = (scroll / (content + 24.0 - HEIGHT).max(1.0)).clamp(0.0, 1.0) * (HEIGHT - 16.0 - length);
            self.fill(rect(WIDTH - 7.0, 8.0 + along, WIDTH - 4.0, 8.0 + along + length), 1.5, self.colors.ink, 0.35)?;
        }
        Ok(y)
    }

    // ---------- Seiten ----------

    fn start(&mut self, v: &View, left: f32, right: f32, y: &mut f32) -> Result<()> {
        if v.update_ready {
            self.card(
                "Neue Version ist bereit",
                &v.update,
                Control::Button("Installieren und neu starten".into(), Action::UpdateInstall, true),
                left,
                right,
                y,
            )?;
        }
        if v.data.get("gesehenVersion").and_then(|x| x.as_str()) != Some(v.version) {
            let line = 20.0;
            let height = 52.0 + NEWS.len() as f32 * line + 12.0;
            let c = self.frame(left, right, *y, height)?;
            self.label(
                &format!("Neu in Version {}", v.version),
                rect(c.left + 20.0, c.top + 12.0, c.right - 140.0, c.top + 38.0),
                14.0,
                true,
                self.colors.ink,
                1.0,
                LEADING,
            )?;
            let b = rect(c.right - 116.0, c.top + 10.0, c.right - 16.0, c.top + 40.0);
            self.button_at(b, "Gelesen", Action::NewsSeen, false)?;
            for (i, n) in NEWS.iter().enumerate() {
                let top = c.top + 48.0 + i as f32 * line;
                self.label(
                    &format!("• {n}"),
                    rect(c.left + 20.0, top, c.right - 20.0, top + line),
                    12.0,
                    false,
                    self.colors.ink,
                    self.colors.muted,
                    LEADING,
                )?;
            }
            *y += height + GAP;
        }
        // große Karte mit der Figur
        let c = self.frame(left, right, *y, 150.0)?;
        self.picture_at("figur:gross", c.left + 20.0, c.top + 15.0, 120.0, 120.0)?;
        self.label(&v.name, rect(c.left + 160.0, c.top + 40.0, c.right - 20.0, c.top + 72.0), 20.0, true, self.colors.ink, 1.0, LEADING)?;
        let mood = if v.mood.is_empty() { "Laune ist aus".to_string() } else { format!("Laune: {}", v.mood) };
        self.label(
            &mood,
            rect(c.left + 160.0, c.top + 74.0, c.right - 20.0, c.top + 98.0),
            13.0,
            false,
            self.colors.ink,
            self.colors.muted,
            LEADING,
        )?;
        *y += 150.0 + GAP;
        // Schnell: drei Kacheln mit Symbol (wie `.quick` in Electron)
        self.section("Schnell", left, right, y)?;
        let (ball_title, ball_detail) =
            if v.ball_on { ("Ball wegräumen", "Der Ball liegt gerade draußen.") } else { ("Ball zum Spielen", "Kicken, werfen, jonglieren.") };
        let dnd_detail = v.dnd.as_ref().map(|until| format!("Ruhig bis {until}."));
        let quick = [
            (ICON_FEED, "Füttern", "Ein Snack, je Figur ihr Lieblingsessen.".to_string(), Action::Feed, false),
            (ICON_BALL, ball_title, ball_detail.to_string(), Action::Ball, v.ball_on),
            (
                ICON_DND,
                if v.dnd.is_some() { "Nicht stören aufheben" } else { "Nicht stören" },
                dnd_detail.unwrap_or_else(|| "Eine Stunde Ruhe.".into()),
                Action::Dnd,
                v.dnd.is_some(),
            ),
        ];
        let w = (right - left - 2.0 * 6.0) / 3.0;
        let h = 72.0;
        for (i, (icon, title, detail, action, on)) in quick.into_iter().enumerate() {
            let x = left + i as f32 * (w + 6.0);
            let r = rect(x, *y, x + w, *y + h);
            let [cr, cg, cb, _] = self.colors.card;
            self.fill(r, 6.0, [cr, cg, cb], 1.0)?;
            if on {
                self.outline(r, 6.0, self.colors.accent, 1.0, 2.0)?;
            } else {
                self.outline(r, 6.0, self.colors.line, 1.0, 1.0)?;
            }
            self.hit(r, Hit::App(action), 6.0)?;
            self.icon(icon, r.left + 16.0, r.top + (h - 22.0) / 2.0, 22.0, self.colors.ink)?;
            self.label(title, rect(r.left + 50.0, r.top + 12.0, r.right - 10.0, r.top + 34.0), 14.0, true, self.colors.ink, 1.0, LEADING)?;
            self.label(
                &detail,
                rect(r.left + 50.0, r.top + 34.0, r.right - 10.0, r.bottom - 8.0),
                12.0,
                false,
                self.colors.ink,
                self.colors.muted,
                LEADING,
            )?;
        }
        *y += h + GAP;
        self.section("Fokus", left, right, y)?;
        let (detail, button, primary) = match &v.focus {
            Some(text) => (text.clone(), "Beenden", false),
            None => ("25 Minuten konzentriert, dann 5 Minuten Pause. Die Figur sitzt still daneben.".to_string(), "Starten", true),
        };
        self.card("Fokus-Timer", &detail, Control::Button(button.into(), Action::Focus, primary), left, right, y)?;
        // Heute am PC (wie `todayCard`)
        let o = &v.overview;
        let bars: Vec<(String, f32, String)> = o.today.cats.iter().take(4).map(|(n, m, t)| (n.clone(), *m as f32, t.clone())).collect();
        self.bars("Heute am PC", &o.today.text, &bars, "Noch nichts gezählt.", true, left, right, y)?;
        self.section("Spielen", left, right, y)?;
        let score = |k: &str| v.data.get("schnick").and_then(|s| s.get(k)).and_then(|n| n.as_u64()).unwrap_or(0);
        let name = if v.name.is_empty() { "Buddy" } else { v.name.as_str() };
        let detail = if v.rps_last.is_empty() {
            format!("Du {} · {name} {} · Unentschieden {}", score("du"), score("buddy"), score("gleich"))
        } else {
            v.rps_last.clone()
        };
        self.card(
            "Schere, Stein, Papier",
            &detail,
            Control::Choices(vec!["Schere".into(), "Stein".into(), "Papier".into()], None, vec![Action::Rps(0), Action::Rps(1), Action::Rps(2)]),
            left,
            right,
            y,
        )?;
        self.card(
            "Wetter-Spiel",
            "Ein Feld um die Figur: Schnee, Regen, Wind und Sonne per Regler einstellen, sie reagiert darauf.",
            Control::Button(if v.wetter_on { "Beenden" } else { "Starten" }.into(), Action::Wetter, !v.wetter_on),
            left,
            right,
            y,
        )?;
        self.card(
            "Korbwerfen",
            "Ball in den Korb werfen: ziehen und loslassen. Die Figur wirft auch mit.",
            Control::Button(if v.ball_on { "Beenden" } else { "Starten" }.into(), Action::Hoop, false),
            left,
            right,
            y,
        )?;
        self.section("Erinnerung und Wecker", left, right, y)?;
        let mins = [5.0, 10.0, 15.0, 30.0, 60.0];
        self.card(
            "Erinnern in",
            "Die Figur klingelt, wenn die Zeit um ist.",
            Control::Choices(mins.iter().map(|m| format!("{m} Min.")).collect(), None, mins.iter().map(|m| Action::Timer(*m)).collect()),
            left,
            right,
            y,
        )?;
        self.card(
            "Eigene Minuten",
            "Zum Beispiel 25 für eine Lern- oder Arbeitsrunde.",
            Control::Button("Eingeben …".into(), Action::AskMinutes, false),
            left,
            right,
            y,
        )?;
        self.card(
            "Wecker",
            "Uhrzeit, zum Beispiel 7:30. Klingelt beim nächsten Mal.",
            Control::Button("Stellen …".into(), Action::AskAlarm, false),
            left,
            right,
            y,
        )?;
        for (i, (label, at)) in v.timers.iter().enumerate() {
            self.card(label, &format!("klingelt um {at}"), Control::Button("Abbrechen".into(), Action::CancelTimer(i), false), left, right, y)?;
        }
        self.card("Klingeln kurz zeigen", "", Control::Button("Zeigen".into(), Action::Ring, false), left, right, y)?;
        Ok(())
    }

    fn figure(&mut self, v: &View, left: f32, right: f32, y: &mut f32) -> Result<()> {
        // alle Figuren als Kacheln
        let tile = 96.0;
        let per_row = ((right - left + GAP) / (tile + GAP)).floor().max(1.0) as usize;
        let rows = v.figures.len().div_ceil(per_row);
        let c = self.frame(left, right, *y, rows as f32 * (tile + GAP) + 50.0)?;
        self.label("Welche Figur", rect(c.left + 20.0, c.top + 10.0, c.right, c.top + 36.0), 14.0, false, self.colors.ink, 1.0, LEADING)?;
        let x0 = c.left + 10.0;
        for (i, (id, name)) in v.figures.iter().enumerate() {
            let (col, row) = ((i % per_row) as f32, (i / per_row) as f32);
            let width = (c.right - c.left - 20.0) / per_row as f32;
            let r =
                rect(x0 + col * width, c.top + 42.0 + row * (tile + GAP), x0 + col * width + width - GAP, c.top + 42.0 + row * (tile + GAP) + tile);
            let chosen = *id == v.figure_id;
            self.tile_frame(r, chosen, false)?;
            self.hit(r, Hit::App(Action::Figure(id.clone())), 8.0)?;
            self.picture_at(&format!("figur:{id}"), r.left + (r.right - r.left - 60.0) / 2.0, r.top + 6.0, 60.0, 60.0)?;
            let short = name.split(" (").next().unwrap_or(name);
            self.label(short, rect(r.left + 4.0, r.bottom - 26.0, r.right - 4.0, r.bottom - 4.0), 11.0, chosen, self.colors.ink, 1.0, CENTER)?;
        }
        *y += rows as f32 * (tile + GAP) + 50.0 + GAP;
        self.section("Name und Aussehen", left, right, y)?;
        let name = v.str("name");
        let detail = if name.is_empty() { "Leer lassen für den normalen Namen.".to_string() } else { name.to_string() };
        self.card("Name", &detail, Control::Button("Ändern …".into(), Action::Name, false), left, right, y)?;
        let size = (v.data.get("groesse").and_then(|g| g.as_f64()).unwrap_or(1.0) * 100.0).round() as u32;
        self.card("Größe", "Tipp: Strg + Mausrad auf der Figur", Control::Size(size), left, right, y)?;
        if v.colors.len() > 1 {
            let farbe = v.str("farbe");
            let chosen = v.colors.iter().position(|(k, _)| k == farbe).or(Some(0));
            // eine Reihe passt neben den Titel, mehr kommen in Reihen unter den Titel
            if v.colors.len() <= 6 {
                self.card(
                    "Farbe",
                    "",
                    Control::Choices(
                        v.colors.iter().map(|(_, l)| l.clone()).collect(),
                        chosen,
                        v.colors.iter().map(|(k, _)| Action::Color(k.clone())).collect(),
                    ),
                    left,
                    right,
                    y,
                )?;
            } else {
                let title = if v.colors.len() > 7 { "Sorte" } else { "Farbe" };
                let options = v.colors.iter().map(|(k, l)| (l.clone(), Action::Color(k.clone()))).collect();
                self.choice_grid(title, "", options, chosen, 6, (left, right), y)?;
            }
        }
        // zweite Figur daneben
        self.section("Zweite Figur", left, right, y)?;
        let second = v.str("zweiteFigur").to_string();
        let mut options: Vec<(Option<String>, String)> = vec![(None, "Aus".into())];
        options.extend(v.figures.iter().map(|(id, name)| (Some(id.clone()), name.split(" (").next().unwrap_or(name).to_string())));
        let chosen = options.iter().position(|(id, _)| id.as_deref().unwrap_or("") == second);
        let options = options.into_iter().map(|(id, l)| (l, Action::SecondFigure(id))).collect();
        self.choice_grid("Zweite Figur daneben", "Die beiden spielen miteinander.", options, chosen, 6, (left, right), y)?;
        if !second.is_empty() {
            let name2 = v.str("name2");
            let detail = if name2.is_empty() { "Leer lassen für den normalen Namen.".to_string() } else { name2.to_string() };
            self.card("Name der zweiten Figur", &detail, Control::Button("Ändern …".into(), Action::Name2, false), left, right, y)?;
            if v.colors2.len() > 1 {
                let farbe2 = v.str("farbe2");
                let chosen = v.colors2.iter().position(|(k, _)| k == farbe2).or(Some(0));
                for (n, chunk) in v.colors2.chunks(6).enumerate() {
                    let title = if n == 0 { "Farbe der zweiten Figur" } else { "" };
                    let sel = chosen.and_then(|c| (c / 6 == n).then_some(c % 6));
                    self.card(
                        title,
                        "",
                        Control::Choices(
                            chunk.iter().map(|(_, l)| l.clone()).collect(),
                            sel,
                            chunk.iter().map(|(k, _)| Action::Color2(k.clone())).collect(),
                        ),
                        left,
                        right,
                        y,
                    )?;
                }
            }
            self.card(
                "Zusammen spielen",
                "Ab und zu High-Five, Fangen, Snack teilen oder ein kurzer Streit um einen Keks.",
                Control::Switch(v.on("zusammenSpielen"), Action::Toggle("zusammenSpielen")),
                left,
                right,
                y,
            )?;
        }
        Ok(())
    }

    fn items(&mut self, v: &View, left: f32, right: f32, y: &mut f32) -> Result<()> {
        let owned = v.list("sammlung");
        let gold = v.list("goldTeile");
        let gold_off = v.list("goldAus");
        let all = buddy_core::scene::ITEMS;
        let have = all.iter().filter(|i| owned.iter().any(|o| o == i.0)).count();
        let c = self.frame(left, right, *y, 64.0)?;
        let share = have as f32 / all.len().max(1) as f32;
        let bar = rect(c.left + 20.0, c.top + 16.0, c.right - 20.0, c.top + 24.0);
        self.fill(bar, 4.0, self.colors.ink, 0.12)?;
        self.fill(rect(bar.left, bar.top, bar.left + (bar.right - bar.left) * share, bar.bottom), 4.0, self.colors.accent, 1.0)?;
        let text = format!(
            "{have} von {} gesammelt{} · neue Teile gibt es im täglichen Geschenk",
            all.len(),
            if gold.is_empty() { String::new() } else { format!(" · {} in Gold", gold.len()) }
        );
        self.label(&text, rect(c.left + 20.0, c.top + 30.0, c.right - 20.0, c.top + 54.0), 12.0, false, self.colors.ink, self.colors.muted, LEADING)?;
        *y += 64.0 + GAP;
        for (slot, name, hint) in SLOTS {
            let list: Vec<_> = all.iter().filter(|i| i.2 == slot).collect();
            let mine: Vec<_> = list.iter().filter(|i| owned.iter().any(|o| o == i.0)).collect();
            self.section(&format!("{name} · {} von {}", mine.len(), list.len()), left, right, y)?;
            let key = buddy_core::stats::slot_key(slot);
            let current = v.str(key).to_string();
            let tile = 84.0;
            let per_row = ((right - left - 20.0 + GAP) / (tile + GAP)).floor().max(1.0) as usize;
            let count = list.len() + 1;
            let rows = count.div_ceil(per_row);
            let height = 40.0 + rows as f32 * (tile + GAP) + 8.0;
            let c = self.frame(left, right, *y, height)?;
            self.label(
                hint,
                rect(c.left + 20.0, c.top + 8.0, c.right - 20.0, c.top + 32.0),
                12.0,
                false,
                self.colors.ink,
                self.colors.muted,
                LEADING,
            )?;
            let width = (c.right - c.left - 20.0) / per_row as f32;
            let cell = |i: usize| {
                let (col, row) = ((i % per_row) as f32, (i / per_row) as f32);
                let top = c.top + 38.0 + row * (tile + GAP);
                rect(c.left + 10.0 + col * width, top, c.left + 10.0 + col * width + width - GAP, top + tile)
            };
            // „Nichts“, dann eigene Teile, dann fehlende als Schatten
            let r = cell(0);
            self.tile_frame(r, current.is_empty(), false)?;
            self.hit(r, Hit::App(Action::Slot(slot, None)), 6.0)?;
            self.label("Nichts", r, 12.0, current.is_empty(), self.colors.ink, 1.0, CENTER)?;
            let missing: Vec<_> = list.iter().filter(|i| !owned.iter().any(|o| o == i.0)).collect();
            for (i, it) in (1..).zip(mine.iter().chain(missing.iter())) {
                let r = cell(i);
                let has = owned.iter().any(|o| o == it.0);
                let is_gold = gold.iter().any(|g| g == it.0) && !gold_off.iter().any(|g| g == it.0);
                let chosen = current == it.0;
                self.tile_frame(r, chosen, it.3 || gold.iter().any(|g| g == it.0))?;
                if has {
                    self.hit(r, Hit::App(Action::Slot(slot, Some(it.0.to_string()))), 6.0)?;
                }
                let pic = format!("teil:{}:{}", it.0, if is_gold { "gold" } else { "" });
                let drawn = slot != "effekt"
                    && self.picture_fit(&pic, rect(r.left + 8.0, r.top + 6.0, r.right - 8.0, r.bottom - 26.0), if has { 1.0 } else { 0.18 })?;
                let label_rect = if drawn { rect(r.left + 3.0, r.bottom - 24.0, r.right - 3.0, r.bottom - 4.0) } else { r };
                self.label(it.1, label_rect, 11.0, chosen, self.colors.ink, if has { 1.0 } else { 0.4 }, CENTER)?;
            }
            *y += height + GAP;
            // Gold-Teile dieses Platzes: Gold an oder aus
            for it in mine.iter().filter(|i| gold.iter().any(|g| g == i.0)) {
                let on = !gold_off.iter().any(|g| g == it.0);
                self.card(
                    &format!("{} in Gold", it.1),
                    "Seltene Gold-Variante aus dem Geschenk.",
                    Control::Switch(on, Action::Gold(it.0.to_string(), !on)),
                    left,
                    right,
                    y,
                )?;
            }
        }
        Ok(())
    }

    fn behaviour(&mut self, v: &View, left: f32, right: f32, y: &mut f32) -> Result<()> {
        let lively = match v.str("lebhaft") {
            "normal" => 1,
            "lebhaft" => 2,
            _ => 0,
        };
        self.card(
            "Wie lebhaft",
            "Ruhig: nur ab und zu etwas Kleines. Lebhaft: tanzt, hüpft und turnt oft.",
            Control::Choices(
                vec!["Ruhig".into(), "Normal".into(), "Lebhaft".into()],
                Some(lively),
                vec![Action::Lively("ruhig"), Action::Lively("normal"), Action::Lively("lebhaft")],
            ),
            left,
            right,
            y,
        )?;
        let sw = |p: &mut Self, title: &str, detail: &str, key: &'static str, y: &mut f32| {
            p.card(title, detail, Control::Switch(v.on(key), Action::Toggle(key)), left, right, y)
        };
        sw(self, "Läuft herum", "Läuft ab und zu ein Stück an der Taskleiste entlang.", "laufen", y)?;
        sw(self, "Schwerkraft", "An: fällt nach unten. Aus: bleibt, wo du sie hinziehst.", "schwerkraft", y)?;
        sw(self, "Auf Fenster setzen", "An den oberen Rand eines Fensters ziehen und loslassen.", "aufFenstern", y)?;
        sw(self, "Springt aufs aktive Fenster", "Springt ab und zu auf das Fenster, in dem du arbeitest.", "fensterSpringen", y)?;
        sw(
            self,
            "Fenster-Parkour",
            "Klettert ab und zu auf deine Fenster, läuft auf den Kanten entlang, springt von Fenster zu Fenster und sitzt mit baumelnden Beinen oben drauf. Schiebst du ein Fenster schnell weg, fällt sie herunter.",
            "parkour",
            y,
        )?;
        self.section("Mitmachen", left, right, y)?;
        sw(self, "Tippt mit", "Tippt auf der Mini-Tastatur, wenn du tippst.", "mittippen", y)?;
        let mic_detail = if v.data.get("energiesparen").and_then(|e| e.as_u64()) == Some(3) {
            "Im Energiesparmodus Hart aus."
        } else {
            "Spricht mit, wenn du redest. Misst nur die Lautstärke, nichts wird aufgenommen."
        };
        sw(self, "Mund bewegt sich mit Mikrofon", mic_detail, "mikrofon", y)?;
        sw(self, "Pausen-Erinnerung", "Nach 60 Minuten Tippen am Stück.", "pausen", y)?;
        sw(self, "Laune", "Füttern, Streicheln und Spielen machen fröhlich, Ignorieren traurig.", "launeAn", y)?;
        self.section("Reagiert auf dich", left, right, y)?;
        sw(
            self,
            "Je nach Programm",
            "Brille beim Coden, wippt bei Musik, leise in Meetings. Nur der Fenstertitel, nichts wird gespeichert.",
            "appReaktionen",
            y,
        )?;
        sw(self, "Zeit am PC", "Streckt sich nach 1 Stunde, gähnt nach 2, fragt nach 3 „Pause?“. Ab 20 Uhr eine Tagesbilanz.", "pcZeit", y)?;
        sw(self, "Maus", "Erschrickt, wenn die Maus schnell vorbeisaust; freut sich, wenn sie kurz auf ihr ruht.", "mausReaktionen", y)?;
        sw(
            self,
            "Claude Code",
            "Tippt mit, solange Claude Code arbeitet, jubelt, wenn es fertig ist, und meldet sich, wenn Claude auf dich wartet. Liest nur, ob sich die Verlaufsdateien ändern, nichts wird verschickt.",
            "claudeCode",
            y,
        )?;
        if v.on("claudeCode") {
            let detail = if !v.cc_error.is_empty() {
                v.cc_error.as_str()
            } else if v.cc_hooks {
                "Verbunden: Claude Code sagt Bescheid, wenn es fertig ist oder um Erlaubnis fragt."
            } else {
                "Trägt zwei kleine Hooks in die Claude-Code-Einstellungen ein. Dann merkt sie sicher, wann Claude fertig ist oder um Erlaubnis fragt. Deine eigenen Einstellungen bleiben, eine Sicherung wird angelegt."
            };
            self.card(
                "Genauer mit Claude Code verbinden",
                detail,
                Control::Button(if v.cc_hooks { "Trennen" } else { "Verbinden" }.into(), Action::CcHooks(!v.cc_hooks), false),
                left,
                right,
                y,
            )?;
        }
        sw(
            self,
            "Claude-Meldung, wenn du die Figur nicht siehst",
            "Im Vollbild oder nach 2 Minuten weg: Windows-Meldung, wenn Claude fertig ist oder auf dich wartet.",
            "claudeMeldung",
            y,
        )?;
        sw(self, "Fangen spielen", "Rennt deinem Mauszeiger hinterher und jubelt, wenn sie ihn erwischt.", "fangen", y)?;
        self.section("Ruhig und aufgeräumt", left, right, y)?;
        sw(self, "Sprüche und Fragen", "Aus: sagt nur noch „Claude ist fertig“, „Claude wartet“ und den Fokus-Timer, ohne Emojis.", "plaudern", y)?;
        if v.on("plaudern") {
            sw(self, "Symbole statt Text", "Nur ein kleines Zeichen wie ☕ oder 🌙 statt einer Sprechblase.", "symbole", y)?;
        }
        sw(self, "Bitte nicht stören – automatisch", "In Meetings und bei Vollbild ganz still.", "autoRuhe", y)?;
        sw(self, "Ans Trinken erinnern", "Hebt alle 1–2 Stunden still ein Glas Wasser.", "trinken", y)?;
        sw(
            self,
            "Desktop aufräumen",
            "Liegen mehr als 30 Dateien auf dem Desktop, fegt sie ab und zu mit einem Besen und guckt vorwurfsvoll. Höchstens alle 2 Stunden.",
            "aufraeumen",
            y,
        )?;
        Ok(())
    }

    fn smoking(&mut self, v: &View, left: f32, right: f32, y: &mut f32) -> Result<()> {
        let r = v.data.get("rauchen").cloned().unwrap_or_default();
        let on = |k: &str| r.get(k).and_then(|x| x.as_bool()) != Some(false);
        self.card(
            "Raucht von selbst",
            "Aus: nur noch per Klick auf die Figur.",
            Control::Switch(on("selbst"), Action::Rauchen("selbst")),
            left,
            right,
            y,
        )?;
        let oft = match r.get("oft").and_then(|x| x.as_str()) {
            Some("selten") => 0,
            Some("oft") => 2,
            _ => 1,
        };
        self.card(
            "Wie oft",
            "Gilt auch für Shisha, Bong, Snus und Getränke.",
            Control::Choices(
                vec!["Selten".into(), "Normal".into(), "Oft".into()],
                Some(oft),
                vec![Action::RauchenOft("selten"), Action::RauchenOft("normal"), Action::RauchenOft("oft")],
            ),
            left,
            right,
            y,
        )?;
        self.card(
            "Zigarette brennt ab",
            "Wird kürzer, ausgedrückt und neu angezündet.",
            Control::Switch(on("abbrennen"), Action::Rauchen("abbrennen")),
            left,
            right,
            y,
        )?;
        self.card("Joint & Bong", "Danach rote Augen und Heißhunger.", Control::Switch(on("effekt"), Action::Rauchen("effekt")), left, right, y)?;
        Ok(())
    }

    fn holidays(&mut self, v: &View, left: f32, right: f32, y: &mut f32) -> Result<()> {
        let e = v.data.get("extras").cloned().unwrap_or_default();
        let on = |k: &str| e.get(k).and_then(|x| x.as_bool()).unwrap_or(!matches!(k, "wetter"));
        let text = |k: &str| e.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let ex = |p: &mut Self, title: &str, detail: &str, key: &'static str, y: &mut f32| -> Result<()> {
            p.card(title, detail, Control::Switch(on(key), Action::Extra(key)), left, right, y)
        };
        ex(self, "Weihnachtsmütze im Dezember", "", "weihnachten", y)?;
        ex(self, "Partyhut an Silvester und Neujahr", "", "silvester", y)?;
        ex(self, "Saison-Teile", "Lichterkette, Feuerwerk, Valentinsherzen, Blumenkranz, Sonnenblume, Martinslaterne.", "saison", y)?;
        ex(self, "Laterne am Abend", "Steht nachts neben der Figur und taucht sie in warmes Licht.", "laterne", y)?;
        ex(self, "Morgens Kaffee, abends Schlafmütze", "Bis halb zehn mit Kaffeebecher, ab 22 Uhr mit Schlafmütze.", "outfits", y)?;
        ex(self, "Hasenohren und Osterei an Ostern", "", "ostern", y)?;
        ex(self, "Kürbis und Fledermäuse an Halloween", "", "halloween", y)?;
        ex(self, "Schnee im Winter", "Dezember bis Februar, mit Schneemann.", "winterschnee", y)?;
        ex(self, "Geburtstag feiern", "Partyhut und Konfetti.", "geburtstag", y)?;
        let date = text("geburtstagDatum");
        let detail = if date.is_empty() { "Tag und Monat, zum Beispiel 17.03.".to_string() } else { format!("Eingetragen: {date}") };
        self.card("Geburtstag", &detail, Control::Button("Eintragen …".into(), Action::Birthday, false), left, right, y)?;
        self.card(
            "Extras kurz zeigen",
            "Alle Feiertags-Sachen einmal ansehen.",
            Control::Button("Zeigen".into(), Action::Preview, false),
            left,
            right,
            y,
        )?;
        self.section("Wetter", left, right, y)?;
        let detail = if v.weather.is_empty() { "Schirm bei Regen, Sonnenbrille bei Sonne, Schnee.".to_string() } else { v.weather.clone() };
        self.card("Wetter anzeigen", &detail, Control::Switch(on("wetter"), Action::Extra("wetter")), left, right, y)?;
        if !v.weather_more.is_empty() {
            self.card("Jetzt", &v.weather_more, Control::Button("Aktualisieren".into(), Action::WeatherNow, false), left, right, y)?;
        }
        let place = e.get("ort").and_then(|o| o.get("name")).and_then(|n| n.as_str()).unwrap_or("").to_string();
        let detail = if place.is_empty() { "Stadt oder Ort. Das Wetter kommt von Open-Meteo.".to_string() } else { place };
        self.card("Ort", &detail, Control::Button("Ändern …".into(), Action::Place, false), left, right, y)?;
        ex(self, "Wetter-Schild neben der Figur", "Mit Temperatur und Regenrisiko.", "temperatur", y)?;
        Ok(())
    }

    fn statistics(&mut self, v: &View, left: f32, right: f32, y: &mut f32) -> Result<()> {
        let o = &v.overview;
        // Tagesbilanz
        let bars: Vec<(String, f32, String)> = o.today.cats.iter().take(6).map(|(n, m, t)| (n.clone(), *m as f32, t.clone())).collect();
        let empty = if o.today.min < 1.0 {
            "Noch nichts gezählt. Zählt nur, wenn du da bist."
        } else {
            "Noch keine Programme erkannt (Code, Musik, Videos …)."
        };
        self.bars("Tagesbilanz", &o.today.text, &bars, empty, true, left, right, y)?;
        if !o.week.is_empty() {
            self.card(
                "Wochenrückblick (letzte 7 Tage)",
                &o.week.join("\n"),
                Control::Button("Als Meldung".into(), Action::Recap, false),
                left,
                right,
                y,
            )?;
        }
        self.section("Tasten", left, right, y)?;
        self.boxes(
            &[
                (thousands(o.keys_today), "Tasten heute"),
                (thousands(o.keys_total), "Tasten gesamt"),
                (thousands(o.keys_record), "Rekord an einem Tag"),
                (o.together.clone(), "Zusammen verbracht"),
            ],
            left,
            right,
            y,
        )?;
        // Charakter
        let ch = &o.character;
        let text = if ch.strength < 0.25 {
            "Noch offen – sie lernt dich gerade kennen.".to_string()
        } else if let Some(top) = ch.top {
            format!("Eher {top}. Spielen macht verspielt, Streicheln und Füttern gemütlich, Fokus und Tippen fleißig.")
        } else {
            "Von allem etwas.".to_string()
        };
        let rows: Vec<(String, f32, String)> = [("Verspielt", ch.spiel), ("Gemütlich", ch.kuschel), ("Fleißig", ch.fleiss)]
            .iter()
            .map(|(n, v)| (n.to_string(), *v as f32, format!("{} %", (v * 100.0).round())))
            .collect();
        self.section("Charakter", left, right, y)?;
        self.bars(&text, "", &rows, "", false, left, right, y)?;
        self.section("Spielzeit", left, right, y)?;
        let play: Vec<(String, &str)> = o.play.iter().map(|(l, n)| (thousands(*n), *l)).collect();
        for chunk in play.chunks(3) {
            self.boxes(chunk, left, right, y)?;
        }
        // Abzeichen
        let got = o.badges.iter().filter(|b| b.1.is_some()).count() + o.play_badges.iter().filter(|b| b.1).count();
        self.section(&format!("Abzeichen · {got} von {}", o.badges.len() + o.play_badges.len()), left, right, y)?;
        let mut all: Vec<(String, Option<String>)> = o
            .badges
            .iter()
            .map(|(m, d)| {
                (format!("{} Tasten", thousands(*m)), d.as_ref().map(|d| if d == "früher" { "erreicht".to_string() } else { short_day(d) }))
            })
            .collect();
        all.extend(o.play_badges.iter().map(|(t, g)| (t.clone(), g.then(|| "erreicht".to_string()))));
        let per_row = 4;
        let tile = 64.0;
        let rows = all.len().div_ceil(per_row);
        let height = rows as f32 * (tile + GAP) + 16.0;
        let c = self.frame(left, right, *y, height)?;
        let width = (c.right - c.left - 16.0) / per_row as f32;
        for (i, (label, date)) in all.iter().enumerate() {
            let (col, row) = ((i % per_row) as f32, (i / per_row) as f32);
            let r = rect(
                c.left + 8.0 + col * width,
                c.top + 8.0 + row * (tile + GAP),
                c.left + 8.0 + (col + 1.0) * width - GAP,
                c.top + 8.0 + row * (tile + GAP) + tile,
            );
            let earned = date.is_some();
            if earned {
                self.fill(r, 6.0, self.colors.gold, 0.16)?;
            } else {
                self.fill(r, 6.0, self.colors.ink, 0.04)?;
            }
            let ink = if earned { self.colors.gold } else { self.colors.ink };
            self.glyph("★", rect(r.left + 6.0, r.top, r.left + 34.0, r.bottom), 18.0, ink)?;
            self.label(
                label,
                rect(r.left + 38.0, r.top + 10.0, r.right - 6.0, r.top + 32.0),
                12.0,
                earned,
                self.colors.ink,
                if earned { 1.0 } else { 0.45 },
                LEADING,
            )?;
            let sub = date.clone().unwrap_or_else(|| "noch nicht".into());
            self.label(
                &sub,
                rect(r.left + 38.0, r.top + 32.0, r.right - 6.0, r.top + 52.0),
                11.0,
                false,
                self.colors.ink,
                self.colors.muted * if earned { 1.0 } else { 0.7 },
                LEADING,
            )?;
        }
        *y += height + GAP;
        Ok(())
    }

    fn system(&mut self, v: &View, left: f32, right: f32, y: &mut f32) -> Result<()> {
        let warn = !v.has_token || v.update.contains("abgelaufen") || v.update.contains("keinen Zugriff");
        let control = if v.update_ready {
            Control::Button("Installieren und neu starten".into(), Action::UpdateInstall, true)
        } else {
            Control::Button("Nach Updates suchen".into(), Action::UpdateCheck, false)
        };
        self.card(&format!("Claude Desktop Buddy {}", v.version), &v.update, control, left, right, y)?;
        let detail = if v.has_token {
            "Ist gespeichert (mit Windows verschlüsselt, nur für dein Konto lesbar)."
        } else {
            "Fehlt noch. Ohne Schlüssel gibt es keine Updates."
        };
        let token_top = *y;
        self.card(
            "Update-Schlüssel",
            detail,
            Control::Button(if v.has_token { "Ändern …" } else { "Eingeben …" }.into(), Action::Token, !v.has_token),
            left,
            right,
            y,
        )?;
        if warn {
            // Warnstreifen links in der Karte (wie die Infoleisten in Windows)
            self.fill(rect(left + 1.0, token_top + 10.0, left + 4.0, token_top + CARD - 10.0), 1.5, self.colors.warn, 1.0)?;
        }
        self.section("Leistung", left, right, y)?;
        let energy =
            v.data.get("energiesparen").and_then(|e| e.as_u64().or_else(|| e.as_bool().map(|b| if b { 2 } else { 0 }))).unwrap_or(0) as usize;
        self.card(
            "Energiesparmodus",
            ["Aus – volle Animation", "Leicht – flüssig, etwas sparsamer", "Mittel – spart deutlich", "Hart – fast nichts, kaum Animation"]
                [energy.min(3)],
            Control::Choices(
                vec!["Aus".into(), "Leicht".into(), "Mittel".into(), "Hart".into()],
                Some(energy.min(3)),
                (0..4).map(Action::Energy).collect(),
            ),
            left,
            right,
            y,
        )?;
        let full = v.data.get("imVollbild").and_then(|x| x.as_bool()).unwrap_or(false);
        self.card("Im Vollbild anzeigen", "Auch über Spielen und Videos.", Control::Switch(full, Action::Toggle("imVollbild")), left, right, y)?;
        self.card("Mit Windows starten", "", Control::Switch(v.autostart, Action::Autostart), left, right, y)?;
        self.section("Hilfe", left, right, y)?;
        self.card(
            "Figur zurückholen",
            "Zurück an ihren Platz unten rechts.",
            Control::Button("Zurückholen".into(), Action::Reset, false),
            left,
            right,
            y,
        )?;
        let (detail, button) = if v.report_copied {
            ("Kopiert ✓ – einfach in den Chat einfügen und schicken.", "Kopiert ✓")
        } else {
            ("Kopiert Version, System und das Ende des Fehler-Logs. Ohne Schlüssel, Fenstertitel oder Ort.", "Kopieren")
        };
        self.card("Fehlerbericht", detail, Control::Button(button.into(), Action::Report, false), left, right, y)?;
        self.card("Fehler-Log", "Was beim Laufen schiefging.", Control::Button("Öffnen".into(), Action::OpenLog, false), left, right, y)?;
        Ok(())
    }

    // ---------- Bausteine ----------

    fn section(&mut self, text: &str, left: f32, right: f32, y: &mut f32) -> Result<()> {
        *y += 10.0;
        self.label(text, rect(left + 2.0, *y, right, *y + 22.0), 14.0, true, self.colors.ink, 1.0, LEADING)?;
        *y += 30.0;
        Ok(())
    }

    fn frame(&self, left: f32, right: f32, top: f32, height: f32) -> Result<D2D_RECT_F> {
        let c = rect(left, top, right, top + height);
        let [r, g, b, a] = self.colors.card;
        self.fill(c, 8.0, [r, g, b], a)?;
        self.outline(c, 8.0, self.colors.line, 1.0, 1.0)?;
        Ok(c)
    }

    fn tile_frame(&self, r: D2D_RECT_F, chosen: bool, golden: bool) -> Result<()> {
        let [cr, cg, cb, _] = self.colors.card;
        self.fill(r, 8.0, [cr, cg, cb], 1.0)?;
        if golden {
            self.fill(r, 8.0, self.colors.gold, 0.10)?;
        }
        if chosen {
            self.outline(r, 8.0, self.colors.accent, 1.0, 2.0)?;
        } else {
            self.outline(r, 8.0, if golden { self.colors.gold } else { self.colors.line }, if golden { 0.85 } else { 1.0 }, 1.0)?;
        }
        Ok(())
    }

    fn card(&mut self, title: &str, detail: &str, control: Control, left: f32, right: f32, y: &mut f32) -> Result<()> {
        // jede weitere Zeile der Erklärung macht die Karte höher
        let extra = detail.lines().count().saturating_sub(1) as f32 * 17.0;
        let c = self.frame(left, right, *y, CARD + extra)?;
        let cw = match &control {
            Control::Switch(..) => 56.0,
            Control::Choices(o, ..) => (o.len() as f32 * 84.0).min(420.0),
            Control::Button(t, ..) => (t.chars().count() as f32 * 7.6 + 36.0).max(120.0),
            Control::Size(_) => 300.0,
        };
        let tr = c.right - cw - 24.0;
        let (tt, tb) = if detail.is_empty() { (c.top, c.bottom) } else { (c.top + 12.0, c.top + 36.0) };
        self.label(title, rect(c.left + 20.0, tt, tr, tb), 14.0, false, self.colors.ink, 1.0, LEADING)?;
        if !detail.is_empty() {
            self.label(
                detail,
                rect(c.left + 20.0, c.top + 34.0, tr, c.top + 56.0 + extra),
                12.0,
                false,
                self.colors.ink,
                self.colors.muted,
                LEADING,
            )?;
        }
        let area = rect(c.right - cw - 16.0, c.top, c.right - 16.0, c.bottom);
        let mid = (c.top + c.bottom) / 2.0;
        match control {
            Control::Switch(on, action) => {
                let key = format!("s{action:?}");
                self.hit(c, Hit::App(action), 8.0)?;
                self.switch_shape(rect(area.right - 40.0, mid - 10.0, area.right, mid + 10.0), on, key)?;
            }
            Control::Choices(options, chosen, actions) => {
                let n = options.len();
                self.segments(rect(area.left, mid - 16.0, area.right, mid + 16.0), options, chosen, actions, n)?;
            }
            Control::Button(text, action, primary) => {
                let b = rect(area.left, mid - 16.0, area.right, mid + 16.0);
                self.button_at(b, &text, action, primary)?;
            }
            Control::Size(value) => {
                self.label(
                    &format!("{value} %"),
                    rect(area.right - 52.0, area.top, area.right, area.bottom),
                    13.0,
                    false,
                    self.colors.ink,
                    1.0,
                    TRAILING,
                )?;
                let share = (value.clamp(10, 300) - 10) as f32 / 290.0;
                let track = rect(area.left + 8.0, mid - 2.0, area.right - 64.0, mid + 2.0);
                self.fill(track, 2.0, self.colors.ink, 0.25)?;
                let x = track.left + share * (track.right - track.left);
                self.fill(rect(track.left, track.top, x, track.bottom), 2.0, self.colors.accent, 1.0)?;
                unsafe {
                    let ring = self.target.CreateSolidColorBrush(&color(self.colors.ink, 0.9), None)?;
                    let dot = self.target.CreateSolidColorBrush(&color(self.colors.accent, 1.0), None)?;
                    self.target.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: mid }, radiusX: 10.0, radiusY: 10.0 }, &ring);
                    self.target.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: mid }, radiusX: 6.0, radiusY: 6.0 }, &dot);
                }
                self.hits.push((rect(track.left, c.top + 8.0, track.right, c.bottom - 8.0), Hit::Slider));
            }
        }
        *y += CARD + extra + GAP;
        Ok(())
    }

    /// Karte mit Balken: Titel, Wert rechts, je Zeile Name, Balken, Text
    #[allow(clippy::too_many_arguments)]
    fn bars(
        &mut self,
        title: &str,
        value: &str,
        rows: &[(String, f32, String)],
        empty: &str,
        relative: bool,
        left: f32,
        right: f32,
        y: &mut f32,
    ) -> Result<()> {
        let height = 48.0 + rows.len().max(1) as f32 * 26.0 + 8.0;
        let c = self.frame(left, right, *y, height)?;
        self.label(
            title,
            rect(c.left + 20.0, c.top + 10.0, c.right - 140.0, c.top + 36.0),
            13.0,
            !relative,
            self.colors.ink,
            if relative { 1.0 } else { self.colors.muted },
            LEADING,
        )?;
        if !value.is_empty() {
            self.label(value, rect(c.right - 200.0, c.top + 8.0, c.right - 20.0, c.top + 38.0), 18.0, true, self.colors.ink, 1.0, TRAILING)?;
        }
        if rows.is_empty() {
            self.label(
                empty,
                rect(c.left + 20.0, c.top + 44.0, c.right - 20.0, c.top + 70.0),
                12.0,
                false,
                self.colors.ink,
                self.colors.muted,
                LEADING,
            )?;
        }
        let max = if relative { rows.iter().map(|r| r.1).fold(1.0, f32::max) } else { 1.0 };
        for (i, (name, v, text)) in rows.iter().enumerate() {
            let top = c.top + 46.0 + i as f32 * 26.0;
            self.label(name, rect(c.left + 20.0, top, c.left + 140.0, top + 22.0), 12.5, false, self.colors.ink, 1.0, LEADING)?;
            let track = rect(c.left + 150.0, top + 8.0, c.right - 110.0, top + 14.0);
            self.fill(track, 3.0, self.colors.ink, 0.1)?;
            let share = (v / max).clamp(0.03, 1.0);
            self.fill(rect(track.left, track.top, track.left + (track.right - track.left) * share, track.bottom), 3.0, self.colors.accent, 1.0)?;
            self.label(text, rect(c.right - 100.0, top, c.right - 20.0, top + 22.0), 12.0, false, self.colors.ink, self.colors.muted, TRAILING)?;
        }
        *y += height + GAP;
        Ok(())
    }

    /// Zahlen-Kästen nebeneinander
    fn boxes<S: AsRef<str>>(&mut self, items: &[(String, S)], left: f32, right: f32, y: &mut f32) -> Result<()> {
        let n = items.len().max(1) as f32;
        let w = (right - left - GAP * (n - 1.0)) / n;
        for (i, (value, label)) in items.iter().enumerate() {
            let l = left + i as f32 * (w + GAP);
            let c = self.frame(l, l + w, *y, 72.0)?;
            self.label(value, rect(c.left + 16.0, c.top + 10.0, c.right - 10.0, c.top + 40.0), 20.0, true, self.colors.ink, 1.0, LEADING)?;
            self.label(
                label.as_ref(),
                rect(c.left + 16.0, c.top + 42.0, c.right - 10.0, c.top + 62.0),
                12.0,
                false,
                self.colors.ink,
                self.colors.muted,
                LEADING,
            )?;
        }
        *y += 72.0 + GAP;
        Ok(())
    }

    /// Strich-Symbol `ICONS[i]` in einem Quadrat (links oben `x`, `y`, Kantenlänge `size`)
    fn icon(&self, i: usize, x: f32, y: f32, size: f32, rgb: [f32; 3]) -> Result<()> {
        let k = size / 24.0;
        let at = |px: f32, py: f32| Vector2 { X: x + px * k, Y: y + py * k };
        unsafe {
            let factory = self.target.GetFactory()?;
            let brush = self.target.CreateSolidColorBrush(&color(rgb, 1.0), None)?;
            let props = D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND,
                endCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND,
                miterLimit: 10.0,
                ..Default::default()
            };
            let stroke = factory.CreateStrokeStyle(&props, None)?;
            let width = 1.6 * k;
            for part in ICONS[i] {
                if let [Seg::Circle(cx, cy, r)] = pfad::parse(part).as_slice() {
                    let e = D2D1_ELLIPSE { point: at(*cx, *cy), radiusX: r * k, radiusY: r * k };
                    self.target.DrawEllipse(&e, &brush, width, &stroke);
                    continue;
                }
                let path = factory.CreatePathGeometry()?;
                let sink = path.Open()?;
                if *part == "GEAR" {
                    // Zahnrad: 8 Zähne zwischen Radius 7 und 9,5
                    for j in 0..=32 {
                        let a = j as f32 / 32.0 * std::f32::consts::TAU;
                        let r = if (j / 2) % 2 == 0 { 9.5 } else { 7.0 };
                        let p = at(12.0 + r * a.cos(), 12.0 + r * a.sin());
                        if j == 0 {
                            sink.BeginFigure(p, D2D1_FIGURE_BEGIN_HOLLOW);
                        } else {
                            sink.AddLine(p);
                        }
                    }
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                } else {
                    let mut open = false;
                    for seg in pfad::parse(part) {
                        match seg {
                            Seg::Move(x, y) => {
                                if open {
                                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                                }
                                sink.BeginFigure(at(x, y), D2D1_FIGURE_BEGIN_HOLLOW);
                                open = true;
                            }
                            // ohne begonnene Figur nichts anhängen (Direct2D würde sonst den Pfad verwerfen)
                            _ if !open => {}
                            Seg::Line(x, y) => sink.AddLine(at(x, y)),
                            Seg::Cubic(v) => {
                                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: at(v[0], v[1]), point2: at(v[2], v[3]), point3: at(v[4], v[5]) })
                            }
                            Seg::Arc(v) => sink.AddArc(&D2D1_ARC_SEGMENT {
                                point: at(v[5], v[6]),
                                size: D2D_SIZE_F { width: v[0] * k, height: v[1] * k },
                                rotationAngle: v[2],
                                sweepDirection: if v[4] > 0.5 { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE },
                                arcSize: if v[3] > 0.5 { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
                            }),
                            Seg::Close => {
                                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                                open = false;
                            }
                            Seg::Circle(..) => {}
                        }
                    }
                    if open {
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    }
                }
                sink.Close()?;
                self.target.DrawGeometry(&path, &brush, width, &stroke);
            }
        }
        Ok(())
    }

    /// Segment-Leiste wie `.seg`: Rand, Trennlinien, gewähltes Feld in Akzentfarbe; `slots` Felder breit
    /// (weniger Optionen lassen rechts Platz, damit Reihen untereinander gleich breite Felder haben)
    fn segments(&mut self, row: D2D_RECT_F, options: Vec<String>, chosen: Option<usize>, actions: Vec<Action>, slots: usize) -> Result<()> {
        let w = (row.right - row.left) / slots.max(1) as f32;
        let bar = rect(row.left, row.top, row.left + w * options.len() as f32, row.bottom);
        let [cr, cg, cb, _] = self.colors.card;
        self.fill(bar, 4.0, [cr, cg, cb], 1.0)?;
        for (i, (o, a)) in options.iter().zip(actions).enumerate() {
            let x = bar.left + i as f32 * w;
            let r = rect(x, bar.top, x + w, bar.bottom);
            let sel = chosen == Some(i);
            if sel {
                self.fill(r, 4.0, self.colors.accent, 1.0)?;
            } else if i > 0 {
                self.fill(rect(x, bar.top + 1.0, x + 1.0, bar.bottom - 1.0), 0.0, self.colors.line, 1.0)?;
            }
            self.hit(r, Hit::App(a), 4.0)?;
            self.label(o, r, 12.5, sel, if sel { self.colors.on_accent } else { self.colors.ink }, 1.0, CENTER)?;
        }
        self.outline(bar, 4.0, self.colors.line, 1.0, 1.0)
    }

    /// Karte mit Titel oben und vielen Optionen darunter, in Reihen zu je `per_row`
    #[allow(clippy::too_many_arguments)]
    fn choice_grid(
        &mut self,
        title: &str,
        detail: &str,
        options: Vec<(String, Action)>,
        chosen: Option<usize>,
        per_row: usize,
        (left, right): (f32, f32),
        y: &mut f32,
    ) -> Result<()> {
        let rows = options.len().div_ceil(per_row.max(1));
        let head = if detail.is_empty() { 46.0 } else { 62.0 };
        let c = self.frame(left, right, *y, head + rows as f32 * 38.0 + 10.0)?;
        self.label(title, rect(c.left + 20.0, c.top + 12.0, c.right - 20.0, c.top + 36.0), 14.0, false, self.colors.ink, 1.0, LEADING)?;
        if !detail.is_empty() {
            self.label(
                detail,
                rect(c.left + 20.0, c.top + 34.0, c.right - 20.0, c.top + 54.0),
                12.0,
                false,
                self.colors.ink,
                self.colors.muted,
                LEADING,
            )?;
        }
        for (n, chunk) in options.chunks(per_row.max(1)).enumerate() {
            let top = c.top + head + n as f32 * 38.0;
            let sel = chosen.and_then(|k| (k / per_row == n).then_some(k % per_row));
            let (labels, actions): (Vec<String>, Vec<Action>) = chunk.iter().cloned().unzip();
            self.segments(rect(c.left + 20.0, top, c.right - 20.0, top + 32.0), labels, sel, actions, per_row)?;
        }
        *y = c.bottom + GAP;
        Ok(())
    }

    /// Knopf wie `.btn`: Kartenfarbe mit Rand, Ecken 4; Hauptknopf in Akzentfarbe
    fn button_at(&mut self, b: D2D_RECT_F, text: &str, action: Action, primary: bool) -> Result<()> {
        if primary {
            self.fill(b, 4.0, self.colors.accent, 1.0)?;
        } else {
            let [cr, cg, cb, _] = self.colors.card;
            self.fill(b, 4.0, [cr, cg, cb], 1.0)?;
            self.outline(b, 4.0, self.colors.ink, 0.12, 1.0)?;
        }
        self.hit(b, Hit::App(action), 4.0)?;
        self.label(text, b, 12.5, primary, if primary { self.colors.on_accent } else { self.colors.ink }, 1.0, CENTER)
    }

    fn switch_shape(&mut self, r: D2D_RECT_F, on: bool, key: String) -> Result<()> {
        // Windows 11: aus = Rand und Knopf in Grau links, an = gefüllt in Akzentfarbe, Knopf rechts; dazwischen gleitet er
        let k = self.ease(key, if on { 1.0 } else { 0.0 });
        let radius = (r.bottom - r.top) / 2.0;
        self.outline(r, radius, self.colors.ink, self.colors.muted * (1.0 - k), 1.0)?;
        self.fill(r, radius, self.colors.accent, k)?;
        let knob = 6.0;
        let x = r.left + 3.0 + knob + (r.right - r.left - 6.0 - 2.0 * knob) * k;
        let mix = |a: [f32; 3], b: [f32; 3]| [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
        let ink = mix(self.colors.ink, self.colors.on_accent);
        let alpha = self.colors.muted + (1.0 - self.colors.muted) * k;
        unsafe {
            let brush = self.target.CreateSolidColorBrush(&color(ink, alpha), None)?;
            self.target.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: r.top + radius }, radiusX: knob, radiusY: knob }, &brush);
        }
        Ok(())
    }

    /// Bild aus dem Programm (gemerkt); None, wenn es keins gibt
    fn bitmap(&mut self, key: &str) -> Result<Option<(ID2D1Bitmap, f32, f32)>> {
        if let Some(b) = self.bitmaps.get(key) {
            return Ok(b.clone());
        }
        let made = match (self.picture)(key) {
            Some(c) if c.width > 0 && c.height > 0 => {
                let (w, h, bgra) = c.to_bgra_scaled(1);
                let props = D2D1_BITMAP_PROPERTIES {
                    pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                    dpiX: 96.0,
                    dpiY: 96.0,
                };
                let bmp = unsafe {
                    self.target.CreateBitmap(D2D_SIZE_U { width: w as u32, height: h as u32 }, Some(bgra.as_ptr().cast()), (w * 4) as u32, &props)?
                };
                Some((bmp, w as f32, h as f32))
            }
            _ => None,
        };
        self.bitmaps.insert(key.to_string(), made.clone());
        Ok(made)
    }

    /// Bild in einen Kasten einpassen (scharf, ganzzahlig vergrößert wenn möglich); ob es eins gab
    fn picture_fit(&mut self, key: &str, area: D2D_RECT_F, opacity: f32) -> Result<bool> {
        let Some((bmp, w, h)) = self.bitmap(key)? else { return Ok(false) };
        let (aw, ah) = (area.right - area.left, area.bottom - area.top);
        let mut k = (aw / w).min(ah / h);
        if k >= 1.0 {
            k = k.floor();
        }
        let (dw, dh) = (w * k, h * k);
        let x = (area.left + (aw - dw) / 2.0).round();
        let y = (area.top + (ah - dh) / 2.0).round();
        unsafe { self.target.DrawBitmap(&bmp, Some(&rect(x, y, x + dw, y + dh)), opacity, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None) };
        Ok(true)
    }

    fn picture_at(&mut self, key: &str, x: f32, y: f32, w: f32, h: f32) -> Result<()> {
        self.picture_fit(key, rect(x, y, x + w, y + h), 1.0).map(|_| ())
    }

    fn hit(&mut self, r: D2D_RECT_F, hit: Hit, radius: f32) -> Result<()> {
        // Hervorheben unter dem Zeiger blendet weich ein und aus
        let over = !self.washed && self.pointer.is_some_and(|at| contains(&r, at));
        self.washed |= over;
        let v = self.ease(format!("h{hit:?}"), if over { 1.0 } else { 0.0 });
        self.fill(r, radius, self.colors.ink, 0.05 * v)?;
        self.hits.push((r, hit));
        Ok(())
    }

    /// Übergang zum Ziel 0…1 in `EASE_SECS`; beim ersten Zeichnen gleich am Ziel. Gibt den weich geformten Stand zurück.
    fn ease(&mut self, key: String, target: f32) -> f32 {
        let step = self.dt / EASE_SECS;
        let v = self.anim.entry(key).or_insert(target);
        *v = if *v < target { (*v + step).min(target) } else { (*v - step).max(target) };
        if *v != target {
            self.moving = true;
        }
        *v * *v * (3.0 - 2.0 * *v)
    }

    fn fill(&self, r: D2D_RECT_F, radius: f32, rgb: [f32; 3], alpha: f32) -> Result<()> {
        if alpha <= 0.0 {
            return Ok(());
        }
        unsafe {
            let brush = self.target.CreateSolidColorBrush(&color(rgb, alpha), None)?;
            self.target.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r, radiusX: radius, radiusY: radius }, &brush);
        }
        Ok(())
    }

    fn outline(&self, r: D2D_RECT_F, radius: f32, rgb: [f32; 3], alpha: f32, width: f32) -> Result<()> {
        let inset = rect(r.left + 0.5, r.top + 0.5, r.right - 0.5, r.bottom - 0.5);
        unsafe {
            let brush = self.target.CreateSolidColorBrush(&color(rgb, alpha), None)?;
            self.target.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: inset, radiusX: radius, radiusY: radius }, &brush, width, None);
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn label(&self, text: &str, r: D2D_RECT_F, size: f32, bold: bool, rgb: [f32; 3], alpha: f32, align: DWRITE_TEXT_ALIGNMENT) -> Result<()> {
        let weight = if bold { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_NORMAL };
        self.text(text, w!("Segoe UI Variable Text"), r, size, weight, rgb, alpha, align)
    }

    fn glyph(&self, text: &str, r: D2D_RECT_F, size: f32, rgb: [f32; 3]) -> Result<()> {
        self.text(text, w!("Segoe UI Symbol"), r, size, DWRITE_FONT_WEIGHT_NORMAL, rgb, 1.0, CENTER)
    }

    /// eine Zeile Text, senkrecht mittig; zu lang: etwas kleiner, dann zwei Zeilen, dann mit „…“
    #[allow(clippy::too_many_arguments)]
    fn text(
        &self,
        text: &str,
        family: PCWSTR,
        r: D2D_RECT_F,
        size: f32,
        weight: DWRITE_FONT_WEIGHT,
        rgb: [f32; 3],
        alpha: f32,
        align: DWRITE_TEXT_ALIGNMENT,
    ) -> Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        let units: Vec<u16> = text.encode_utf16().collect();
        let room = r.right - r.left;
        let make = |size: f32, wrap: bool| -> Result<_> {
            unsafe {
                let f = self.text.CreateTextFormat(family, None, weight, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("de-de"))?;
                f.SetTextAlignment(align)?;
                f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                f.SetWordWrapping(if wrap { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP })?;
                Ok(f)
            }
        };
        unsafe {
            let mut format = make(size, false)?;
            let layout = self.text.CreateTextLayout(&units, &format, f32::MAX, r.bottom - r.top)?;
            let mut m = DWRITE_TEXT_METRICS::default();
            layout.GetMetrics(&mut m)?;
            let mut area = r;
            if m.width > room && room > 0.0 {
                let smaller = (size * room / m.width).max(size * 0.85);
                // kleine Erklärtexte dürfen in eine zweite Zeile umbrechen
                let wrap = size <= 12.5 && m.width * smaller / size > room;
                format = make(smaller, wrap)?;
                if wrap {
                    area = rect(r.left, r.top - 6.0, r.right, r.bottom + 8.0);
                }
                let trimming = DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 };
                let sign = self.text.CreateEllipsisTrimmingSign(&format)?;
                format.SetTrimming(&trimming, &sign)?;
            }
            let brush = self.target.CreateSolidColorBrush(&color(rgb, alpha), None)?;
            self.target.DrawText(
                &units,
                &format,
                &area,
                &brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                Default::default(),
            );
        }
        Ok(())
    }
}

/// „2026-10-18“ → „18.10.26“
fn short_day(day: &str) -> String {
    let p: Vec<&str> = day.split('-').collect();
    if p.len() == 3 {
        format!("am {}.{}.{}", p[2].trim_start_matches('0'), p[1].trim_start_matches('0'), &p[0][p[0].len().saturating_sub(2)..])
    } else {
        day.to_string()
    }
}

const LEADING: DWRITE_TEXT_ALIGNMENT = DWRITE_TEXT_ALIGNMENT_LEADING;
const CENTER: DWRITE_TEXT_ALIGNMENT = DWRITE_TEXT_ALIGNMENT_CENTER;
const TRAILING: DWRITE_TEXT_ALIGNMENT = DWRITE_TEXT_ALIGNMENT_TRAILING;

fn color(rgb: [f32; 3], alpha: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r: rgb[0], g: rgb[1], b: rgb[2], a: alpha }
}
