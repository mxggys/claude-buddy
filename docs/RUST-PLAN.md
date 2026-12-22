# Claude Desktop Buddy in Rust

Ziel: dieselbe App, die genau gleich aussieht und sich genau gleich verhält, aber mit **15–40 MB Arbeitsspeicher**
(Task-Manager, Spalte „Arbeitsspeicher“) statt 150–400 MB wie mit Electron. Nur Windows 10/11, x64.

## Warum Electron nicht reicht

Electron bringt einen ganzen Chromium mit: Hauptprozess, GPU-Prozess und einen Prozess pro Fenster, zusammen schon
leer etwa 120–150 MB, mit zwei Figuren und offenem Einstellungsfenster 300–400 MB. Tauri spart nur einen Teil, weil
WebView2 auch ein Chromium ist. 50 MB geht nur nativ.

## Grundidee

- **Ein Prozess, keine Webseite.** Die Figur ist kleine Pixel-Art (Fenster etwa 300 × 200). Sie wird in Rust Pixel für
  Pixel in einen Speicherpuffer (BGRA, vormultipliertes Alpha) gemalt und mit `UpdateLayeredWindow` gezeigt. Kein
  Direct3D-Gerät, kein Browser. Ein Bild kostet 240 KB.
- **Text und Emoji** (Sprechblasen, Symbole, Namensschild, Temperatur) mit DirectWrite über ein
  `ID2D1DCRenderTarget` in denselben Puffer, nur solange etwas zu schreiben ist.
- **Klicks:** Das Fenster ist durchklickbar (`WS_EX_TRANSPARENT`), außer der Zeiger liegt auf einem sichtbaren Pixel
  der Figur. Das ersetzt `setIgnoreMouseEvents(…, { forward: true })`.
- **Einstellungen** als natives Direct2D-Fenster im Stil von Windows 11, wie bei DesktopFlora (`settings.rs`). Es wird
  erst beim Öffnen angelegt und beim Schließen ganz freigegeben (Direct2D, DirectWrite, Bitmaps), damit der
  Speicher wieder sinkt.
- **Zwei Figuren** sind zwei Fenster im selben Prozess (bisher zwei Chromium-Renderer).
- **Hintergrundarbeit** in wenigen Threads: Tastatur-Hook (nur zählen), Dateibeobachtung (Claude Code, Desktop,
  Downloads, DesktopFlora), Netzwerk (Wetter, Updates). Alles schläft, solange nichts passiert.

## Was von DesktopFlora übernommen wird

DesktopFlora (`mxggys/DesktopFlora`, Rust, `windows`-Crate 0.62) hat vieles schon gelöst:

| Baustein | DesktopFlora | Für den Buddy |
|---|---|---|
| Fenster über dem Desktop, DPI, mehrere Bildschirme | `screen.rs`, `desktop.rs` | übernehmen |
| Fenster erkennen, Vollbild, Spiele, Präsentation | `tracker.rs` | übernehmen (Parkour, Vollbild, App-Erkennung) |
| Einstellungsfenster (Direct2D, Mica, Karten) | `settings.rs` | Bausteine übernehmen, Seiten neu |
| Eigenes Menü (Direct2D) | `menu.rs` | Tray-Menü und Rechtsklick |
| Updater über WinHttp, eigener Installer | `update.rs`, `install.rs`, `bin/setup.rs` | übernehmen, an die Buddy-Releases anpassen |
| Einstellungen speichern, Log | `prefs.rs`, `log.rs` | Muster übernehmen |

Code wird kopiert, nicht verlinkt: die beiden Apps bleiben unabhängig.

## Aufbau im Repository

Im Repo `claude-buddy` entsteht der Ordner `rust/`. Die Electron-Version bleibt im Hauptordner und wird weiter
ausgeliefert, bis die Rust-Version alles kann.

