//! Kleines Eingabefenster (Text, OK, Abbrechen) für „Eigene Minuten“ und „Wecker stellen“.
//! Eigene Nachrichtenschleife: nur aufrufen, wenn gerade nichts anderes ausgeliehen ist.

use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateFontW, DeleteObject, FW_NORMAL, HFONT, HGDIOBJ};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

const ID_EDIT: i32 = 10;
const IDOK_: usize = 1;
const IDCANCEL_: usize = 2;

thread_local! {
    /// None: läuft noch; Some(Some(text)): OK; Some(None): abgebrochen
    static RESULT: RefCell<Option<Option<String>>> = const { RefCell::new(None) };
}

unsafe extern "system" fn proc_(window: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let id = wparam.0 & 0xffff;
            if id == IDOK_ || id == IDCANCEL_ {
                let text = (id == IDOK_).then(|| unsafe {
                    let edit = GetDlgItem(Some(window), ID_EDIT).unwrap_or_default();
                    // ganz lesen: neue GitHub-Schlüssel (github_pat_…) haben über 90 Zeichen
                    let mut buf = vec![0u16; GetWindowTextLengthW(edit).max(0) as usize + 1];
                    let n = GetWindowTextW(edit, &mut buf);
                    String::from_utf16_lossy(&buf[..n.max(0) as usize])
                });
                RESULT.with(|r| *r.borrow_mut() = Some(text));
                return LRESULT(0);
            }
        }
        WM_CLOSE => {
            RESULT.with(|r| *r.borrow_mut() = Some(None));
            return LRESULT(0);
        }
        _ => {}
    }
    unsafe { DefWindowProcW(window, msg, wparam, lparam) }
}

/// fragt einen kurzen Text ab (None: abgebrochen)
pub fn ask_text(title: &str, label: &str, hint: &str, value: &str) -> Option<String> {
    unsafe {
        let instance = GetModuleHandleW(None).ok()?;
        let class = w!("ClaudeBuddyAsk");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc_),
            hInstance: instance.into(),
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: windows::Win32::Graphics::Gdi::HBRUSH((15 + 1) as usize as *mut _), // COLOR_BTNFACE + 1,
            ..Default::default()
        };
        RegisterClassW(&wc);
        let k = GetDpiForSystem() as f64 / 96.0;
        let s = |v: f64| (v * k).round() as i32;
        let (cw, ch) = (s(340.0), s(150.0));
        let mut r = RECT { left: 0, top: 0, right: cw, bottom: ch };
        let style = WS_CAPTION | WS_SYSMENU | WS_POPUP;
        let _ = AdjustWindowRectEx(&mut r, style, false, WS_EX_DLGMODALFRAME | WS_EX_TOPMOST);
        let (ww, wh) = (r.right - r.left, r.bottom - r.top);
        let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let window = CreateWindowExW(
            WS_EX_DLGMODALFRAME | WS_EX_TOPMOST,
            class,
            &HSTRING::from(title),
            style,
            (sw - ww) / 2,
            (sh - wh) / 2,
            ww,
            wh,
            None,
            None,
            Some(instance.into()),
            None,
        )
        .ok()?;
        let font: HFONT = CreateFontW(
            -s(12.0),
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            0,
            w!("Segoe UI"),
        );
        let child = |cls: PCWSTR, text: &str, style: WINDOW_STYLE, x: f64, y: f64, w: f64, h: f64, id: i32| {
            let c = CreateWindowExW(
                if cls == w!("EDIT") { WS_EX_CLIENTEDGE } else { Default::default() },
                cls,
                &HSTRING::from(text),
                WS_CHILD | WS_VISIBLE | style,
                s(x),
                s(y),
                s(w),
                s(h),
                Some(window),
                Some(HMENU(id as isize as *mut _)),
                Some(instance.into()),
                None,
            )
            .unwrap_or_default();
            SendMessageW(c, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
            c
        };
        child(w!("STATIC"), label, WINDOW_STYLE(0), 14.0, 12.0, 312.0, 18.0, 0);
        let edit = child(w!("EDIT"), value, WS_TABSTOP | WINDOW_STYLE(ES_AUTOHSCROLL as u32), 14.0, 34.0, 312.0, 24.0, ID_EDIT);
        child(w!("STATIC"), hint, WINDOW_STYLE(0), 14.0, 64.0, 312.0, 34.0, 0);
        child(w!("BUTTON"), "OK", WS_TABSTOP | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32), 150.0, 108.0, 82.0, 28.0, IDOK_ as i32);
        child(w!("BUTTON"), "Abbrechen", WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32), 244.0, 108.0, 82.0, 28.0, IDCANCEL_ as i32);
        SendMessageW(edit, 0x00B1 /* EM_SETSEL */, Some(WPARAM(0)), Some(LPARAM(-1)));
        let _ = ShowWindow(window, SW_SHOW);
        let _ = SetForegroundWindow(window);
        let _ = SetFocus(Some(edit));
        RESULT.with(|r| *r.borrow_mut() = None);
        let mut msg = MSG::default();
        let result = loop {
            if let Some(done) = RESULT.with(|r| r.borrow_mut().take()) {
                break done;
            }
            if !GetMessageW(&mut msg, None, 0, 0).as_bool() {
                // Programm wird beendet: Nachricht für die äußere Schleife zurücklegen
                PostQuitMessage(msg.wParam.0 as i32);
                break None;
            }
            if !IsDialogMessageW(window, &msg).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        };
        let _ = DestroyWindow(window);
        let _ = DeleteObject(HGDIOBJ(font.0));
        result
    }
}
