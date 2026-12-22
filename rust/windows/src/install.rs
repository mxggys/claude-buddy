//! Installer und Umstieg von Electron. Dieselbe .exe ist App und Installer: als
//! `Claude-Desktop-Buddy-Setup-….exe` gestartet (oder von electron-updater mit `--updated`) installiert sie sich.
//!
//! Ablauf: laufende Figuren beenden (Rust und Electron), Einstellungen und Update-Schlüssel der Electron-Fassung
//! übernehmen, die Electron-Fassung mit ihrem eigenen Deinstaller still entfernen, sich nach
//! `%LOCALAPPDATA%\Programs\ClaudeDesktopBuddy` kopieren, Startmenü, Autostart und „Apps“-Eintrag anlegen, starten.
//! Ohne Administratorrechte: alles liegt im Benutzerprofil. Einstellungen bleiben beim Entfernen erhalten.

use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use buddy_core::umstieg::{
    ELECTRON_DIRS, ELECTRON_NAMES, ELECTRON_TOKEN, RUST_TOKEN, electron_key_blob, is_electron_autostart, split_command, split_v10,
};
use buddy_core::update::{base64_decode, base64_encode};
use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HWND, LPARAM, WAIT_TIMEOUT, WPARAM};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, REG_DWORD, REG_SZ, RRF_RT_REG_SZ, RegCloseKey, RegDeleteKeyValueW, RegDeleteTreeW, RegEnumKeyExW,
    RegEnumValueW, RegGetValueW, RegOpenKeyExW, RegSetKeyValueW,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, QueryFullProcessImageNameW,
    TerminateProcess, WaitForSingleObject,
};
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_LocalAppData, FOLDERID_Programs, FOLDERID_RoamingAppData, FOLDERID_UserProgramFiles, IShellLinkW, KF_FLAG_CREATE,
    SHGetKnownFolderPath, ShellLink,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowThreadProcessId, IDYES, MB_ICONERROR, MB_ICONQUESTION, MB_OK, MB_YESNO, MessageBoxW, PostMessageW, WM_CLOSE,
};
use windows::core::{BOOL, GUID, HSTRING, Interface, PCWSTR, PWSTR, w};

const UNINSTALL_ROOT: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall";
const UNINSTALL: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ClaudeDesktopBuddy");
pub const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// Autostart-Name; die Vorschau hieß „ClaudeBuddyRust“
pub const RUN_NAME: PCWSTR = w!("ClaudeDesktopBuddy");
const OLD_RUN_NAME: PCWSTR = w!("ClaudeBuddyRust");
const FOLDER: &str = "ClaudeDesktopBuddy";
const EXE: &str = "ClaudeBuddy.exe";
const SHORTCUT: &str = "Claude Desktop Buddy.lnk";
const CLASS: &str = "ClaudeBuddyRust";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// was die Electron-Fassung hinterlassen hat
#[derive(Default, Debug)]
struct Electron {
    /// Deinstaller-Befehle (still) aus den „Apps“-Einträgen
    uninstall: Vec<String>,
    autostart: bool,
    desktop_shortcut: bool,
}

/// installieren und, wenn gewünscht, danach starten
pub fn install(silent: bool, run: bool) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    log!("installer: start ({} {})", if silent { "still" } else { "mit Fenster" }, env!("CARGO_PKG_VERSION"));
    match install_steps() {
        Ok(exe) => {
            log!("installer: fertig");
            if run {
                let _ = std::process::Command::new(&exe).arg("--nach-update").spawn();
            }
        }
        Err(e) => {
            log!("installer: {e}");
            if !silent {
                message(&format!("Claude Desktop Buddy ließ sich nicht installieren:\n{e}"), MB_OK | MB_ICONERROR);
            }
        }
    }
}