```
rust/
  core/       ohne Windows: Figuren, Verhalten, Zeichnen in einen Puffer, Partikel, Saison, Persönlichkeit …
              läuft und testet auch unter Linux
  windows/    Fenster, Eingabe, Hooks, Tray, Einstellungsfenster, Updater, Dateibeobachtung, WinHttp
  sprites/    aus sprites.js erzeugte Daten (nicht von Hand bearbeiten)
archiv/electron/tools/export-sprites.js   schreibt rust/sprites/*.bin aus archiv/electron/src/sprites.js
```

Die Teile in `core` folgen den heutigen Dateien unter `src/figur/` (grund, zeichnen, feiertage, wetter-licht,
verhalten, bewegung, freunde, zubehoer, anzeige, fenster, start). So lässt sich jede Funktion Stück für Stück
übertragen und vergleichen.

## Figuren-Daten: nichts neu zeichnen

`sprites.js` baut Figuren, Posen, Farben, Sorten, Gold-Varianten, Zubehör (auch die fein gezeichneten HIRES-Teile) und
Ankerpunkte per Code. `tools/export-sprites.js` lädt die Datei in Node und schreibt alles als kompakte Binärdaten
heraus. Rust bettet sie mit `include_bytes!` ein. Ändert sich eine Figur, wird neu exportiert. Die Figuren sehen
dadurch garantiert gleich aus.

## Gleichheit beweisen: Bildvergleich

`test/bilder.js` erzeugt heute 92 Bilder aus festen Szenen. Dieselben Szenen werden in `rust/core` als Test
nachgestellt und Pixel für Pixel mit den Electron-Bildern verglichen:

- Figuren, Posen, Zubehör, Farben, Licht: müssen **exakt** gleich sein.
- Partikel und Text: mit kleiner Toleranz (Zufall und Schriftglättung).

Dazu kommen die Prüfungen aus `test/check.js` (Daten, Claude-Code-Erkennung, Programm-Erkennung) als Rust-Tests.
Auf Linux laufen alle `core`-Tests; `windows` wird mit `cargo check --target x86_64-pc-windows-msvc` geprüft.

## Speicher-Budget

| Teil | geschätzt |
|---|---|
| Programm, Rust-Laufzeit, Figuren-Daten | 4–8 MB |
| Zwei Figurenfenster mit Puffern | 1–2 MB |
| DirectWrite/Direct2D für Blasen (bei Bedarf) | 5–10 MB |
| Hooks, Dateibeobachtung, Einstellungen | 1–3 MB |
| **Leerlauf gesamt** | **etwa 15–25 MB** |
| mit offenem Einstellungsfenster | etwa +10–15 MB, danach wieder frei |

Gemessen wird in jeder Etappe auf deinem PC im Task-Manager. Eine Grenze von 40 MB im Leerlauf wird als Test im
Selbsttest geprüft (`GetProcessMemoryInfo`, Private Working Set).

## Etappen

Jede Etappe endet mit einer Version, die du installieren und testen kannst (eigener Name „Claude Desktop Buddy (Rust)“,
eigener Einstellungsordner mit Kopie der alten Einstellungen). Die Electron-Version läuft so lange als die Haupt-App weiter.

## Stand

- **Etappe 0 fertig:** Cargo-Workspace (`rust/core`, `rust/windows`), Figuren-Export (`node tools/export-sprites.js`
  → `rust/sprites/figures.bin`, 78 Figuren/Farben/Sorten), alle 7.332 Posen pixelgleich, Build in GitHub Actions
  (Vorab-Release „rust-vorschau“).
