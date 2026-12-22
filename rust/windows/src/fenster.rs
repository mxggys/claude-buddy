//! Fenster anderer Programme finden (für „Auf Fenster setzen“, „Springt aufs aktive Fenster“ und den
//! Fenster-Parkour), wie `watcher.js` in der Electron-Fassung. Nur Lage und Größe, keine Titel im Log.
//! Zählt nur „echte“ App-Fenster: sichtbar, nicht minimiert/versteckt, mit Titel, kein Overlay/Werkzeugfenster.

use buddy_core::pet::{Desk, Platform, Rect, Side};
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::BOOL;

const SKIP_CLASSES: [&str; 6] =
    ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd", "Windows.UI.Core.CoreWindow", "XamlExplorerHostIslandWindow"];

fn class_name(w: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(w, &mut buf) }.max(0) as usize;
    String::from_utf16_lossy(&buf[..n])
}
fn has_title(w: HWND) -> bool {
    unsafe { GetWindowTextLengthW(w) > 0 }
}
fn cloaked(w: HWND) -> bool {
    let mut v = 0u32;
    unsafe { DwmGetWindowAttribute(w, DWMWA_CLOAKED, (&mut v as *mut u32).cast(), 4).is_ok() && v != 0 }
}
/// sichtbarer Rahmen (ohne den unsichtbaren Schatten-Rand von Windows 10/11)
fn visible_rect(w: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    unsafe {
        if DwmGetWindowAttribute(w, DWMWA_EXTENDED_FRAME_BOUNDS, (&mut r as *mut RECT).cast(), size_of::<RECT>() as u32).is_ok() {
            return Some(r);
        }
        GetWindowRect(w, &mut r).ok().map(|_| r)
    }
}
fn zoomed(w: HWND) -> bool {
    unsafe { IsZoomed(w).as_bool() }
}
fn covers_screen(r: &RECT) -> bool {
    unsafe { r.right - r.left >= GetSystemMetrics(SM_CXSCREEN) && r.bottom - r.top >= GetSystemMetrics(SM_CYSCREEN) }
}

/// App-Fenster von vorne nach hinten mit sichtbarer Lage; `f` gibt `false` zurück, um aufzuhören
fn each_window(skip_topmost: bool, mut f: impl FnMut(HWND, RECT) -> bool) {
    struct Ctx<'a> {
        pid: u32,
        skip_topmost: bool,
        f: &'a mut dyn FnMut(HWND, RECT) -> bool,
    }
    unsafe extern "system" fn cb(w: HWND, l: LPARAM) -> BOOL {
        let ctx = unsafe { &mut *(l.0 as *mut Ctx) };
        unsafe {
            if !IsWindowVisible(w).as_bool() || IsIconic(w).as_bool() || cloaked(w) {
                return true.into();
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(w, Some(&mut pid));
            if pid == ctx.pid || SKIP_CLASSES.contains(&class_name(w).as_str()) {
                return true.into();
            }
            let ex = GetWindowLongPtrW(w, GWL_EXSTYLE) as u32;
            let mut bad = WS_EX_TRANSPARENT.0 | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0;
            if ctx.skip_topmost {
                bad |= WS_EX_TOPMOST.0;
            }
            if ex & bad != 0 || !has_title(w) || GetWindow(w, GW_OWNER).is_ok_and(|o| !o.is_invalid()) {
                return true.into();
            }
            let Some(r) = visible_rect(w) else { return true.into() };
            if r.right - r.left < 120 || r.bottom - r.top < 60 {
                return true.into();
            }
            (ctx.f)(w, r).into()
        }
    }
    let mut ctx = Ctx { pid: unsafe { GetCurrentProcessId() }, skip_topmost, f: &mut f };
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(&mut ctx as *mut Ctx as isize));
    }
}

/// Fenster in der Lage, wie die Figur sie kennt (DIP, bezogen auf den Arbeitsbereich)
#[derive(Clone, Copy)]
pub struct Windows {
    /// Arbeitsbereich in physischen Pixeln, Skalierung
    pub area: RECT,
    pub dpr: f64,
}