fn install_steps() -> Result<PathBuf, String> {
    let own = std::env::current_exe().map_err(|e| e.to_string())?;
    let folder = known_folder(&FOLDERID_UserProgramFiles).ok_or("Programmordner fehlt")?.join(FOLDER);
    let exe = folder.join(EXE);
    let fresh = read_string(UNINSTALL, w!("DisplayVersion")).is_none();
    let rust_autostart = read_string(RUN, RUN_NAME).is_some() || read_string(RUN, OLD_RUN_NAME).is_some();

    // 1. laufende Figuren beenden
    close_rust();
    let electron = find_electron();
    stop_electron();

    // 2. Einstellungen und Update-Schlüssel übernehmen (vor dem Entfernen)
    if let Err(e) = migrate() {
        log!("installer: übernehmen: {e}");
    }

    // 3. Electron-Fassung entfernen
    for cmd in &electron.uninstall {
        run_uninstaller(cmd);
    }
    remove_electron_autostart();

    // 4. sich selbst an den festen Ort legen
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    if !same_file(&own, &exe) {
        let data = std::fs::read(&own).map_err(|e| format!("eigene Datei: {e}"))?;
        let staged = folder.join(format!("{EXE}.neu"));
        std::fs::write(&staged, &data).map_err(|e| format!("{}: {e}", staged.display()))?;
        let started = Instant::now();
        while let Err(e) = std::fs::rename(&staged, &exe) {
            if started.elapsed() > Duration::from_secs(10) {
                let _ = std::fs::remove_file(&staged);
                return Err(format!("{} ließ sich nicht ersetzen: {e}", exe.display()));
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    // 5. Startmenü, Desktop, „Apps“, Autostart
    if let Some(programs) = known_folder(&FOLDERID_Programs) {
        let _ = shortcut(&exe, &programs.join(SHORTCUT));
    }
    if electron.desktop_shortcut || (fresh && electron.uninstall.is_empty()) {
        if let Some(desktop) = known_folder(&FOLDERID_Desktop) {
            let _ = shortcut(&exe, &desktop.join(SHORTCUT));
        }
    }
    let quoted = format!("\"{}\"", exe.display());
    let size = std::fs::metadata(&exe).map(|m| m.len()).unwrap_or(0);
    write_string(UNINSTALL, w!("DisplayName"), "Claude Desktop Buddy");
    write_string(UNINSTALL, w!("DisplayVersion"), env!("CARGO_PKG_VERSION"));
    write_string(UNINSTALL, w!("Publisher"), "Claude Desktop Buddy");
    write_string(UNINSTALL, w!("DisplayIcon"), &exe.display().to_string());
    write_string(UNINSTALL, w!("InstallLocation"), &folder.display().to_string());
    write_string(UNINSTALL, w!("UninstallString"), &format!("{quoted} --uninstall"));
    write_string(UNINSTALL, w!("QuietUninstallString"), &format!("{quoted} --uninstall --silent"));
    write_number(UNINSTALL, w!("NoModify"), 1);
    write_number(UNINSTALL, w!("NoRepair"), 1);
    write_number(UNINSTALL, w!("EstimatedSize"), size.div_ceil(1024) as u32);
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, OLD_RUN_NAME);
    }
    if electron.autostart || rust_autostart || (fresh && electron.uninstall.is_empty()) {
        write_string(RUN, RUN_NAME, &quoted);
    }

    // 6. Download-Ordner von electron-updater aufräumen, sobald dieser Installer beendet ist
    if let Some(local) = known_folder(&FOLDERID_LocalAppData) {
        let pending = local.join("claude-buddy-updater");
        if pending.is_dir() {
            delete_later(&pending);
        }
    }
    Ok(exe)
}

/// `--uninstall`: Figur beenden, Verknüpfungen, Autostart und „Apps“-Eintrag entfernen, Ordner gleich danach löschen.
/// Einstellungen in `%APPDATA%\claude-buddy` bleiben (wie bei der Electron-Fassung).
pub fn uninstall(silent: bool) {
    if !silent && !message("Claude Desktop Buddy entfernen? Deine Einstellungen bleiben erhalten.", MB_YESNO | MB_ICONQUESTION) {
        return;
    }
    close_rust();
    for folder in [known_folder(&FOLDERID_Programs), known_folder(&FOLDERID_Desktop)].into_iter().flatten() {
        let _ = std::fs::remove_file(folder.join(SHORTCUT));
    }
    let folder = read_string(UNINSTALL, w!("InstallLocation"));
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, RUN_NAME);
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, OLD_RUN_NAME);
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, UNINSTALL);
    }
    if let Some(folder) = folder.filter(|f| f.ends_with(FOLDER)) {
        delete_later(Path::new(&folder));
    }
}

// ---------- Übernehmen ----------