- **Etappe 1 (Figur lebt) als Vorschau:** `core/scene.rs` malt Pose, Augen und das Zubehör der Leerlauf-Aktionen
  (980 Szenen pixelgleich zu Electron), `core/pet.rs` (Aktionen, Blinzeln, Atmen, Müdigkeit, Schlaf, Schwerkraft,
  Ziehen, Werfen, Hüpfen, Laufen, Streicheln, Erschrecken, Schwindel, Drehen am Mausrad, Strg + Mausrad = Größe),
  `core/screen.rs` (Fenster folgt der Figur, Schatten, Drehen/Stauchen, z, Sterne, Herzen, Staub, Wolken),
  `core/settings.rs` (gleiche `einstellungen.json`, fremde Schlüssel bleiben), `windows/` (Tray-Symbol aus der Figur,
  Menü: Figur, Farbe/Sorte, Größe, wie lebhaft, Energiesparen, Schwerkraft, Laufen, Maus, Nicht stören, Autostart,
  zurück an den Platz, Beenden; Bildrate wie in Electron, Akku-Erkennung, Bildschirm- und Skalierungswechsel).
  Offen bis „fertig“: auf echtem Windows anfühlen und messen (Ziel unter 25 MB).
- **Etappe 2 (Alltag) als Vorschau:** Mittippen, Programme, Laune, Füttern, Geschenk, Zubehör, Gold, Rauchen,
  Begleiter, Fokus-Timer, Trinken, Pausen, Wecker, Einstellungsfenster (Direct2D), Updater (DPAPI), Fehlerbericht.
- **Etappe 3 begonnen:** Feiertage, Saison-Teile, Uhrzeit-Outfits, Laterne, Wetter (Open-Meteo, WinHttp),
  Wetter-Schild, Schnee und Schneemann, Feierabend (`core/kalender.rs`, `core/wetter.rs`, `core/pet/saison.rs`).
  Ball, Korbwerfen, Anschleichen, Fangen (`core/pet/spiel.rs`). Auf Fenster setzen, aufs aktive Fenster springen,
  Fenster-Parkour, Klettern, Ausflug auf den Nachbar-Bildschirm (`core/pet/fenster.rs`, `windows/fenster.rs`).
  Zweite Figur mit eigenem Fenster, Zurückwinken, Grüßen und Duo-Spielen (`core/pet/freunde.rs`).
  Claude-Code-Begleiter, Wiedersehensfreude, Morgengruß, Feierabend, Persönlichkeit, Desktop aufräumen,
  neue Datei, Downloads, DesktopFlora (`core/pet/umwelt.rs`, `core/claude.rs`, `windows/umwelt.rs`),
  Mund zum Mikrofon (WASAPI, nur Lautstärke, `windows/mikrofon.rs`), Schere-Stein-Papier, „Neu in Version“,
  Schirm bei DesktopFlora-Regen. Changelog abgeglichen: Etappe 3 vollständig, fehlt nur der Test auf echtem Windows.
- Figuren-Daten stehen seit 2.0.1 als JSON in `rust/sprites/quelle/` (vorher aus `src/sprites.js` exportiert); `build.rs` packt sie, `NEUE_REFS=1` schreibt die Prüfbilder nach gewollten Änderungen neu.

**Etappe 0 – Grundgerüst**
- Cargo-Workspace, Sprite-Export, Bildvergleich gegen die Electron-Bilder, Windows-Build in GitHub Actions.
- Fertig, wenn: alle Figuren in allen Posen und Farben pixelgleich gerendert werden.

**Etappe 1 – Figur lebt**
- Fenster, Zeichnen, Animationen (Atmen, Blinzeln, Augen folgen), Leerlauf-Aktionen, Ziehen, Werfen, Schwerkraft,
  Größe, Rechtsklick und Tray-Menü, Einstellungen lesen und schreiben (gleiches Format wie heute), Autostart,
  Energiesparstufen, Bildrate wie heute (nur zeichnen, wenn nötig).
- Fertig, wenn: sie auf deinem PC gleich aussieht und sich gleich anfühlt und unter 25 MB bleibt.

**Etappe 2 – Alltag**
- Mittippen (Tastatur-Hook), Programme erkennen, Zeit am PC, Tagesbilanz, Laune, Füttern, Streicheln, Kitzeln,
  Geschenk, Zubehör, Gold, Dosen-Sorten, Rauchen, Begleiter, Fokus-Timer, Trinken, Pausen, Statistik, Abzeichen,
  Einstellungsfenster mit allen Seiten, Updater mit DPAPI-Schlüssel, Fehlerbericht.