impl Windows {
    fn dip(&self, r: &RECT) -> Rect {
        Rect {
            left: (r.left - self.area.left) as f64 / self.dpr,
            top: (r.top - self.area.top) as f64 / self.dpr,
            width: (r.right - r.left) as f64 / self.dpr,
            height: (r.bottom - r.top) as f64 / self.dpr,
        }
    }
    fn x_phys(&self, x: f64) -> f64 {
        self.area.left as f64 + x * self.dpr
    }
    fn y_phys(&self, y: f64) -> f64 {
        self.area.top as f64 + y * self.dpr
    }

    /// Fenster, auf dessen Oberkante (x, y) liegt (physische Pixel); liegt der Punkt vorher mitten in
    /// einem anderen Fenster, ist die Kante verdeckt
    fn window_edge_at(x: i32, y: i32, above: i32, below: i32) -> Option<(HWND, RECT)> {
        let mut found = None;
        each_window(false, |w, r| {
            if x < r.left || x > r.right {
                return true;
            }
            if y >= r.top - above && y <= r.top + below {
                found = Some((w, r));
                return false;
            }
            !(y > r.top && y < r.bottom)
        });
        found
    }

    /// aktuelle Lage eines Fensters; `None`, wenn es zu, versteckt oder minimiert ist
    pub fn rect_of(&self, id: u64) -> Option<Rect> {
        let w = HWND(id as usize as *mut _);
        unsafe {
            if !IsWindow(Some(w)).as_bool() || !IsWindowVisible(w).as_bool() || IsIconic(w).as_bool() || cloaked(w) {
                return None;
            }
        }
        visible_rect(w).map(|r| self.dip(&r))
    }
}

fn id_of(w: HWND) -> u64 {
    w.0 as usize as u64
}

impl Desk for Windows {
    fn edge_near(&self, x: f64, y: f64, w: f64, h: f64) -> Option<(u64, Rect, Side)> {
        let k = self.dpr;
        let (bx, by, bw, bh) = (self.x_phys(x), self.y_phys(y), w * k, h * k);
        let (cx, cy, foot) = (bx + bw / 2.0, by + bh / 2.0, by + bh);
        let side = 40.0 * k;
        let room = 12.0 * k;
        let (vx, vy, vw, vh) = unsafe {
            (
                GetSystemMetrics(SM_XVIRTUALSCREEN) as f64,
                GetSystemMetrics(SM_YVIRTUALSCREEN) as f64,
                GetSystemMetrics(SM_CXVIRTUALSCREEN) as f64,
                GetSystemMetrics(SM_CYVIRTUALSCREEN) as f64,
            )
        };
        let mut found = None;
        each_window(true, |hw, r| {
            if covers_screen(&r) && !zoomed(hw) {
                return true;
            }
            let (l, t, rt, b) = (r.left as f64, r.top as f64, r.right as f64, r.bottom as f64);
            let over_x = cx >= l - bw * 0.4 && cx <= rt + bw * 0.4;
            let over_y = cy >= t && cy <= b;
            // Ränder am Bildschirmrand (maximierte Fenster) zählen nicht
            let maxed = zoomed(hw);
            let can_left = !maxed && l > vx + room;
            let can_right = !maxed && rt < vx + vw - room;
            let can_bottom = !maxed && b < vy + vh - room - bh * 0.5;
            let edge = if over_x && foot >= t - 50.0 * k && foot <= t + 110.0 * k {
                Some(Side::Top)
            } else if can_left && over_y && (cx - l).abs() <= side + bw / 2.0 {
                Some(Side::Left)
            } else if can_right && over_y && (cx - rt).abs() <= side + bw / 2.0 {
                Some(Side::Right)
            } else if can_bottom && cx >= l && cx <= rt && (by - b).abs() <= side + bh * 0.3 {
                Some(Side::Bottom)
            } else {
                None
            };
            if let Some(e) = edge {
                found = Some((id_of(hw), self.dip(&r), e));
                return false;
            }
            !(cx > l && cx < rt && cy > t && cy < b) // mitten im Fenster: keine Kante
        });
        found
    }