/// Einstellungen und Update-Schlüssel der Electron-Fassung nach `%APPDATA%\claude-buddy\einstellungen.json`
fn migrate() -> Result<(), String> {
    let roaming = known_folder(&FOLDERID_RoamingAppData).ok_or("AppData fehlt")?;
    let target_dir = roaming.join("claude-buddy");
    let target = target_dir.join("einstellungen.json");
    // der Ordner, den Electron benutzt hat: der älteste vorhandene mit Einstellungen
    let Some(source_dir) = ELECTRON_DIRS.iter().map(|d| roaming.join(d)).find(|d| d.join("einstellungen.json").is_file()) else {
        return Ok(());
    };
    let read = |p: &Path| std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
    let source = read(&source_dir.join("einstellungen.json")).ok_or("Electron-Einstellungen unlesbar")?;
    let current = read(&target);
    if current.as_ref().and_then(|c| c.get("umgestiegen")).and_then(|v| v.as_bool()) == Some(true) {
        return Ok(());
    }
    std::fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
    // was es schon gibt, sichern (Electron-Datei, wenn es derselbe Ordner ist; sonst die der Vorschau)
    if target.is_file() {
        let _ = std::fs::copy(&target, target_dir.join("einstellungen.vor-umstieg.json"));
    }
    let mut merged = source.clone();
    let obj = merged.as_object_mut().ok_or("Electron-Einstellungen kein Objekt")?;
    // Schlüssel aus Electron übernehmen (der war zuletzt in Gebrauch), sonst den der Vorschau behalten
    let rust_token = current.as_ref().and_then(|c| c.get(RUST_TOKEN)).and_then(|v| v.as_str()).filter(|t| !t.is_empty()).map(str::to_string);
    match electron_token(&source_dir, &source).and_then(|t| crate::system::protect(t.as_bytes())) {
        Some(blob) => {
            obj.insert(RUST_TOKEN.into(), base64_encode(&blob).into());
            log!("installer: update-schlüssel übernommen");
        }
        None => {
            if let Some(t) = rust_token {
                obj.insert(RUST_TOKEN.into(), t.into());
            }
        }
    }
    obj.insert("umgestiegen".into(), true.into());
    let text = serde_json::to_string_pretty(&merged).map_err(|e| e.to_string())?;
    let staged = target_dir.join("einstellungen.json.neu");
    std::fs::write(&staged, text).map_err(|e| e.to_string())?;
    std::fs::rename(&staged, &target).map_err(|e| e.to_string())?;
    log!("installer: einstellungen übernommen");
    Ok(())
}

/// Update-Schlüssel der Electron-Fassung aus ihrem Datenordner, falls noch da
pub fn electron_token_now() -> Option<String> {
    let roaming = known_folder(&FOLDERID_RoamingAppData)?;
    ELECTRON_DIRS.iter().map(|d| roaming.join(d)).find_map(|dir| {
        let text = std::fs::read_to_string(dir.join("einstellungen.json")).ok()?;
        electron_token(&dir, &serde_json::from_str(&text).ok()?)
    })
}