**Etappe 3 – Alles Übrige**
- Wetter (Open-Meteo), Feiertage, Saison-Teile, Laterne, Uhrzeit-Outfits, Schnee und Schneemann, Ball und Korb,
  Fangen, Anschleichen, auf Fenster setzen, Fenster-Parkour und Klettern, Ausflug auf den Nachbar-Bildschirm,
  zwei Figuren und Zusammenspiel, Claude-Code-Begleiter (mit Hooks), DesktopFlora (Umriss im Fenstertitel,
  `figures.json`), Wiedersehensfreude, Persönlichkeit, Desktop aufräumen, Downloads, Mikrofon (WASAPI).
- Fertig, wenn: jede Funktion aus dem Changelog da ist und die Bildvergleiche grün sind.

**Umstieg** (v2.0.0 am 22.12.2026 veröffentlicht; Electron-Code archiviert in `archiv/electron/`, letzte Fassung: Release-Tag `v1.71.0`; Figuren-Daten seit 2.0.1 in `rust/sprites/quelle/`)
- Eine .exe ist App und Installer (`windows/install.rs`). Als `Claude-Desktop-Buddy-Setup-….exe` gestartet oder von
  electron-updater mit `--updated`: beendet laufende Figuren, übernimmt Einstellungen und Update-Schlüssel
  (Electron `safeStorage` → AES-GCM mit DPAPI-Schlüssel aus „Local State“ → DPAPI), entfernt die Electron-Fassung mit
  ihrem eigenen Deinstaller, installiert nach `%LOCALAPPDATA%\Programs\ClaudeDesktopBuddy`, Startmenü, Autostart,
  „Apps“-Eintrag (`--uninstall`), startet.
- Electron 1.71 braucht kein letztes Update: das Release v2.0.0 enthält `latest.yml`, electron-updater lädt den
  Installer wie ein normales Update.
- GitHub Actions baut nur noch Rust. Release v<Version> nur von Hand (Actions → Rust → Run workflow →
  „veroeffentlichen“); bis dahin liegt der Installer zum Testen als `Claude-Desktop-Buddy-Setup-Vorschau.exe` in
  „rust-vorschau“.

## Ersatz für Electron- und Node-Bausteine

| heute | in Rust |
|---|---|
| Canvas 2D | eigener Pixelpuffer + `UpdateLayeredWindow`, Text mit DirectWrite |
| koffi (user32, dwmapi, shell32) | `windows`-Crate direkt |
| uiohook-napi (Tastatur, rechte Maustaste) | `SetWindowsHookExW` mit `WH_KEYBOARD_LL` / `WH_MOUSE_LL` (nur zählen, keine Tasten) |
| `fs.watch` | `ReadDirectoryChangesW` |
| `fetch` / `net` | WinHttp |
| Tray, Sprechblasen-Meldungen | `Shell_NotifyIcon` |
| `safeStorage` / DPAPI | `CryptProtectData` |
| Web Audio (Mikrofon) | WASAPI-Aufnahme, nur Pegel |
| electron-builder (NSIS) | eigener Installer wie DesktopFlora |
| JSON | `serde_json` (einzige größere Abhängigkeit) |

## Regeln

- Aussehen und Verhalten wie heute. Was sich doch ändert, steht im Changelog.
- Abgelehnte Teile und Funktionen kommen nicht zurück; der Update-Schlüssel steht nie im Code; kein Eingriff in den Explorer.
- Jede Etappe: Tests grün, Speicher gemessen, dann erst hochladen.

## Grob geschätzter Aufwand

Etwa 9.000 Zeilen JavaScript werden zu Rust. Etappe 0: 1–2 Sitzungen, Etappe 1: 3–4, Etappe 2: 3–4, Etappe 3: 4–5,
Umstieg: 1. Dazu Nachbessern nach deinen Tests.
