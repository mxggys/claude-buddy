//! Claude Desktop Buddy (Rust), Vorschau aus Etappe 0: zeigt deine Figur unten rechts über der Taskleiste,
//! sie atmet, blinzelt und schaut zur Maus. Ziehen mit der linken Maustaste, loslassen: fällt zurück auf die
//! Taskleiste. Rechtsklick beendet. Liest Figur und Farbe aus den Einstellungen der Electron-Version.
//! Zweck: zeigen, wie wenig Arbeitsspeicher die native Fassung braucht (Task-Manager).
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    eprintln!("Die Vorschau läuft nur unter Windows.");
}

#[cfg(windows)]
fn main() {
    win::run();
}

#[cfg(windows)]
mod win {
    use std::cell::RefCell;
    use std::mem::size_of;

    use buddy_core::canvas::Canvas;
    use buddy_core::sprites::Figure;
    use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
    use windows::Win32::Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS,
        DeleteDC, DeleteObject, GetDC, HGDIOBJ, ReleaseDC, SelectObject,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::ProcessStatus::{K32EmptyWorkingSet, K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::Threading::GetCurrentProcess;
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem, SetProcessDpiAwarenessContext};
    use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::w;

    const TICK_MS: u32 = 33;

    struct App {
        window: HWND,
        fig: Figure,
        scale: usize,
        /// linke obere Ecke des Fensters (physische Pixel)
        x: f64,
        y: f64,
        vy: f64,
        on_ground: bool,
        drag: Option<(i32, i32)>,
        t: f64,
        next_blink: f64,
        blink_until: f64,
        shown: String,
        sprite: Canvas,
        click_through: bool,
        work: RECT,
    }

    thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; }

    /// Figur und Farbe aus %APPDATA%\claude-buddy\einstellungen.json (sonst Mini-Claude in Original)
    fn chosen_figure() -> Figure {
        let path = std::env::var("APPDATA").map(|a| std::path::Path::new(&a).join("claude-buddy").join("einstellungen.json"));
        let settings: serde_json::Value =
            path.ok().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let id = settings["figur"].as_str().unwrap_or("claude");
        let farbe = settings["farbe"].as_str().unwrap_or("original");
        Figure::load(&format!("{id}:{farbe}"))
            .or_else(|| Figure::load(&format!("{id}:original")))
            .or_else(|| Figure::load("claude:original"))
            .expect("Figuren fehlen")
    }

    pub fn run() {
        unsafe {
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
            let fig = chosen_figure();
            let dpi = GetDpiForSystem().max(96) as f64 / 96.0;
            let scale = ((fig.scale * dpi).round() as usize).max(1);
            let mut work = RECT::default();
            let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some((&mut work as *mut RECT).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
            let pad = fig.pad.max(0) as usize;
            let (ww, wh) = ((fig.width + pad * 2) * scale, (fig.height + pad * 2) * scale);
            let x = (work.right - ww as i32 - 24) as f64;
            let y = (work.bottom - wh as i32) as f64;
            let window = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
                class,
                w!("Claude Desktop Buddy (Rust) [flora-surface none]"),
                WS_POPUP,
                x as i32,
                y as i32,
                ww as i32,
                wh as i32,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .expect("Fenster");
            let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
            APP.with(|a| {
                *a.borrow_mut() = Some(App {
                    window,
                    fig,
                    scale,
                    x,
                    y,
                    vy: 0.0,
                    on_ground: true,
                    drag: None,
                    t: 0.0,
                    next_blink: 3.0,
                    blink_until: 0.0,
                    shown: String::new(),
                    sprite: Canvas::new(1, 1),
                    click_through: true,
                    work,
                })
            });
            SetTimer(Some(window), 1, TICK_MS, None);
            // nach dem Start einmal aufräumen: was beim Laden gebraucht wurde, gibt Windows wieder frei
            SetTimer(Some(window), 2, 3000, None);
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    impl App {
        fn tick(&mut self) {
            let dt = TICK_MS as f64 / 1000.0;
            self.t += dt;
            // Blinzeln alle 3–7 s, Atmen 1,5 s ein / 1,9 s aus
            if self.t > self.next_blink {
                self.blink_until = self.t + 0.14;
                self.next_blink = self.t + 3.0 + (self.t * 7.31).sin().abs() * 4.0;
            }
            // Schwerkraft nach dem Loslassen
            if self.drag.is_none() && !self.on_ground {
                self.vy += 2200.0 * dt;
                self.y += self.vy * dt;
                let floor = (self.work.bottom - self.height()) as f64;
                if self.y >= floor {
                    self.y = floor;
                    self.vy = 0.0;
                    self.on_ground = true;
                }
            }
            let frame = if self.drag.is_some() {
                if (self.t / 0.14) as i64 % 2 == 1 { "drag1" } else { "drag2" }
            } else if !self.on_ground {
                "flap"
            } else if self.blink_until > self.t {
                "blink"
            } else if self.t % 3.4 < 1.5 {
                "breathe"
            } else {
                "idle"
            };
            let look = self.look();
            let key = format!("{frame}{look:?}");
            let mut cursor = POINT::default();
            unsafe {
                let _ = GetCursorPos(&mut cursor);
            }
            if key != self.shown {
                self.shown = key;
                self.sprite = self.fig.compose(frame, false, look);
                self.present();
            } else if self.drag.is_some() || !self.on_ground {
                self.present();
            }
            // durchklickbar, außer der Zeiger liegt auf der Figur
            let over = self.sprite.alpha((cursor.x - self.x as i32) / self.scale as i32, (cursor.y - self.y as i32) / self.scale as i32) > 0;
            let through = !over && self.drag.is_none();
            if through != self.click_through {
                self.click_through = through;
                unsafe {
                    let ex = GetWindowLongPtrW(self.window, GWL_EXSTYLE);
                    let t = WS_EX_TRANSPARENT.0 as isize;
                    SetWindowLongPtrW(self.window, GWL_EXSTYLE, if through { ex | t } else { ex & !t });
                }
            }
        }
        fn height(&self) -> i32 {
            ((self.fig.height + self.fig.pad.max(0) as usize * 2) * self.scale) as i32
        }
        /// Pupillen Richtung Mauszeiger (−1…1)
        fn look(&self) -> (i32, i32) {
            let mut p = POINT::default();
            unsafe {
                let _ = GetCursorPos(&mut p);
            }
            let cx = self.x + (self.sprite.width * self.scale) as f64 / 2.0;
            let cy = self.y + (self.sprite.height * self.scale) as f64 / 2.0;
            let s = |d: f64| {
                if d > 60.0 {
                    1
                } else if d < -60.0 {
                    -1
                } else {
                    0
                }
            };
            (s(p.x as f64 - cx), s(p.y as f64 - cy))
        }
        fn present(&self) {
            let (w, h, px) = self.sprite.to_bgra_scaled(self.scale);
            unsafe {
                let screen = GetDC(None);
                let memory = CreateCompatibleDC(Some(screen));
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
                if let Ok(bitmap) = CreateDIBSection(Some(memory), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
                    std::ptr::copy_nonoverlapping(px.as_ptr(), bits.cast::<u8>(), px.len());
                    let previous = SelectObject(memory, HGDIOBJ(bitmap.0));
                    let blend =
                        BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
                    let pos = POINT { x: self.x as i32, y: self.y as i32 };
                    let size = SIZE { cx: w as i32, cy: h as i32 };
                    let _ = UpdateLayeredWindow(
                        self.window,
                        Some(screen),
                        Some(&pos),
                        Some(&size),
                        Some(memory),
                        Some(&POINT::default()),
                        COLORREF(0),
                        Some(&blend),
                        ULW_ALPHA,
                    );
                    SelectObject(memory, previous);
                    let _ = DeleteObject(HGDIOBJ(bitmap.0));
                }
                let _ = DeleteDC(memory);
                ReleaseDC(None, screen);
            }
        }
    }

    /// Arbeitsspeicher wie im Task-Manager (privat genutzt), in MB
    pub fn memory_mb() -> f64 {
        let mut c = PROCESS_MEMORY_COUNTERS { cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32, ..Default::default() };
        unsafe {
            let _ = K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb);
        }
        c.WorkingSetSize as f64 / 1_048_576.0
    }

    unsafe extern "system" fn proc_(window: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        let x = (lparam.0 & 0xffff) as i16 as i32;
        let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
        let with = |f: &mut dyn FnMut(&mut App)| {
            APP.with(|a| {
                if let Some(app) = a.borrow_mut().as_mut() {
                    f(app)
                }
            })
        };
        match msg {
            WM_TIMER if wparam.0 == 1 => with(&mut |app| app.tick()),
            WM_TIMER if wparam.0 == 2 => unsafe {
                let _ = KillTimer(Some(window), 2);
                let _ = K32EmptyWorkingSet(GetCurrentProcess());
                let _ = memory_mb();
            },
            WM_LBUTTONDOWN => with(&mut |app| {
                app.drag = Some((x, y));
                unsafe {
                    SetCapture(window);
                }
            }),
            WM_MOUSEMOVE => with(&mut |app| {
                if let Some((gx, gy)) = app.drag {
                    let mut p = POINT::default();
                    unsafe {
                        let _ = GetCursorPos(&mut p);
                    }
                    app.x = (p.x - gx) as f64;
                    app.y = (p.y - gy) as f64;
                    app.on_ground = false;
                    app.vy = 0.0;
                }
            }),
            WM_LBUTTONUP => with(&mut |app| {
                app.drag = None;
                app.shown.clear();
                unsafe {
                    let _ = ReleaseCapture();
                }
            }),
            WM_RBUTTONUP => unsafe { PostQuitMessage(0) },
            WM_DESTROY => unsafe { PostQuitMessage(0) },
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            _ => return unsafe { DefWindowProcW(window, msg, wparam, lparam) },
        }
        LRESULT(0)
    }
}