/// Update-Schlüssel der Electron-Fassung entschlüsseln (nur im Speicher; geht sofort wieder in DPAPI)
fn electron_token(dir: &Path, settings: &serde_json::Value) -> Option<String> {
    let enc = base64_decode(settings.get(ELECTRON_TOKEN)?.as_str()?)?;
    let state = std::fs::read_to_string(dir.join("Local State")).ok()?;
    let key = crate::system::unprotect(&electron_key_blob(&state)?)?;
    let (nonce, cipher, tag) = split_v10(&enc)?;
    let plain = crate::system::aes_gcm_decrypt(&key, nonce, cipher, tag)?;
    String::from_utf8(plain).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

// ---------- Electron finden, beenden, entfernen ----------

fn find_electron() -> Electron {
    let mut found = Electron::default();
    for sub in subkeys(UNINSTALL_ROOT) {
        let key = HSTRING::from(format!("{UNINSTALL_ROOT}\\{sub}"));
        let key = PCWSTR(key.as_ptr());
        let Some(name) = read_string(key, w!("DisplayName")) else { continue };
        if sub == FOLDER || !ELECTRON_NAMES.iter().any(|n| name.starts_with(n)) {
            continue;
        }
        let cmd = read_string(key, w!("QuietUninstallString"))
            .or_else(|| read_string(key, w!("UninstallString")).map(|c| format!("{c} /S")))
            .filter(|c| c.to_lowercase().contains("uninstall"));
        if let Some(cmd) = cmd {
            log!("installer: electron-fassung gefunden");
            found.uninstall.push(cmd);
        }
    }
    found.autostart = run_values().iter().any(|(n, c)| is_electron_autostart(n, c));
    found.desktop_shortcut = known_folder(&FOLDERID_Desktop).is_some_and(|d| ELECTRON_NAMES.iter().any(|n| d.join(format!("{n}.lnk")).is_file()));
    found
}

/// Electron-Prozesse (alle Namen) beenden: erst warten (electron-updater beendet sie selbst), dann hart
fn stop_electron() {
    let names: Vec<String> = ELECTRON_NAMES.iter().map(|n| format!("{n}.exe").to_lowercase()).collect();
    let started = Instant::now();
    loop {
        let running = processes().into_iter().filter(|(_, exe)| names.contains(&exe.to_lowercase())).collect::<Vec<_>>();
        if running.is_empty() {
            return;
        }
        if started.elapsed() > Duration::from_secs(8) {
            for (pid, _) in running {
                unsafe {
                    if let Ok(h) = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, pid) {
                        let _ = TerminateProcess(h, 0);
                        let _ = WaitForSingleObject(h, 3000);
                        let _ = CloseHandle(h);
                    }
                }
            }
            log!("installer: electron beendet");
            return;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

/// den NSIS-Deinstaller der Electron-Fassung still laufen lassen und warten, bis ihr Eintrag weg ist
fn run_uninstaller(cmd: &str) {
    let Some((program, args)) = split_command(cmd) else { return };
    if !Path::new(program).is_file() {
        return;
    }
    let started = Instant::now();
    match std::process::Command::new(program).raw_arg(args).creation_flags(CREATE_NO_WINDOW).spawn() {
        Ok(mut child) => {
            let _ = child.wait();
            // NSIS kopiert sich in den Temp-Ordner und läuft dort weiter: warten, bis die Datei weg ist
            while Path::new(program).exists() && started.elapsed() < Duration::from_secs(60) {
                std::thread::sleep(Duration::from_millis(500));
            }
            log!("installer: electron-fassung entfernt ({} s)", started.elapsed().as_secs());
        }
        Err(e) => log!("installer: deinstaller: {e}"),
    }
}

fn remove_electron_autostart() {
    for (name, command) in run_values() {
        if is_electron_autostart(&name, &command) {
            let n = HSTRING::from(name);
            unsafe {
                let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, &n);
            }
        }
    }
}

/// laufende Rust-Figuren (installiert oder Vorschau) beenden: alle ihre Fenster schließen
fn close_rust() {
    unsafe extern "system" fn each(window: HWND, list: LPARAM) -> BOOL {
        let mut class = [0u16; 64];
        let n = unsafe { GetClassNameW(window, &mut class) } as usize;
        if String::from_utf16_lossy(&class[..n]) == CLASS {
            let list = unsafe { &mut *(list.0 as *mut Vec<HWND>) };
            list.push(window);
        }
        true.into()
    }
    let mut windows: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&raw mut windows as isize));
    }
    if windows.is_empty() {
        return;
    }
    let mut handles = Vec::new();
    for w in &windows {
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(*w, Some(&mut pid));
            if pid != std::process::id() {
                if let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, false, pid) {
                    handles.push(h);
                }
                let _ = PostMessageW(Some(*w), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
    }
    for h in handles {
        unsafe {
            if WaitForSingleObject(h, 5000) == WAIT_TIMEOUT {
                let _ = TerminateProcess(h, 0);
                let _ = WaitForSingleObject(h, 2000);
            }
            let _ = CloseHandle(h);
        }
    }
    log!("installer: laufende figur beendet");
}

// ---------- Helfer ----------