    fn foreground(&self) -> Option<(u64, Rect)> {
        let fg = unsafe { GetForegroundWindow() };
        if fg.is_invalid() || zoomed(fg) || SKIP_CLASSES.contains(&class_name(fg).as_str()) {
            return None;
        }
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(fg, Some(&mut pid)) };
        if pid == unsafe { GetCurrentProcessId() } {
            return None;
        }
        let r = visible_rect(fg)?;
        // Mitte der Oberkante muss frei sein (nicht von einem anderen Fenster verdeckt)
        let (hit, rect) = Self::window_edge_at((r.left + r.right) / 2, r.top + 4, 8, 8)?;
        if hit != fg || rect.top < self.area.top + 20 {
            return None;
        }
        Some((id_of(fg), self.dip(&rect)))
    }

    fn platforms(&self) -> Vec<Platform> {
        let min_top = self.area.top + 30;
        let mut out = Vec::new();
        let mut front: Vec<RECT> = Vec::new();
        each_window(false, |hw, r| {
            if covers_screen(&r) && !zoomed(hw) {
                return true;
            }
            let mut segs = vec![(r.left, r.right)];
            for f in &front {
                if !(f.top < r.top + 2 && f.bottom > r.top - 2) {
                    continue; // verdeckt die Kante nicht
                }
                segs = segs
                    .into_iter()
                    .flat_map(|(a, b)| {
                        if f.right <= a || f.left >= b {
                            return vec![(a, b)];
                        }
                        let mut parts = Vec::new();
                        if f.left > a {
                            parts.push((a, f.left));
                        }
                        if f.right < b {
                            parts.push((f.right, b));
                        }
                        parts
                    })
                    .collect();
                if segs.is_empty() {
                    break;
                }
            }
            front.push(r);
            if !segs.is_empty() && r.top > min_top && !zoomed(hw) {
                let rect = self.dip(&r);
                let x = |v: i32| (v - self.area.left) as f64 / self.dpr;
                out.push(Platform { id: id_of(hw), rect, segs: segs.into_iter().map(|(a, b)| (x(a), x(b))).collect() });
            }
            out.len() < 24 && front.len() < 60
        });
        out
    }
}

// ---------- Ausflug auf den Nachbar-Bildschirm ----------

/// Bildschirme direkt links (−1) oder rechts (1) neben dem Hauptbildschirm, die mindestens 200 Pixel
/// in der Höhe überlappen, mit ihrem Arbeitsbereich
pub fn neighbors() -> Vec<(i32, RECT)> {
    use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO};
    unsafe extern "system" fn cb(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
        let list = unsafe { &mut *(l.0 as *mut Vec<MONITORINFO>) };
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if unsafe { GetMonitorInfoW(m, &mut mi) }.as_bool() {
            list.push(mi);
        }
        true.into()
    }
    let mut list: Vec<MONITORINFO> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(cb), LPARAM(&mut list as *mut _ as isize));
    }
    let Some(prim) = list.iter().find(|m| m.dwFlags & 1 != 0).map(|m| m.rcMonitor) else { return Vec::new() };
    let mut out = Vec::new();
    for m in list.iter().filter(|m| m.dwFlags & 1 == 0) {
        let b = m.rcMonitor;
        let overlap = prim.bottom.min(b.bottom) - prim.top.max(b.top);
        if overlap < 200 {
            continue;
        }
        if (b.left - prim.right).abs() <= 2 {
            out.push((1, m.rcWork));
        }
        if (b.right - prim.left).abs() <= 2 {
            out.push((-1, m.rcWork));
        }
    }
    out
}

/// Skalierung des Bildschirms, auf dem ein Bereich liegt
pub fn dpr_of(area: &RECT) -> Option<f64> {
    use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromRect};
    use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
    let (mut x, mut y) = (0u32, 0u32);
    unsafe {
        let m = MonitorFromRect(area, MONITOR_DEFAULTTONEAREST);
        GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y).ok()?;
    }
    (x > 0).then_some(x as f64 / 96.0)
}