/// (Prozess-ID, Dateiname) aller laufenden Prozesse
fn processes() -> Vec<(u32, String)> {
    let mut out = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = Process32FirstW(snap, &mut entry).is_ok();
        while ok {
            let n = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
            out.push((entry.th32ProcessID, String::from_utf16_lossy(&entry.szExeFile[..n])));
            ok = Process32NextW(snap, &mut entry).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    out
}

#[allow(dead_code)]
fn process_path(pid: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buffer = [0u16; 1024];
        let mut length = buffer.len() as u32;
        let found = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut length).is_ok();
        let _ = CloseHandle(handle);
        found.then(|| String::from_utf16_lossy(&buffer[..length as usize]))
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Ordner kurz nach dem Ende dieses Prozesses löschen (eine laufende .exe lässt sich nicht löschen)
fn delete_later(folder: &Path) {
    let _ = std::process::Command::new("cmd.exe")
        .raw_arg(format!("/c ping 127.0.0.1 -n 4 >nul & rmdir /s /q \"{}\"", folder.display()))
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

fn message(text: &str, style: windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE) -> bool {
    unsafe { MessageBoxW(None, &HSTRING::from(text), w!("Claude Desktop Buddy"), style) == IDYES }
}

fn shortcut(target: &Path, at: &Path) -> windows::core::Result<()> {
    let target_path = HSTRING::from(target.as_os_str());
    let folder = HSTRING::from(target.parent().unwrap_or(target).as_os_str());
    let at = HSTRING::from(at.as_os_str());
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(&target_path)?;
        link.SetWorkingDirectory(&folder)?;
        link.SetDescription(w!("Kleiner Pixel-Begleiter an der Taskleiste"))?;
        link.cast::<IPersistFile>()?.Save(&at, true)
    }
}

fn known_folder(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let path = SHGetKnownFolderPath(id, KF_FLAG_CREATE, None).ok()?;
        let text = path.to_string().ok();
        CoTaskMemFree(Some(path.0 as *const c_void));
        text.map(PathBuf::from)
    }
}

fn read_string(key: PCWSTR, name: PCWSTR) -> Option<String> {
    let mut buffer = [0u16; 2048];
    let mut size = (buffer.len() * 2) as u32;
    let status = unsafe { RegGetValueW(HKEY_CURRENT_USER, key, name, RRF_RT_REG_SZ, None, Some(buffer.as_mut_ptr().cast()), Some(&mut size)) };
    if status != ERROR_SUCCESS {
        return None;
    }
    let length = buffer.iter().position(|&c| c == 0).unwrap_or(0);
    Some(String::from_utf16_lossy(&buffer[..length]))
}

fn write_string(key: PCWSTR, name: PCWSTR, value: &str) {
    let value: Vec<u16> = value.encode_utf16().chain([0]).collect();
    unsafe {
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, key, name, REG_SZ.0, Some(value.as_ptr().cast()), (value.len() * 2) as u32);
    }
}

fn write_number(key: PCWSTR, name: PCWSTR, value: u32) {
    unsafe {
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, key, name, REG_DWORD.0, Some((&raw const value).cast()), 4);
    }
}

fn open(path: &str) -> Option<HKEY> {
    let mut key = HKEY::default();
    let p = HSTRING::from(path);
    (unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, &p, None, KEY_READ, &mut key) } == ERROR_SUCCESS).then_some(key)
}

fn subkeys(path: &str) -> Vec<String> {
    let mut out = Vec::new();
    let Some(key) = open(path) else { return out };
    for i in 0.. {
        let mut name = [0u16; 256];
        let mut len = name.len() as u32;
        if unsafe { RegEnumKeyExW(key, i, Some(PWSTR(name.as_mut_ptr())), &mut len, None, None, None, None) } != ERROR_SUCCESS {
            break;
        }
        out.push(String::from_utf16_lossy(&name[..len as usize]));
    }
    unsafe {
        let _ = RegCloseKey(key);
    }
    out
}

/// (Name, Befehl) aller Autostart-Einträge
fn run_values() -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Some(key) = open("Software\\Microsoft\\Windows\\CurrentVersion\\Run") else { return out };
    for i in 0.. {
        let mut name = [0u16; 512];
        let mut len = name.len() as u32;
        let mut data = [0u16; 2048];
        let mut bytes = (data.len() * 2) as u32;
        let mut kind = 0u32;
        let status = unsafe {
            RegEnumValueW(key, i, Some(PWSTR(name.as_mut_ptr())), &mut len, None, Some(&mut kind), Some(data.as_mut_ptr().cast()), Some(&mut bytes))
        };
        if status == windows::Win32::Foundation::ERROR_MORE_DATA {
            continue;
        }
        if status != ERROR_SUCCESS {
            break;
        }
        let end = data[..(bytes as usize / 2).min(data.len())].iter().position(|&c| c == 0).unwrap_or(bytes as usize / 2);
        out.push((String::from_utf16_lossy(&name[..len as usize]), String::from_utf16_lossy(&data[..end.min(data.len())])));
    }
    unsafe {
        let _ = RegCloseKey(key);
    }
    out
}
