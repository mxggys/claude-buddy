const {
  app, BrowserWindow, Tray, Menu, ipcMain, screen, shell, nativeImage, session, safeStorage, powerMonitor, nativeTheme, clipboard,
} = require('electron');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { startWatching, loadWin32 } = require('./watcher');
const { CHARACTERS, ORDER } = require('./sprites');
const { setupUpdater } = require('./update');
const weatherApi = require('./weather');
const apps = require('./apps');
const { watchClaudeCode, hooksInstalled, setHooks } = require('./claudecode');

// Durchsichtige Fenster werden mit manchen Grafiktreibern unsichtbar oder schwarz.
// Ohne Grafikbeschleunigung belastet die App außerdem die GPU gar nicht.
app.disableHardwareAcceleration();
// Weniger Arbeitsspeicher: Chromium-Dienste abschalten, die eine Taskleisten-Figur nie braucht,
// und den JavaScript-Speicher klein halten.
app.commandLine.appendSwitch('disable-features', [
  'SpareRendererForSitePerProcess', 'CalculateNativeWinOcclusion', 'MediaRouter', 'HardwareMediaKeyHandling',
  'Translate', 'AutofillServerCommunication', 'OptimizationHints', 'InterestFeedContentSuggestions',
].join(','));
app.commandLine.appendSwitch('js-flags', '--optimize-for-size --max-old-space-size=96');
app.commandLine.appendSwitch('disable-background-networking');
// Grafik- und Netzwerkdienst im Hauptprozess statt als eigene Prozesse (zwei Prozesse weniger)
app.commandLine.appendSwitch('in-process-gpu');
app.commandLine.appendSwitch('enable-features', 'NetworkServiceInProcess2');

// Früher hieß die App „Desktop Ente“. Deren Datenordner weiter nutzen, damit Einstellungen,
// Tippzähler und Update-Schlüssel (der Schlüssel dazu liegt in „Local State“) erhalten bleiben.
// Danach hieß sie „Claude Buddy“, jetzt „Claude Desktop Buddy“: den ältesten vorhandenen Ordner weiter nutzen.
const OLD_DATA = ['Desktop Ente', 'Claude Buddy'].map((n) => path.join(app.getPath('appData'), n)).find((d) => fs.existsSync(d));
if (OLD_DATA) app.setPath('userData', OLD_DATA);

// Autostart-Eintrag der alten „Desktop Ente.exe“ auf die neue Datei umstellen
function moveOldAutostart() {
  if (process.platform !== 'win32' || !app.isPackaged) return;
  // „Desktop Ente.exe“ und „Claude Buddy.exe“ (alte Namen) auf die neue Datei umstellen
  for (const oldName of ['Desktop Ente', 'Claude Buddy']) {
    const old = { name: `electron.app.${oldName}`, path: path.join(path.dirname(process.execPath), `${oldName}.exe`) };
    if (!app.getLoginItemSettings(old).openAtLogin) continue;
    app.setLoginItemSettings({ ...old, openAtLogin: false });
    app.setLoginItemSettings({ openAtLogin: true });
  }
}

// Grundgröße des Figuren-Fensters: Figur unten mittig, darüber Platz für Effekte
const BASE_W = 300; // breit genug für Figur + Becher links + Begleiter rechts
const BASE_H = 200;
const MIN_SIZE = 0.1;
const MAX_SIZE = 3;
const SIZE_PRESETS = [0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 1, 1.2, 1.5, 2];
const WEATHER_EVERY = 15 * 60 * 1000; // alle 15 Minuten (Regen ist oft kurz)

const DEFAULT_SETTINGS = {
  figur: 'claude',
  groesse: 1, // 0.1 … 3
  homeX: null, // Stammplatz an der Taskleiste (null = unten rechts)
  homeBottom: null, // ohne Schwerkraft: Fußhöhe, an der die Figur stehen bleibt
  schwerkraft: true, // an: fällt immer nach unten; aus: bleibt, wo man sie hinzieht
  imVollbild: false, // auch über Spielen / Videos im Vollbild anzeigen
  aufFenstern: false, // Figur kann auf die Oberkante von Fenstern gesetzt werden
  laufen: false, // läuft ab und zu ein Stück an der Taskleiste entlang
  fangen: false, // rennt dem Mauszeiger hinterher (Fangen spielen)
  schnick: { du: 0, buddy: 0, gleich: 0 }, // Schere, Stein, Papier: Spielstand
  fensterSpringen: false, // springt ab und zu auf das Fenster, in dem du gerade arbeitest
  parkour: true, // Fenster-Parkour: klettert ab und zu auf Fenster, läuft auf den Kanten, springt von Fenster zu Fenster
  pausen: true, // nach 60 Minuten Tippen am Stück an eine Pause erinnern
  lebhaft: 'ruhig', // wie aufgedreht: ruhig (Standard, wenig Aktionen), normal, lebhaft
  appReaktionen: true, // reagiert auf das Programm im Vordergrund (Code, Videos, Musik, Spiele, Chat, Office, Claude)
  pcZeit: true, // reagiert auf die Zeit am PC (strecken, gähnen, „Pause?“, nachts Schlafmütze, Tagesbilanz)
  mausReaktionen: true, // erschrickt bei schnell vorbeifliegender Maus, freut sich, wenn sie auf ihr ruht
  bilanzMeldung: false, // Tagesbilanz zusätzlich als Windows-Meldung
  symbole: true, // Symbole (☕, 🌙 …) statt Sprechblasen mit Text
  autoRuhe: true, // in Meetings und im Vollbild von selbst ganz still
  trinken: true, // alle 1–2 Stunden hebt sie still ein Glas Wasser
  aufraeumen: true, // Desktop voll: fegt ab und zu und guckt vorwurfsvoll
  zusammenSpielen: true, // zwei Figuren: High-Five, Fangen, Snack teilen, Streit um einen Keks
  claudeCode: true, // Claude-Code-Begleiter: tippt mit, jubelt, wenn Claude fertig ist, meldet sich bei Fragen
  goldTeile: [], // seltene Gold-Varianten schon gesammelter Teile
  goldAus: [], // Gold-Teile, die wieder normal aussehen sollen
  fokus: null, // laufender Fokus-Timer { phase, until, runde } (übersteht einen Neustart)
  letzteVersion: '', // zuletzt gestartete Version (zeigt „Update hat geklappt“)
  appZeit: { tag: '', pc: 0, cats: {} }, // Sekunden am PC und je Art (für die Tagesbilanz), nur heute
  bilanzTag: '', // an welchem Tag die Tagesbilanz schon gezeigt wurde
  zweiteFigur: null, // zweite Figur daneben (Name der Figur) oder aus
  home2X: null, // Stammplatz der zweiten Figur
  launeAn: true, // Laune: Füttern, Streicheln, Spielen machen fröhlich, Ignorieren traurig
  laune: 70, // 0 … 100
  launeZeit: 0, // wann die Laune zuletzt gesunken ist bzw. gespeichert wurde
  abzeichen: {}, // erreichte Tasten-Meilensteine: { 10000: '2026-10-18' }
  spielzeit: { gefuettert: 0, gestreichelt: 0, ball: 0, abgeklatscht: 0, geworfen: 0 },
  spielAbzeichen: {}, // { 'ball:100': '2026-10-18' }
  laufzeitMin: 0, // wie lange Claude Desktop Buddy insgesamt lief (Minuten)
  laufzeitHeute: { tag: '', min: 0 },
  ersterStart: '', // Tag des ersten Starts
  tage: {}, // Tageswerte für den Wochenrückblick: { '2026-10-25': { min, gefuettert, gestreichelt, ball } }
  rueckblick: '', // Sonntag, für den der Wochenrückblick schon gezeigt wurde
  name: '', // eigener Name der Figur
  rauchen: { selbst: true, oft: 'normal', abbrennen: true, effekt: true }, // Einstellungen fürs Rauchen
  name2: '', // Name der zweiten Figur
  geschenkAnzahl: 0, // wie viele Geschenke schon geöffnet wurden
  farbe: 'original', // Farbvariante der Figur
  farbe2: 'original', // Farbvariante der zweiten Figur
  sammlung: [], // Zubehör aus den täglichen Geschenken
  zubehoer: null, // getragenes Zubehör: Kopf
  zubehoerBrille: null, // Brille
  zubehoerEffekt: null, // Effekt (Flügel, Umhang, Aura …)
  zubehoerMund: null, // Zigarette, Lolli, Kaugummi
  zubehoerKleidung: null, // Jacken und Pullis, passen sich der Figur an
  zubehoerBegleiter: null, // Kissen, Skateboard, Teddy
  zubehoerHand: null, // etwas in der linken Hand (Geldbeutel)
  zubehoerHals: null, // Schal, Fliege, Kette
  geschenkTag: '', // an welchem Tag das letzte Geschenk geöffnet wurde
  mikrofon: false,
  tastatur: true,
  energiesparen: 0, // 0 aus, 1 leicht, 2 mittel, 3 hart
  nichtStoerenBis: 0,
  extras: {
    weihnachten: true, // Mütze im Dezember
    ostern: true, // Hasenohren und Osterei von Karfreitag bis Ostermontag
    halloween: true, // Kürbis und Fledermäuse vom 24. bis 31. Oktober
    winterschnee: true, // Dezember bis Februar: an Schneetagen schneit es, Schneemann
    silvester: true, // Partyhut an Silvester und Neujahr
    saison: true, // Lichterkette, Wunderkerze, Blumenkranz, Sonnenblume, Martinslaterne
    laterne: true, // abends eine Laterne neben der Figur
    outfits: true, // morgens Kaffee, abends Schlafmütze
    geburtstag: true, // Partyhut und Konfetti am Geburtstag
    geburtstagDatum: '', // "TT.MM."
    wetter: false,
    ort: null, // { name, lat, lon }
    temperatur: true,
  },
  // Tippzähler: nur die Anzahl der Tastendrücke, nie welche Tasten
  zaehler: { tag: '', heute: 0, gesamt: 0, rekord: 0, rekordTag: '', tage: {} },
  // Persönlichkeit: Punkte je Art, wie du mit der Figur umgehst (verblassen langsam)
  charakter: { spiel: 0, kuschel: 0, fleiss: 0, tag: '' },
};
const SETTINGS_VERSION = 4;
// Einstellungen früherer Versionen, die es nicht mehr gibt
const REMOVED_KEYS = ['taskleisteDurchsichtig', 'lautstaerke', 'shoppingWaechter', 'shopSeiten', 'kaufWoerter', 'starkeKaufWoerter', 'stoebernWoerter', 'verweilSekunden'];

let win = null;  // Haupt-Figur
let win2 = null; // zweite Figur (optional)
const pets = () => [win, win2].filter((w) => w && !w.isDestroyed());
// an beide Figuren schicken
function sendAll(channel, ...args) { for (const w of pets()) w.webContents.send(channel, ...args); }
const isSecond = (wc) => Boolean(win2 && !win2.isDestroyed() && wc === win2.webContents);
const wideWindows = new Set(); // Fenster, die gerade breit sind (Ballspiel)
let ballOn = false;             // Ball liegt gerade draußen
let promptWin = null;
let tray = null;
let settings = null;
let stopWatcher = null;
let updater = null;
let weather = null; // { code, temp, isDay }
let weatherProblem = '';

// ---------- Einstellungen ----------
function settingsPath() {
  return path.join(app.getPath('userData'), 'einstellungen.json');
}

function loadSettings() {
  let saved = {};
  try {
    saved = JSON.parse(fs.readFileSync(settingsPath(), 'utf8'));
  } catch { /* erster Start */ }
  settings = {
    ...DEFAULT_SETTINGS,
    ...saved,
    extras: { ...DEFAULT_SETTINGS.extras, ...saved.extras },
    rauchen: { ...DEFAULT_SETTINGS.rauchen, ...saved.rauchen },
    schnick: { ...DEFAULT_SETTINGS.schnick, ...saved.schnick },
    zaehler: { ...DEFAULT_SETTINGS.zaehler, ...saved.zaehler },
    spielzeit: { ...DEFAULT_SETTINGS.spielzeit, ...saved.spielzeit },
    abzeichen: { ...saved.abzeichen },
    spielAbzeichen: { ...saved.spielAbzeichen },
    sammlung: Array.isArray(saved.sammlung) ? [...saved.sammlung] : [],
    goldTeile: Array.isArray(saved.goldTeile) ? saved.goldTeile.filter((k) => typeof k === 'string') : [],
    goldAus: Array.isArray(saved.goldAus) ? saved.goldAus.filter((k) => typeof k === 'string') : [],
    laufzeitHeute: { ...DEFAULT_SETTINGS.laufzeitHeute, ...saved.laufzeitHeute },
    tage: { ...saved.tage },
    appZeit: { ...DEFAULT_SETTINGS.appZeit, ...saved.appZeit, cats: { ...(saved.appZeit && saved.appZeit.cats) } },
  };
  if ((settings.version || 1) < 2) settings.mikrofon = false; // war früher standardmäßig an
  for (const key of REMOVED_KEYS) delete settings[key];
  delete settings.extras.musik; // Musik-Reaktion gibt es nicht mehr
  if (!CHARACTERS[settings.figur]) settings.figur = DEFAULT_SETTINGS.figur; // entfernte Figuren
  settings.zaehler.tage = settings.zaehler.tage || {};
  // früher ein Haken (an/aus), jetzt eine Stufe
  if (typeof settings.energiesparen === 'boolean') settings.energiesparen = settings.energiesparen ? 2 : 0;
  if (typeof settings.groesse === 'number') settings.groesse = snapSize(settings.groesse); // alte Zwischengrößen auf scharfe Stufen
  settings.version = SETTINGS_VERSION;
  saveSettings();
}

// erst in eine Hilfsdatei schreiben, dann umbenennen: ein Absturz mitten im Schreiben zerstört nichts
function saveSettings() {
  fs.mkdirSync(path.dirname(settingsPath()), { recursive: true });
  const tmp = `${settingsPath()}.tmp`;
  fs.writeFileSync(tmp, JSON.stringify(settings, null, 2));
  fs.renameSync(tmp, settingsPath());
}

// Der Update-Schlüssel wird mit Windows-Verschlüsselung (DPAPI) dauerhaft gespeichert.
// Er bleibt bei Updates erhalten, weil die Einstellungen außerhalb des Programmordners liegen.
function getToken() {
  if (!settings.updateTokenEnc) return '';
  try {
    return safeStorage.decryptString(Buffer.from(settings.updateTokenEnc, 'base64'));
  } catch {
    return '';
  }
}

function setToken(token) {
  if (!token) delete settings.updateTokenEnc;
  else if (safeStorage.isEncryptionAvailable()) settings.updateTokenEnc = safeStorage.encryptString(token).toString('base64');
  else log('schlüssel nicht gespeichert: keine Verschlüsselung verfügbar');
  saveSettings();
}

// ---------- Log ----------
function logPath() {
  return path.join(app.getPath('userData'), 'ente-log.txt');
}

// Fehler-Log klein halten: über 512 KB bleiben die letzten 256 KB
function trimLog() {
  try {
    const p = logPath();
    const size = fs.statSync(p).size;
    if (size < 512 * 1024) return;
    const fd = fs.openSync(p, 'r');
    const buf = Buffer.alloc(256 * 1024);
    fs.readSync(fd, buf, 0, buf.length, size - buf.length);
    fs.closeSync(fd);
    const text = buf.toString('utf8');
    fs.writeFileSync(p, text.slice(text.indexOf('\n') + 1));
  } catch { /* noch kein Log */ }
}

function log(...parts) {
  try {
    fs.appendFileSync(logPath(), `[${new Date().toISOString()}] ${parts.join(' ')}\n`);
  } catch { /* Log ist nur zur Fehlersuche */ }
}

// ---------- Figuren-Fenster ----------
function workArea() {
  return screen.getPrimaryDisplay().workArea;
}
// Ausflug auf einen Nachbar-Bildschirm (versteckt): die Haupt-Figur läuft ab und zu über den Rand hinüber und später zurück
let visit = null;      // { id } solange sie drüben ist
let enterSide = null;  // von welcher Seite sie nach dem Neuladen hereinläuft
function neighborDisplays() {
  const prim = screen.getPrimaryDisplay(), b = prim.bounds;
  const out = {};
  for (const d of screen.getAllDisplays()) {
    if (d.id === prim.id) continue;
    const overlap = Math.min(b.y + b.height, d.bounds.y + d.bounds.height) - Math.max(b.y, d.bounds.y);
    if (overlap < 200) continue;
    if (Math.abs(d.bounds.x - (b.x + b.width)) <= 2) out.right = d;
    if (Math.abs(d.bounds.x + d.bounds.width - b.x) <= 2) out.left = d;
  }
  return out;
}
// Arbeitsbereich, in dem eine Figur gerade lebt (die Haupt-Figur kann auf Ausflug sein)
function areaOf(w) {
  if (visit && w && w === win) {
    const d = screen.getAllDisplays().find((x) => x.id === visit.id);
    if (d) return d.workArea;
    visit = null;
  }
  return workArea();
}
const visiting = (wc) => Boolean(visit && win && !win.isDestroyed() && wc === win.webContents);

function petSize() {
  const k = Math.max(1, settings.groesse || 1);
  return { width: Math.round(BASE_W * k), height: Math.round(BASE_H * k) };
}

function createWindow(second = false) {
  const area = workArea();
  const size = petSize();
  const w = new BrowserWindow({
    x: area.x + area.width - size.width,
    y: area.y + area.height - size.height,
    ...size,
    transparent: true,
    frame: false,
    resizable: false,
    skipTaskbar: true,
    hasShadow: false,
    focusable: false,
    alwaysOnTop: true,
    backgroundColor: '#00000000',
    webPreferences: { preload: path.join(__dirname, 'preload.js'), spellcheck: false, enableWebSQL: false },
  });
  if (second) win2 = w; else win = w;
  w.setAlwaysOnTop(true, 'screen-saver');
  w.setVisibleOnAllWorkspaces(true, { visibleOnFullScreen: true });
  w.setIgnoreMouseEvents(true, { forward: true });
  w.setTitle('Claude Desktop Buddy [flora-surface none]'); // DesktopFlora liest daraus den Umriss der Figur
  w.on('page-title-updated', (e) => e.preventDefault());
  w.loadFile(path.join(__dirname, 'index.html'));
  w.webContents.on('console-message', (e) => {
    if (e.level === 'warning' || e.level === 'error') {
      log('renderer', e.message, `${path.basename(e.sourceId || '')}:${e.lineNumber}`);
    }
  });
  // Absturz-Schutz: stürzt die Figur ab oder hängt sie, wird sie neu geladen
  let crashes = 0;
  w.webContents.on('render-process-gone', (_e, details) => {
    log('renderer weg', details.reason);
    if (details.reason === 'clean-exit' || w.isDestroyed() || ++crashes > 5) return;
    setTimeout(() => { if (!w.isDestroyed()) w.webContents.reload(); }, 1500);
  });
  let hangTimer = null;
  w.webContents.on('unresponsive', () => {
    log('renderer hängt');
    clearTimeout(hangTimer);
    hangTimer = setTimeout(() => {
      if (w.isDestroyed()) return;
      log('renderer neu geladen');
      w.webContents.forcefullyCrashRenderer(); // „render-process-gone“ lädt dann neu
    }, 8000);
  });
  w.webContents.on('responsive', () => clearTimeout(hangTimer));
  // Neu laden (Farbe, Figur, Bildschirm, Absturz): alte Zustände im Hauptprogramm zurücksetzen
  w.webContents.on('did-start-loading', () => {
    wideWindows.delete(w);
    w.setIgnoreMouseEvents(true, { forward: true });
    if (w === win) { ballOn = false; perch = null; clearTimeout(perchTimer); }
    fitPetWindow();
  });
  w.webContents.on('did-finish-load', () => {
    setTimeout(() => { crashes = 0; }, 60000); // läuft wieder stabil
    log('geladen', second ? '(zweite Figur)' : '', JSON.stringify(workArea()));
    sendPower();
    if (weather) w.webContents.send('weather', weather);
    w.webContents.send('claude', claudeActive);
    if (claudeCodeState !== 'idle') w.webContents.send('command', { type: 'claudecode', state: claudeCodeState });
    if (fokus) w.webContents.send('command', { type: 'fokus', phase: fokus.phase, until: fokus.until, runde: fokus.runde });
  });
  w.on('closed', () => { wideWindows.delete(w); if (second) win2 = null; });
}

// Bildschirm geändert (Auflösung, Skalierung): Figuren neu starten lassen
function watchDisplays() {
  screen.on('display-metrics-changed', () => pets().forEach((w) => w.reload()));
  // Bildschirm abgesteckt, während die Figur drüben war: zurück nach Hause
  screen.on('display-removed', (_e, d) => { if (visit && visit.id === d.id) { visit = null; enterSide = null; if (win && !win.isDestroyed()) win.reload(); } });
}

// Zweite Figur an- oder ausschalten
function applySecondPet() {
  const want = settings.zweiteFigur && CHARACTERS[settings.zweiteFigur];
  if (want && !win2) createWindow(true);
  else if (!want && win2) { win2.destroy(); win2 = null; }
}

// Energiesparmodus in Stufen: wie oft abgefragt wird und mit welcher Priorität die App läuft
const ENERGY = [
  { name: 'Aus', info: 'volle Animation', cursorMs: 33, watchMs: 1000, prio: 'PRIORITY_NORMAL' },
  { name: 'Leicht', info: 'flüssig, etwas sparsamer', cursorMs: 60, watchMs: 1500, prio: 'PRIORITY_NORMAL' },
  { name: 'Mittel', info: 'spart deutlich, niedrige Priorität', cursorMs: 120, watchMs: 2500, prio: 'PRIORITY_BELOW_NORMAL' },
  { name: 'Hart', info: 'fast nichts: kaum Animation, Mikrofon aus', cursorMs: 300, watchMs: 4000, prio: 'PRIORITY_LOW' },
];
const energy = () => ENERGY[settings.energiesparen] || ENERGY[0];

function applyEnergyMode() {
  const prio = os.constants.priority[energy().prio];
  for (const m of app.getAppMetrics()) {
    try { os.setPriority(m.pid, prio); } catch { /* Prozess schon beendet */ }
  }
}
setInterval(() => {
  if (!settings || settings.energiesparen < 2 || !win) return;
  win.webContents.session.clearCache().catch(() => {});
  sendAll('command', 'trim');
  applyEnergyMode(); // neu gestartete Hilfsprozesse auch herunterstufen
}, 5 * 60 * 1000);

// Im Akkubetrieb zeichnet die Figur seltener
function sendPower() {
  sendAll('power', powerMonitor.isOnBatteryPower());
}

// Fenstergröße an die Figurengröße anpassen, unten bündig
function fitPetWindow() {
  for (const w of pets()) {
    const b = w.getBounds();
    const size = windowSize(w);
    if (b.width === size.width && b.height === size.height) continue;
    w.setBounds({ x: b.x, y: b.y + b.height - size.height, ...size });
  }
}
// normal so groß wie die Figur; beim Ballspiel ein breiter Streifen über die ganze Breite
function windowSize(w) {
  const size = petSize();
  if (!wideWindows.has(w)) return size;
  return { width: workArea().width, height: size.height + Math.round(340 * Math.max(1, settings.groesse || 1)) };
}

let hiddenForFullscreen = false;
function updateFullscreen(fullscreen) {
  const hide = fullscreen && !settings.imVollbild;
  if (hide === hiddenForFullscreen) return;
  hiddenForFullscreen = hide;
  for (const w of pets()) { if (hide) w.hide(); else w.showInactive(); }
}

// Was gerade vorne läuft (Code, Video, Musik …) → Figur reagiert; Zeit je Art für die Tagesbilanz
let appCat = null, appFull = false, appTitle = '', appTick = 0, appZeitDirty = false;
function updateApp(title, fullscreen) {
  const cat = apps.classify(title, fullscreen);
  if (cat !== appCat || Boolean(fullscreen) !== appFull) { appCat = cat; appFull = Boolean(fullscreen); sendAll('app', cat, appFull); }
  if (title !== appTitle) { appTitle = title; sendAll('app-switch'); } // Fensterwechsel (für „Wo warst du gerade?“)
  // Zeit zählen: nur wenn jemand da ist (weniger als 5 Minuten ohne Maus/Tastatur)
  const now = Date.now(), dt = appTick ? Math.min(30, (now - appTick) / 1000) : 0;
  appTick = now;
  let idle = 0;
  try { idle = powerMonitor.getSystemIdleTime(); } catch { /* egal */ }
  if (idle < 300 && dt > 0) {
    const z = settings.appZeit;
    if (z.tag !== dayKey()) { z.tag = dayKey(); z.pc = 0; z.cats = {}; }
    z.pc += dt;
    if (cat) z.cats[cat] = (z.cats[cat] || 0) + dt;
    appZeitDirty = true; // nicht counterDirty: das baut alle 3 s das Menü neu
  }
  // Tagesbilanz ab 20 Uhr, einmal am Tag
  if (settings.pcZeit !== false && new Date().getHours() >= 20 && settings.bilanzTag !== dayKey()) {
    const text = apps.summary(settings.appZeit.tag === dayKey() ? settings.appZeit : null);
    if (text) {
      settings.bilanzTag = dayKey();
      saveSettings();
      sendAll('summary', text);
      if (settings.bilanzMeldung && tray && process.platform === 'win32') tray.displayBalloon({ title: 'Tagesbilanz', content: text, iconType: 'info' });
    }
  }
}

// Mini-Claude merkt, wenn ein Claude-Fenster vorne ist (Desktop-App oder claude.ai im Browser)
let claudeActive = false;
function updateClaude(title) {
  const active = /\bClaude\b/.test(title || '') && !/Claude (Desktop )?Buddy|Desktop Ente/.test(title);
  if (active === claudeActive) return;
  claudeActive = active;
  sendAll('claude', active);
}

// ---------- Tippzähler ----------
const dayKey = (d = new Date()) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
const fmt = (n) => n.toLocaleString('de-DE');
const shortDay = (key, opts = { weekday: 'short', day: 'numeric', month: 'numeric' }) => new Date(key + 'T12:00').toLocaleDateString('de-DE', opts);
let counterDirty = false;

// Meilensteine für Abzeichen (Tastendrücke insgesamt)
const BADGES = [1000, 10000, 50000, 100000, 250000, 500000, 1000000];
function markOldBadges() {
  // was vor dieser Version schon erreicht war, gilt als „früher“ erreicht (ohne Feier)
  for (const m of BADGES) if (settings.zaehler.gesamt >= m && !settings.abzeichen[m]) settings.abzeichen[m] = 'früher';
}
function badgesMenu() {
  const next = BADGES.find((m) => !settings.abzeichen[m]);
  const done = BADGES.filter((m) => settings.abzeichen[m]);
  return [
    ...(done.length ? done.map((m) => ({
      label: `★ ${fmt(m)} Tasten${settings.abzeichen[m] !== 'früher' ? ` (am ${shortDay(settings.abzeichen[m], { day: 'numeric', month: 'numeric', year: '2-digit' })})` : ''}`,
      enabled: false,
    })) : [{ label: 'Noch keins – das erste gibt es bei 1.000 Tasten', enabled: false }]),
    ...(next ? [{ type: 'separator' }, { label: `Nächstes: ${fmt(next)} (noch ${fmt(next - settings.zaehler.gesamt)})`, enabled: false }] : []),
  ];
}

function countKey() {
  const z = settings.zaehler;
  const tag = dayKey();
  if (z.tag !== tag) { z.tag = tag; z.heute = 0; } // neuer Tag
  z.heute++;
  z.gesamt++;
  if (z.gesamt % 1000 === 0) traitPoint('fleiss', 1);
  if (BADGES.includes(z.gesamt) && !settings.abzeichen[z.gesamt]) {
    settings.abzeichen[z.gesamt] = tag;
    sendAll('command', { type: 'badge', count: z.gesamt });
    log('abzeichen', z.gesamt);
    saveSettings();
  }
  z.tage[tag] = z.heute;
  if (z.heute > z.rekord) {
    // alter Rekord eines anderen Tages gerade geknackt: die Figur feiert
    if (z.rekordTag && z.rekordTag !== tag && z.rekord > 0) sendAll('command', 'record');
    z.rekord = z.heute;
    z.rekordTag = tag;
  }
  counterDirty = true;
}

// die letzten 7 Tage, ältere Einträge werden entfernt
function lastWeek() {
  const z = settings.zaehler;
  const days = [];
  for (let i = 6; i >= 0; i--) {
    const d = new Date();
    d.setDate(d.getDate() - i);
    const key = dayKey(d);
    days.push({ key, count: z.tage[key] || 0 });
  }
  const keep = new Set(days.map((d) => d.key));
  for (const key of Object.keys(z.tage)) if (!keep.has(key)) delete z.tage[key];
  return days;
}

function counterMenu() {
  const z = settings.zaehler;
  const heute = z.tag === dayKey() ? z.heute : 0;
  return [{ label: `Tippzähler: heute ${fmt(heute)}`, submenu: counterItems() }];
}
function counterItems() {
  const z = settings.zaehler;
  const heute = z.tag === dayKey() ? z.heute : 0;
  const week = lastWeek();
  const weekSum = week.reduce((s, d) => s + d.count, 0);
  const max = Math.max(1, ...week.map((d) => d.count));
  const rekord = z.rekordTag === dayKey() ? 'heute' : z.rekordTag ? shortDay(z.rekordTag) : '';
  return [
    { label: `Heute getippt: ${fmt(heute)}`, click: () => {} },
    {
      label: `Diese Woche: ${fmt(weekSum)}`,
      submenu: week.slice().reverse().map((d) => ({
        label: `${d.key === dayKey() ? 'Heute' : shortDay(d.key)}   ${fmt(d.count)}   ${'▮'.repeat(Math.round((d.count / max) * 10))}`,
        enabled: false,
      })),
    },
    { label: `Gesamt ${fmt(z.gesamt)} · Rekord ${fmt(z.rekord)}${rekord ? ` (${rekord})` : ''}`, enabled: false },
    { label: `Abzeichen (${BADGES.filter((m) => settings.abzeichen[m]).length} von ${BADGES.length})`, submenu: badgesMenu() },
  ];
}

// ---------- Wetter ----------
let weatherTimer = null;
async function refreshWeather() {
  clearTimeout(weatherTimer);
  const { wetter, ort } = settings.extras;
  if (!wetter || !ort) return;
  try {
    const w = await weatherApi.currentWeather(ort);
    if (!settings.extras.wetter) return; // inzwischen ausgeschaltet
    weather = w;
    weatherProblem = '';
    sendAll('weather', weather);
  } catch (err) {
    weatherProblem = 'Wetter gerade nicht erreichbar';
    log('wetter', err.message);
  }
  buildMenu();
  clearTimeout(weatherTimer);
  weatherTimer = setTimeout(refreshWeather, WEATHER_EVERY);
}

// ---------- Beobachten ----------
// ---------- Claude-Code-Begleiter ----------
let stopClaudeCode = null;
let claudeCodeState = 'idle';
let ccHookError = '';
function applyClaudeCode() {
  const want = settings.claudeCode !== false;
  if (want && !stopClaudeCode) {
    stopClaudeCode = watchClaudeCode({
      log,
      onChange: ({ state }) => { claudeCodeState = state; sendAll('command', { type: 'claudecode', state }); },
      onDone: ({ ms }) => { traitPoint('fleiss', 2); sendAll('command', { type: 'claudecode', event: 'done', ms }); },
    });
  } else if (!want && stopClaudeCode) {
    stopClaudeCode(); stopClaudeCode = null;
    claudeCodeState = 'idle';
    sendAll('command', { type: 'claudecode', state: 'idle' });
  }
}

function startWatchers() {
  applyClaudeCode();
  // Zähler: Menü alle 3 s auffrischen, alle 30 s speichern (nicht bei jedem Tastendruck)
  setInterval(() => { if (counterDirty) buildMenu(); }, 3000);
  setInterval(() => { if (counterDirty) { counterDirty = false; saveSettings(); } }, 30000);
  setInterval(() => { if (appZeitDirty && !counterDirty) { appZeitDirty = false; saveSettings(); } }, 5 * 60 * 1000); // Minuten für die Tagesbilanz
  setInterval(tickRuntime, 60 * 1000);
  setInterval(checkRecap, 10 * 60 * 1000);
  setTimeout(checkRecap, 60 * 1000);
  if (!settings.ersterStart) { settings.ersterStart = dayKey(); saveSettings(); }

  stopWatcher = startWatching({
    getInterval: () => energy().watchMs,
    onKey: () => {
      countKey();
      if (settings.tastatur) sendAll('key');
    },
    onRightButton: (down) => sendAll('rbutton', down),
    onState: ({ fullscreen, title }) => {
      if (!win) return;
      updateFullscreen(fullscreen);
      updateClaude(title);
      updateApp(title, fullscreen);
      // „Nicht stören“ ist abgelaufen
      if (settings.nichtStoerenBis && Date.now() > settings.nichtStoerenBis) {
        settings.nichtStoerenBis = 0;
        saveSettings();
        sendSettings();
        buildMenu();
      }
    },
  });

  // Mauszeiger verfolgen, damit die Figur hinschauen kann (im Energiesparmodus seltener)
  let lastPos = '';
  let lastRaise = 0;
  let lastWinPoll = 0;
  let lastRect = '';
  const win32 = loadWin32();
  const pollCursor = () => {
    if (win && !win.isDestroyed() && !hiddenForFullscreen) {
      const p = screen.getCursorScreenPoint();
      // Zeiger über der Figur: Fenster wieder ganz nach vorne holen. Die Taskleiste (auch mit
      // TranslucentTB) schiebt sich sonst nach einem Klick über die Figur, und die lässt sich
      // erst wieder anfassen, wenn die Taskleiste den Fokus verliert.
      for (const w of pets()) {
        const b = w.getBounds();
        const over = p.x >= b.x && p.x < b.x + b.width && p.y >= b.y && p.y < b.y + b.height;
        if (over && Date.now() - lastRaise > 400) {
          lastRaise = Date.now();
          w.setAlwaysOnTop(true, 'screen-saver');
          w.moveTop();
        }
      }
      const a = workArea();
      const pos = { x: p.x - a.x, y: p.y - a.y };
      const va = visit ? areaOf(win) : null; // Figur auf Ausflug: Zeiger relativ zu ihrem Bildschirm
      // Fenster wird verschoben oder vergrößert: Position an die Figur schicken (nicht im Modus Hart)
      // nur wenn sich der Zeiger bewegt (Fenster werden mit der Maus verschoben) – spart Rechenzeit
      const cursorMoved = pos.x + ',' + pos.y !== lastPos;
      if (win32 && cursorMoved && settings.energiesparen < 3 && Date.now() - lastWinPoll >= 100) {
        lastWinPoll = Date.now();
        const fg = win32.foreground();
        if (fg && !/Claude (Desktop )?Buddy/.test(fg.title) && !IGNORED_WINDOW_CLASSES.has(fg.cls) && !fg.maximized) {
          const key = `${fg.hwnd}:${fg.x},${fg.y},${fg.width},${fg.height}`;
          if (lastRect && key !== lastRect && lastRect.split(':')[0] === String(fg.hwnd)) {
            const r = screen.screenToDipRect(null, { x: fg.x, y: fg.y, width: fg.width, height: fg.height });
            for (const w of pets()) if (!(visit && w === win)) w.webContents.send('window', { x: r.x - a.x, y: r.y - a.y, width: r.width, height: r.height });
          }
          lastRect = key;
        } else lastRect = '';
      }
      const key = pos.x + ',' + pos.y;
      if (key !== lastPos) for (const w of pets()) w.webContents.send('cursor', va && w === win ? { x: p.x - va.x, y: p.y - va.y } : pos);
      lastPos = key;
    }
    setTimeout(pollCursor, energy().cursorMs);
  };
  pollCursor();
}

// ---------- Auf Fenster setzen ----------
let perch = null; // { hwnd, key }
let perchTimer = null;
function perchRect(r) {
  const a = workArea();
  const d = screen.screenToDipRect(null, { x: r.left, y: r.top, width: r.right - r.left, height: r.bottom - r.top });
  return { left: d.x - a.x, top: d.y - a.y, width: d.width, height: d.height };
}
function startPerchWatch() {
  clearTimeout(perchTimer);
  const tick = () => {
    if (!perch || !win || win.isDestroyed()) return;
    const win32 = loadWin32();
    const r = win32 ? win32.rectOf(perch.hwnd) : { gone: 'keine Windows-Funktionen' };
    const off = !(settings.aufFenstern || settings.fensterSpringen || settings.parkour !== false);
    if (r.gone || off) {
      // Fenster zu oder minimiert: Figur fällt runter
      log('fenster', 'runtergefallen:', off ? 'ausgeschaltet' : r.gone);
      perch = null;
      win.webContents.send('perch', null);
      return;
    }
    const key = `${r.left},${r.top},${r.right},${r.bottom}`;
    if (key !== perch.key) { perch.key = key; win.webContents.send('perch', perchRect(r)); }
    perchTimer = setTimeout(tick, settings.energiesparen >= 3 ? 250 : 40); // flüssig mitfahren
  };
  tick();
}

// Desktop, Taskleiste und Startmenü sind keine Fenster, die man verschiebt
const IGNORED_WINDOW_CLASSES = new Set(['Progman', 'WorkerW', 'Shell_TrayWnd', 'Shell_SecondaryTrayWnd', 'Windows.UI.Core.CoreWindow', 'XamlExplorerHostIslandWindow']);

// Die Figur bekommt nur, was sie braucht (der Update-Schlüssel bleibt im Hauptprozess)
const petSettings = () => ({
  schwerkraft: settings.schwerkraft,
  mikrofon: settings.mikrofon,
  groesse: settings.groesse,
  energiesparen: settings.energiesparen,
  nichtStoerenBis: settings.nichtStoerenBis,
  aufFenstern: settings.aufFenstern,
  laufen: settings.laufen,
  fensterSpringen: settings.fensterSpringen,
  parkour: settings.parkour !== false,
  zusammenSpielen: settings.zusammenSpielen !== false,
  charakter: charakterInfo(),
  pausen: settings.pausen,
  launeAn: settings.launeAn,
  laune: settings.laune,
  zweiteFigur: Boolean(settings.zweiteFigur),
  zubehoer: settings.zubehoer,
  zubehoerBrille: settings.zubehoerBrille,
  zubehoerEffekt: settings.zubehoerEffekt,
  zubehoerMund: settings.zubehoerMund,
  zubehoerKleidung: settings.zubehoerKleidung,
  zubehoerBegleiter: settings.zubehoerBegleiter,
  zubehoerHand: settings.zubehoerHand,
  zubehoerHals: settings.zubehoerHals,
  fangen: settings.fangen,
  lebhaft: settings.lebhaft || 'ruhig',
  appReaktionen: settings.appReaktionen !== false,
  pcZeit: settings.pcZeit !== false,
  mausReaktionen: settings.mausReaktionen !== false,
  symbole: settings.symbole !== false,
  autoRuhe: settings.autoRuhe !== false,
  trinken: settings.trinken !== false,
  goldTeile: settings.goldTeile.filter((k) => !settings.goldAus.includes(k)),
  geschenk: settings.geschenkTag !== dayKey(),
  geschenkGold: settings.geschenkTag !== dayKey() && goldenToday(),
  name: settings.name,
  name2: settings.name2,
  rauchen: settings.rauchen,
  extras: { ...settings.extras, ort: undefined },
});

function sendSettings() {
  sendAll('settings', petSettings());
}

// ---------- Spielzeit: was mit der Figur gemacht wurde, mit eigenen Abzeichen ----------
const PLAY_STATS = {
  gefuettert: { label: 'Gefüttert', steps: [10, 50, 100, 500] },
  gestreichelt: { label: 'Gestreichelt', steps: [10, 50, 200, 1000] },
  ball: { label: 'Ballkontakte', steps: [25, 100, 500, 2000] },
  abgeklatscht: { label: 'Abgeklatscht', steps: [10, 50, 200] },
  geworfen: { label: 'Geworfen', steps: [10, 50, 200] },
  koerbe: { label: 'Körbe getroffen', steps: [5, 25, 100, 500] },
};
// ---------- Persönlichkeit ----------
// Wie du mit ihr umgehst, prägt sie mit der Zeit: viel spielen → verspielt, viel streicheln und füttern → gemütlich,
// viel Fokus, Tippen und Claude Code → fleißig. Jeden Tag verblasst ein Teil (5 %), so kann sie sich wieder ändern.
const TRAIT_POINTS = { gestreichelt: ['kuschel', 1], gefuettert: ['kuschel', 2], ball: ['spiel', 0.2], abgeklatscht: ['spiel', 1], geworfen: ['spiel', 0.5], koerbe: ['spiel', 1] };
const TRAITS = [['spiel', 'verspielt'], ['kuschel', 'gemütlich'], ['fleiss', 'fleißig']];
let charakterDirty = false;
function traitPoint(trait, n = 1) {
  const c = settings.charakter || (settings.charakter = { spiel: 0, kuschel: 0, fleiss: 0, tag: '' });
  const tag = dayKey();
  if (c.tag && c.tag !== tag) {
    const days = Math.max(1, Math.min(60, Math.round((new Date(tag) - new Date(c.tag)) / 86400000) || 1));
    for (const [k] of TRAITS) c[k] = Math.round((Number(c[k]) || 0) * Math.pow(0.95, days) * 100) / 100;
  }
  c.tag = tag;
  c[trait] = (Number(c[trait]) || 0) + n;
  charakterDirty = true;
}
// Anteile 0…1 und wie ausgeprägt sie schon ist (0 am Anfang, 1 ab 80 Punkten)
function charakterInfo() {
  const c = settings.charakter || {};
  const total = TRAITS.reduce((s, [k]) => s + (Number(c[k]) || 0), 0);
  const share = Object.fromEntries(TRAITS.map(([k]) => [k, total ? (Number(c[k]) || 0) / total : 0]));
  const top = TRAITS.map(([k, name]) => ({ k, name, v: share[k] })).sort((a, b) => b.v - a.v)[0];
  const strength = Math.min(1, total / 80);
  return { ...share, strength, top: strength >= 0.25 && top.v >= 0.4 ? top.k : null, name: top.name };
}
setInterval(() => { if (charakterDirty && settings) { charakterDirty = false; saveSettings(); sendSettings(); } }, 5 * 60 * 1000);
let statSaveTimer = null;
function countStat(key) {
  const stat = PLAY_STATS[key];
  if (!stat) return;
  if (TRAIT_POINTS[key]) traitPoint(...TRAIT_POINTS[key]);
  const n = (settings.spielzeit[key] || 0) + 1;
  settings.spielzeit[key] = n;
  const today = dayStats();
  if (key in today) today[key]++;
  if (stat.steps.includes(n) && !settings.spielAbzeichen[`${key}:${n}`]) {
    settings.spielAbzeichen[`${key}:${n}`] = dayKey();
    sendAll('command', { type: 'badge' });
    log('spiel-abzeichen', key, n);
    saveSettings();
  }
  clearTimeout(statSaveTimer);
  statSaveTimer = setTimeout(() => { saveSettings(); buildMenu(); }, 3000);
}
// Tageswerte für den Wochenrückblick (die letzten 14 Tage)
function dayStats(tag = dayKey()) {
  if (!settings.tage[tag]) settings.tage[tag] = { min: 0, gefuettert: 0, gestreichelt: 0, ball: 0 };
  return settings.tage[tag];
}
function pruneDays() {
  const keep = new Set(Array.from({ length: 14 }, (_, i) => dayKey(new Date(Date.now() - i * 86400000))));
  for (const k of Object.keys(settings.tage)) if (!keep.has(k)) delete settings.tage[k];
}
function weekSummary() {
  const days = Array.from({ length: 7 }, (_, i) => dayKey(new Date(Date.now() - i * 86400000)));
  const sum = { tasten: 0, min: 0, gefuettert: 0, gestreichelt: 0, ball: 0 };
  let best = null;
  for (const k of days) {
    const keys = settings.zaehler.tage[k] || 0;
    sum.tasten += keys;
    if (!best || keys > best.keys) best = { k, keys };
    const d = settings.tage[k];
    if (d) for (const f of ['min', 'gefuettert', 'gestreichelt', 'ball']) sum[f] += d[f] || 0;
  }
  return { ...sum, best: best && best.keys > 0 ? best : null };
}
function weekLines() {
  const w = weekSummary();
  return [
    `${fmt(w.tasten)} Tasten · ${formatDuration(w.min)} zusammen`,
    `${fmt(w.gefuettert)}× gefüttert · ${fmt(w.gestreichelt)}× gestreichelt · ${fmt(w.ball)} Ballkontakte`,
    ...(w.best ? [`Bester Tag: ${shortDay(w.best.k, { weekday: 'long' })} mit ${fmt(w.best.keys)} Tasten`] : []),
  ];
}
function showRecap() {
  const name = settings.name || CHARACTERS[settings.figur].name;
  if (tray && process.platform === 'win32') tray.displayBalloon({ title: `Wochenrückblick mit ${name}`, content: weekLines().join('\n'), iconType: 'info' });
  sendAll('command', 'record'); // kleine Feier
  log('wochenrückblick', weekLines().join(' | '));
}
// Sonntagabend (ab 18 Uhr) oder, falls verpasst, Montag bis Mittwoch: einmal pro Woche
function checkRecap() {
  if (!settings) return;
  const d = new Date();
  let sunday = null;
  if (d.getDay() === 0 && d.getHours() >= 18) sunday = d;
  else if (d.getDay() >= 1 && d.getDay() <= 3) sunday = new Date(d.getTime() - d.getDay() * 86400000);
  if (!sunday) return;
  const key = dayKey(sunday);
  if (settings.rueckblick === key) return;
  settings.rueckblick = key;
  saveSettings();
  showRecap();
}

// Laufzeit: jede Minute, die Claude Desktop Buddy läuft, zählt mit (auch über Updates hinweg)
const TIME_BADGES = [1, 10, 50, 100, 250, 500, 1000, 2500, 5000, 10000]; // Stunden
function formatDuration(min) {
  const h = Math.floor(min / 60);
  const m = Math.floor(min % 60);
  if (h === 0) return `${m} Min.`;
  if (h >= 100) return `${fmt(h)} Std.`;
  return `${h} Std. ${m} Min.`;
}
function tickRuntime() {
  if (!settings) return;
  if (!settings.ersterStart) settings.ersterStart = dayKey();
  const tag = dayKey();
  if (settings.laufzeitHeute.tag !== tag) settings.laufzeitHeute = { tag, min: 0 };
  settings.laufzeitHeute.min++;
  settings.laufzeitMin++;
  dayStats(tag).min++;
  if (settings.laufzeitHeute.min === 1) pruneDays();
  // volle Stunden-Meilensteine: Medaille und Konfetti
  const hours = settings.laufzeitMin / 60;
  if (TIME_BADGES.includes(hours) && !settings.spielAbzeichen[`zeit:${hours}`]) {
    settings.spielAbzeichen[`zeit:${hours}`] = tag;
    sendAll('command', { type: 'badge' });
    log('laufzeit-abzeichen', hours, 'Stunden');
  }
  counterDirty = true; // wird mit dem Tippzähler gespeichert und im Menü aufgefrischt
}
function runtimeMenu() {
  const next = TIME_BADGES.find((h) => !settings.spielAbzeichen[`zeit:${h}`]);
  const since = settings.ersterStart ? shortDay(settings.ersterStart, { day: 'numeric', month: 'numeric', year: 'numeric' }) : 'heute';
  return [
    { label: `Zusammen verbracht: ${formatDuration(settings.laufzeitMin)}`, enabled: false },
    { label: `Heute: ${formatDuration(settings.laufzeitHeute.tag === dayKey() ? settings.laufzeitHeute.min : 0)}   ·   seit ${since}`, enabled: false },
    ...(next ? [{ label: `Nächstes Zeit-Abzeichen bei ${fmt(next)} Std.`, enabled: false }] : [{ label: 'Alle Zeit-Abzeichen geschafft!', enabled: false }]),
    { type: 'separator' },
  ];
}

function playMenu() {
  const items = Object.entries(PLAY_STATS).map(([key, stat]) => {
    const n = settings.spielzeit[key] || 0;
    const stars = stat.steps.filter((s) => settings.spielAbzeichen[`${key}:${s}`]).length;
    const next = stat.steps.find((s) => !settings.spielAbzeichen[`${key}:${s}`]);
    return {
      label: `${stat.label}: ${fmt(n)}   ${'★'.repeat(stars)}${'☆'.repeat(stat.steps.length - stars)}${next ? `   (nächstes bei ${fmt(next)})` : ''}`,
      enabled: false,
    };
  });
  return [
    ...runtimeMenu(),
    ...items,
    { type: 'separator' },
    { label: 'Wochenrückblick (letzte 7 Tage)', submenu: [...weekLines().map((label) => ({ label, enabled: false })), { type: 'separator' }, { label: 'Als Meldung zeigen', click: showRecap }] },
  ];
}

// ---------- Tägliches Geschenk: jeden Tag ein Päckchen mit einem Zubehör ----------
// Drei Plätze, die sich kombinieren lassen: Kopf, Brille, Effekt. ✦ = selten (goldenes Päckchen).
const SLOTS = { kopf: 'zubehoer', mund: 'zubehoerMund', hand: 'zubehoerHand', hals: 'zubehoerHals', begleiter: 'zubehoerBegleiter', effekt: 'zubehoerEffekt' };
const SLOT_NAMES = { kopf: 'Kopf', mund: 'Mund (Klick auf die Figur benutzt es)', hand: 'Hand', hals: 'Hals', begleiter: 'Begleiter', effekt: 'Effekt' };
const ITEMS = [
  // Kopf
 
  ['CROWN', 'Krone', 'kopf'],
  // Mund
  ['CIGARETTE', 'Zigarette', 'mund'], ['JOINT', 'Joint', 'mund'], ['CIGAR', 'Zigarre', 'mund'], ['PIPE', 'Pfeife', 'mund'], ['VAPE', 'Vape', 'mund'],
  ['TOOTHPICK', 'Zahnstocher', 'mund'], ['CIGARILLO', 'Zigarillo', 'mund'], ['ROLLIE', 'Selbstgedrehte', 'mund'], ['SLIM', 'Slim-Zigarette', 'mund'],
  ['FRUITVAPE', 'Bunte Einweg-Vape', 'mund'], ['GRILLZ', 'Grillz (Goldzähne)', 'mund'],
  ['SHERLOCK', 'Sherlock-Pfeife', 'mund'], ['VAPEXXL', 'XXL-Vape', 'mund'], ['NOSESPRAY', 'Nasenspray', 'mund'], ['HOSE', 'Shisha-Schlauch', 'mund'],
  // Begleiter
  ['BUBBLETEA', 'Bubble-Tea', 'begleiter'], ['BED', 'Mini-Bett', 'begleiter'], ['MINITEDDY', 'Mini-Teddy', 'begleiter'],
  ['FIREPLACE', 'Kamin', 'begleiter'], ['FRIDGE', 'Mini-Kühlschrank', 'begleiter'],
 
  ['XMASTREE', 'Mini-Weihnachtsbaum', 'begleiter'],
  // Hand
  ['DRINK', 'Drink mit Eis', 'hand'],
 
  // Hals
  ['SCARF', 'Schal', 'hals'], ['GOLDCHAIN', 'Goldkette ✦', 'hals', true],
  // Alltags-Teile (normales tägliches Geschenk)
 
 
  ['CAT', 'Mini-Katze', 'begleiter'],
 
  ['CAPY', 'Capybara', 'begleiter'],
  ['ASHTRAY', 'Aschenbecher', 'begleiter'], ['SHISHA', 'Mini-Shisha', 'begleiter'], ['BONG', 'Mini-Bong', 'begleiter'], ['ENERGYCAN', 'Energydose', 'begleiter'],
  ['SNUSCAN', 'Snus-Dose', 'begleiter'], ['CIGPACK', 'Kippenschachtel', 'begleiter'], ['ZIPPO', 'Sturmfeuerzeug', 'begleiter'],
  // neu in 1.64
  ['WIZARD', 'Zauberhut', 'kopf'], ['FLOWERCROWN', 'Blumenkranz', 'kopf'], ['TIARA', 'Diadem ✦', 'kopf', true],
  ['PEARLS', 'Perlenkette', 'hals'], ['LEI', 'Blumenkette', 'hals'],
  ['PENGUIN', 'Mini-Pinguin', 'begleiter'], ['FROG', 'Mini-Frosch', 'begleiter'], ['FISHBOWL', 'Goldfisch im Glas', 'begleiter'], ['RUBBERDUCK', 'Quietscheente', 'begleiter'],
  // neu in 1.67
  ['FLYCAP', 'Pilzhut', 'kopf'], ['CHEFHAT', 'Kochmütze', 'kopf'], ['ANTLERS', 'Rentiergeweih', 'kopf'],
  ['BELLCOLLAR', 'Glöckchen-Halsband', 'hals'],
  ['OWL', 'Mini-Eule ✦', 'begleiter', true], ['SNAIL', 'Schnecke', 'begleiter'], ['MINISNOWMAN', 'Mini-Schneemann', 'begleiter'],
  // Effekte
  ['GOLDDUST', 'Goldstaub', 'effekt'], ['GLITTER', 'Glitzer-Funkeln', 'effekt'], ['SNOWAROUND', 'Schneeflocken', 'effekt'], ['BREATH', 'Warmer Atem', 'effekt'],
  ['COZYGLOW', 'Kuschel-Schimmer', 'effekt'], ['STARCIRCLE', 'Sternenkreis', 'effekt'], ['BOKEH', 'Lichtkugeln', 'effekt'], ['FROSTFLOOR', 'Frost-Glitzer', 'effekt'],
  ['GOLDSHADOW', 'Goldener Schatten', 'effekt'], ['RINGPRO', 'Rauchring-Profi', 'effekt'],
  // selten (goldenes Päckchen)
  ['GOLDCROWN', 'Goldkrone ✦', 'kopf', true], ['SIMPLECROWN', 'Schlichte Goldkrone ✦', 'kopf', true],
  ['JOINTCROWN', 'Joint-Krone ✦', 'kopf', true],
  ['ORANGECAN', 'Orangen-Dose (legendär) ✦', 'begleiter', true], ['BLACKCAN', 'Schwarze Energydose ✦', 'begleiter', true], ['LIMECAN', 'Limetten-Dose (legendär) ✦', 'begleiter', true],
  ['NEONVAPE', 'Neon-Vape ✦', 'mund', true], ['JOINTXXL', 'XXL-Joint ✦', 'mund', true], ['GOLDJOINT', 'Joint mit Goldpapier ✦', 'mund', true],
  ['GOLDRINGCIGAR', 'Zigarre mit Goldring ✦', 'mund', true], ['CIGARXXL', 'Zigarre XXL ✦', 'mund', true], ['DIAMONDCIG', 'Diamant-Zigarette ✦', 'mund', true],
  ['GOLDPICK', 'Goldener Zahnstocher ✦', 'mund', true], ['GOLDBARS', 'Goldbarren ✦', 'begleiter', true],
  ['FIREAURA', 'Flammen-Aura ✦', 'effekt', true], ['SMOKEAURA', 'Rauch-Aura ✦', 'effekt', true], ['GOLDOUTLINE', 'Gold-Umriss ✦', 'effekt', true],
  ['DIAMOND', 'Diamant-Funkeln ✦', 'effekt', true], ['AURORA', 'Polarlicht ✦', 'effekt', true], ['CRYSTALS', 'Kristall-Splitter ✦', 'effekt', true],
];
// alte Teile (Standard-Mützen, Brillen, Kleidung): fliegen aus der Sammlung
const REMOVED_ITEMS = ['CAP', 'BEANIE', 'BOW', 'FLOWER', 'CHEF', 'ANTENNA', 'SHADES', 'PIXELSHADES', 'WINTERJACKET', 'HOODIE', 'LEATHER', 'SWEATER',
  'BUBBLEPIPE', 'HORN', 'LOLLI', 'GUM'];
const itemOf = (key) => ITEMS.find(([k]) => k === key);
const accessoryName = (key) => (itemOf(key) || [key, key])[1];
const GOLDEN = ITEMS.filter((it) => it[3]);
const NORMAL = ITEMS.filter((it) => !it[3]);
// alte Einstellungen: entfernte Teile raus, getragenes Teil in den passenden Platz
function migrateAccessories() {
  settings.sammlung = settings.sammlung.filter((k) => itemOf(k));
  for (const slotKey of Object.values(SLOTS)) if (settings[slotKey] && !itemOf(settings[slotKey])) settings[slotKey] = null;
  settings.zubehoerBrille = null; // Plätze gibt es nicht mehr
  settings.zubehoerKleidung = null;
  const old = settings.zubehoer && itemOf(settings.zubehoer);
  if (old && old[2] !== 'kopf') { settings[SLOTS[old[2]]] = old[0]; settings.zubehoer = null; }
}
// heute golden? jedes 10. Geschenk sicher, sonst etwa jeder neunte Tag
const GOLD_CHANCE = 0.06; // etwa jedes 16. Geschenk
function goldenToday() {
  const day = Math.floor(new Date(`${dayKey()}T12:00`).getTime() / 86400000);
  const missingGold = GOLDEN.some(([k]) => !settings.sammlung.includes(k));
  return missingGold && (settings.geschenkAnzahl % 10 === 9 || day % 9 === 4);
}
function openGift(sender) {
  if (settings.geschenkTag === dayKey()) return;
  const golden = goldenToday();
  settings.geschenkTag = dayKey();
  settings.geschenkAnzahl++;
  let missing = (golden ? GOLDEN : NORMAL).filter(([k]) => !settings.sammlung.includes(k));
  if (!missing.length) missing = ITEMS.filter(([k]) => !settings.sammlung.includes(k));
  let item = null;
  // ganz selten (oder wenn schon alles da ist): ein gesammeltes Teil in Gold
  const goldable = ITEMS.filter(([k, , slot]) => slot !== 'effekt' && k !== 'BED' && settings.sammlung.includes(k) && !settings.goldTeile.includes(k));
  if (goldable.length && (!missing.length || Math.random() < GOLD_CHANCE)) {
    const it = goldable[Math.floor(Math.random() * goldable.length)];
    item = it[0];
    settings.goldTeile.push(item);
    settings[SLOTS[it[2]]] = item;
    saveSettings();
    log('geschenk gold', item);
    sender.send('command', { type: 'gift', item, name: `Gold-${accessoryName(item)}`, golden: true, slot: it[2], goldVariant: true });
    changeMood(12);
    sendSettings();
    buildMenu();
    return;
  }
  if (missing.length) {
    const it = missing[Math.floor(Math.random() * missing.length)];
    item = it[0];
    settings.sammlung.push(item);
    settings[SLOTS[it[2]]] = item; // gleich anziehen
  }
  saveSettings();
  log('geschenk', item || 'alles gesammelt');
  sender.send('command', { type: 'gift', item, name: item ? accessoryName(item) : null, golden, slot: item ? itemOf(item)[2] : null });
  changeMood(10);
  sendSettings();
  buildMenu();
}


function accessoryMenu() {
  const owned = ITEMS.filter(([k]) => settings.sammlung.includes(k));
  const items = [];
  for (const [slot, key] of Object.entries(SLOTS)) {
    const mine = owned.filter((it) => it[2] === slot);
    const all = ITEMS.filter((it) => it[2] === slot).length;
    items.push({
      label: `${SLOT_NAMES[slot]}: ${settings[key] ? accessoryName(settings[key]) : 'nichts'}   (${mine.length}/${all})`,
      submenu: [
        { label: 'Nichts', type: 'radio', checked: !settings[key], click: () => setAccessory(key, null) },
        ...mine.map(([k, name]) => ({ label: name, type: 'radio', checked: settings[key] === k, click: () => setAccessory(key, k) })),
        ...(mine.length < all ? [{ type: 'separator' }, { label: `Noch ${all - mine.length} zu finden`, enabled: false }] : []),
      ],
    });
  }
  items.push({ type: 'separator' });
  items.push({
    label: owned.length < ITEMS.length
      ? `Noch ${ITEMS.length - owned.length} im täglichen Geschenk zu finden (✦ = selten, goldenes Päckchen)`
      : 'Alles gesammelt!',
    enabled: false,
  });
  return items;
}
function setAccessory(slotKey, key) {
  settings[slotKey] = key;
  saveSettings();
  sendSettings();
  buildMenu();
}
// neuer Tag: Geschenk liegt wieder bereit
let lastGiftCheck = '';
setInterval(() => {
  if (!settings || lastGiftCheck === dayKey()) return;
  lastGiftCheck = dayKey();
  sendSettings();
}, 5 * 60 * 1000);

// ---------- Farbvarianten ----------
const COLORS = [
  ['original', 'Original'], ['blau', 'Blau'], ['gruen', 'Grün'], ['lila', 'Lila'],
  ['rosa', 'Rosa'], ['gold', 'Gold'], ['mitternacht', 'Mitternacht'],
];
// Dosen haben ihre echten Sorten, alle anderen Figuren die allgemeinen Farben
const colorsFor = (fig) => (CHARACTERS[fig] && CHARACTERS[fig].sorten) || COLORS;
// alte Farbe (blau, grün …) bei einer Dose: als die Sorte anzeigen, die dafür benutzt wird
function sorteOf(fig, farbe) {
  const c = CHARACTERS[fig];
  if (!c || !c.sorten || c.sorten.some(([k]) => k === farbe)) return farbe;
  const v = c.variants && c.variants[farbe];
  return v ? v.slice(fig.length + 1) : 'original';
}
function setColor(key, second) {
  settings[second ? 'farbe2' : 'farbe'] = key;
  saveSettings();
  const w = second ? win2 : win;
  if (w && !w.isDestroyed()) w.reload();
  buildMenu();
}
const colorMenu = (second) => colorsFor(second ? settings.zweiteFigur : settings.figur).map(([key, label]) => ({
  label, type: 'radio', checked: settings[second ? 'farbe2' : 'farbe'] === key, click: () => setColor(key, second),
}));

// ---------- Neue Datei auf dem Desktop: die Figur schaut neugierig ----------
function watchDesktop() {
  let dir;
  try { dir = app.getPath('desktop'); } catch { return; }
  let timer = null;
  try {
    fs.watch(dir, (type, name) => {
      if (type !== 'rename' || !name || name.startsWith('~$') || /\.(tmp|crdownload|part)$/i.test(name) || name === 'desktop.ini') return;
      const file = path.join(dir, name);
      clearTimeout(timer);
      timer = setTimeout(() => {
        try {
          const st = fs.statSync(file);
          if (Date.now() - Math.max(st.birthtimeMs || 0, st.mtimeMs) > 15000) return; // nur wirklich neue Dateien
          sendAll('command', { type: 'desktop' });
        } catch { /* gelöscht statt neu */ }
      }, 800);
    });
  } catch (err) { log('desktop', err.message); }
  // Desktop voll (mehr als 30 Dateien und Ordner): ab und zu fegen und vorwurfsvoll gucken (höchstens alle 2 Stunden)
  let lastMessy = 0;
  const checkMessy = () => {
    if (settings.aufraeumen === false || Date.now() - lastMessy < 2 * 3600 * 1000) return;
    fs.readdir(dir, (err, names) => {
      if (err) return;
      const n = names.filter((x) => x !== 'desktop.ini' && !x.startsWith('~$') && !x.startsWith('.')).length;
      if (n <= DESKTOP_MESSY) return;
      lastMessy = Date.now();
      sendAll('command', { type: 'messy', n });
    });
  };
  setTimeout(checkMessy, 20 * 60 * 1000);
  setInterval(checkMessy, 15 * 60 * 1000);
}
const DESKTOP_MESSY = 30;

// ---------- Laune ----------
const moodWord = (v) => (v >= 80 ? 'überglücklich' : v >= 60 ? 'fröhlich' : v >= 40 ? 'okay' : v >= 20 ? 'traurig' : 'sehr traurig');
let moodSaveTimer = null;
function changeMood(delta) {
  if (!settings.launeAn) return;
  const before = Math.round(settings.laune);
  settings.laune = Math.min(100, Math.max(0, settings.laune + delta));
  if (delta > 0) settings.launeZeit = Date.now();
  if (Math.round(settings.laune) === before) return;
  sendSettings();
  clearTimeout(moodSaveTimer);
  moodSaveTimer = setTimeout(() => { saveSettings(); buildMenu(); }, 2000);
}
// ohne Beachtung sinkt die Laune langsam: 3 Punkte pro halber Stunde (auch während die App aus war, höchstens 30)
function decayMood() {
  if (!settings.launeAn) return;
  const since = Date.now() - (settings.launeZeit || Date.now());
  const steps = Math.min(10, Math.floor(since / (30 * 60 * 1000)));
  if (steps < 1) return;
  settings.launeZeit = Date.now();
  changeMood(-3 * steps);
}

// Größe immer in 10er-Schritten: 10 %, 20 %, 30 % … 300 %
const snapSize = (v) => Math.min(MAX_SIZE, Math.max(MIN_SIZE, Math.round(v * 10) / 10));
function setSize(size) {
  settings.groesse = snapSize(Math.min(MAX_SIZE, Math.max(MIN_SIZE, size)));
  saveSettings();
  fitPetWindow();
  sendSettings();
  buildMenu();
}

function setFigur(id) {
  if (!CHARACTERS[id] || id === settings.figur) return;
  settings.figur = id;
  saveSettings();
  win.reload();
  buildMenu();
}

function setSecondPet(id) {
  const before = settings.zweiteFigur;
  settings.zweiteFigur = id && CHARACTERS[id] ? id : null;
  saveSettings();
  if (win2 && before && settings.zweiteFigur && before !== settings.zweiteFigur) win2.reload();
  applySecondPet();
  sendSettings();
  buildMenu();
}

// ---------- Downloads: fertige Datei im Download-Ordner → Figur freut sich ----------
function watchDownloads() {
  let dir;
  try { dir = app.getPath('downloads'); } catch { return; }
  const pending = /\.(crdownload|part|partial|tmp|download|opdownload)$/i;
  let timer = null;
  try {
    fs.watch(dir, (_type, name) => {
      if (!name || pending.test(name) || name.startsWith('.')) return;
      const file = path.join(dir, name);
      clearTimeout(timer);
      timer = setTimeout(() => {
        try {
          const st = fs.statSync(file);
          if (!st.isFile() || st.size === 0 || Date.now() - st.mtimeMs > 15000) return;
          sendAll('command', { type: 'download' });
        } catch { /* Datei schon wieder weg */ }
      }, 1500);
    });
  } catch (err) { log('downloads', err.message); }
}

function setExtra(key, value) {
  settings.extras[key] = value;
  saveSettings();
  sendSettings();
  if (key === 'wetter') refreshWeather();
  buildMenu();
}

function setDnd(minutes) {
  settings.nichtStoerenBis = minutes ? Date.now() + minutes * 60000 : 0;
  saveSettings();
  sendSettings();
  buildMenu();
}

// ---------- Kleines Eingabefeld (eigene Größe, Schlüssel, Geburtstag, Ort) ----------
function askText(opts) {
  return new Promise((resolve) => {
    if (promptWin) promptWin.destroy();
    const a = workArea();
    promptWin = new BrowserWindow({
      width: 340, height: 170,
      x: a.x + a.width - 348, y: a.y + a.height - 178,
      frame: false, transparent: true, resizable: false, skipTaskbar: true, alwaysOnTop: true,
      backgroundColor: '#00000000', show: false,
      webPreferences: { preload: path.join(__dirname, 'preload-prompt.js'), spellcheck: false },
    });
    let answered = false;
    const done = (value) => {
      if (answered) return;
      answered = true;
      ipcMain.removeListener('prompt:answer', onAnswer);
      if (promptWin) { promptWin.destroy(); promptWin = null; }
      resolve(value);
    };
    const onAnswer = (e, value) => { if (promptWin && e.sender === promptWin.webContents) done(value); };
    ipcMain.on('prompt:answer', onAnswer);
    promptWin.on('blur', () => done(null));
    promptWin.loadFile(path.join(__dirname, 'prompt.html'));
    promptWin.webContents.once('did-finish-load', () => {
      promptWin.webContents.send('prompt:ask', opts);
      promptWin.show();
      promptWin.focus();
    });
  });
}

async function askSize() {
  const value = await askText({
    label: 'Eigene Größe in Prozent',
    hint: `Von 10 bis ${MAX_SIZE * 100}; in 10er-Schritten (10, 20, 30 …). Tipp: Strg + Mausrad auf der Figur.`,
    value: String(Math.round(settings.groesse * 100)),
  });
  const pct = parseFloat(String(value || '').replace(',', '.').replace('%', ''));
  if (Number.isFinite(pct)) setSize(pct / 100);
}

async function askToken() {
  const value = await askText({
    label: 'Update-Schlüssel (GitHub)',
    hint: 'Beginnt mit github_pat_. Wird verschlüsselt gespeichert und bleibt auch nach Updates.',
    value: getToken(),
    password: true,
  });
  if (value === null) return;
  setToken(value.trim());
  buildMenu();
  updater.check();
}

async function askBirthday() {
  const value = await askText({
    label: 'Dein Geburtstag',
    hint: 'Tag und Monat, zum Beispiel 17.03. Dann gibt es Partyhut und Konfetti.',
    value: settings.extras.geburtstagDatum,
  });
  if (value === null) return;
  const m = String(value).trim().match(/^(\d{1,2})\.(\d{1,2})\.?$/);
  if (!m || +m[1] < 1 || +m[1] > 31 || +m[2] < 1 || +m[2] > 12) return;
  settings.extras.geburtstag = true;
  setExtra('geburtstagDatum', `${m[1].padStart(2, '0')}.${m[2].padStart(2, '0')}.`);
}

async function askName(second = false) {
  const key = second ? 'name2' : 'name';
  const value = await askText({ label: second ? 'Name der zweiten Figur' : 'Name deiner Figur', hint: 'Leer lassen für den normalen Namen.', value: settings[key] || '' });
  if (value === null) return;
  settings[key] = value.trim().slice(0, 24);
  saveSettings();
  sendSettings();
  sendAll('command', { type: 'name' }); // Namensschild kurz zeigen
  buildMenu();
}

async function askPlace() {
  const value = await askText({
    label: 'Dein Ort für das Wetter',
    hint: 'Stadt oder Ort, zum Beispiel Berlin. Das Wetter kommt von Open-Meteo.',
    value: settings.extras.ort ? settings.extras.ort.name.split(',')[0] : '',
  });
  if (!value || !value.trim()) return;
  try {
    const place = await weatherApi.findPlace(value.trim());
    if (!place) { weatherProblem = `„${value.trim()}“ nicht gefunden`; buildMenu(); return; }
    settings.extras.ort = place;
    settings.extras.wetter = true;
    saveSettings();
    sendSettings();
    refreshWeather();
  } catch (err) {
    weatherProblem = 'Wetter gerade nicht erreichbar';
    log('wetter', err.message);
    buildMenu();
  }
}

// ---------- Erinnerungen: Timer und Wecker ----------
// Bei Ablauf klingelt die Figur (Glocke, hüpft) und Windows zeigt eine Meldung am Taskleisten-Symbol.
const timers = []; // { id, at, label, handle }
let timerSeq = 0;
const clock = (ms) => new Date(ms).toLocaleTimeString('de-DE', { hour: '2-digit', minute: '2-digit' });
const minutesText = (m) => (m === 1 ? '1 Minute' : `${fmt(m)} Minuten`);

function addTimer(at, label) {
  const id = ++timerSeq;
  // setTimeout kann höchstens ca. 24 Tage; Wecker liegen immer innerhalb von 24 Stunden
  const handle = setTimeout(() => fireTimer(id), Math.max(0, at - Date.now()));
  timers.push({ id, at, label, handle });
  timers.sort((a, b) => a.at - b.at);
  buildMenu();
}
function cancelTimer(id) {
  const i = timers.findIndex((tm) => tm.id === id);
  if (i < 0) return;
  clearTimeout(timers[i].handle);
  timers.splice(i, 1);
  buildMenu();
}
function fireTimer(id) {
  const tm = timers.find((x) => x.id === id);
  if (!tm) return;
  timers.splice(timers.indexOf(tm), 1);
  if (win) win.webContents.send('command', { type: 'alarm' });
  if (win2) win2.webContents.send('command', { type: 'alarm' });
  if (tray && process.platform === 'win32') tray.displayBalloon({ title: 'Claude Desktop Buddy', content: tm.label, iconType: 'info' });
  log('erinnerung', tm.label);
  buildMenu();
}
async function askMinutes() {
  const value = await askText({ label: 'Erinnerung in Minuten', hint: 'Zum Beispiel 25 für eine Lern- oder Arbeitsrunde.', value: '25' });
  const m = parseFloat(String(value || '').replace(',', '.'));
  if (Number.isFinite(m) && m > 0 && m <= 24 * 60) addTimer(Date.now() + m * 60000, `${minutesText(Math.round(m * 10) / 10)} sind um`);
}
async function askAlarm() {
  const value = await askText({ label: 'Wecker stellen (Uhrzeit)', hint: 'Zum Beispiel 7:30 oder 14 – klingelt beim nächsten Mal, wenn es so spät ist.', value: '' });
  const match = String(value || '').trim().match(/^(\d{1,2})(?:[:.](\d{2}))?$/);
  if (!match) return;
  const h = Number(match[1]);
  const m = Number(match[2] || 0);
  if (h > 23 || m > 59) return;
  const at = new Date();
  at.setHours(h, m, 0, 0);
  if (at <= new Date()) at.setDate(at.getDate() + 1);
  addTimer(at.getTime(), `Wecker: ${clock(at.getTime())}`);
}
function timerMenu() {
  return [
    ...[5, 10, 15, 30, 60].map((m) => ({ label: `In ${minutesText(m)}`, click: () => addTimer(Date.now() + m * 60000, `${minutesText(m)} sind um`) })),
    { label: 'Eigene Minuten …', click: askMinutes },
    { label: 'Wecker stellen …', click: askAlarm },
    ...(timers.length ? [
      { type: 'separator' },
      ...timers.map((tm) => ({ label: `${tm.label.replace(' sind um', '')} – klingelt um ${clock(tm.at)} (abbrechen)`, click: () => cancelTimer(tm.id) })),
    ] : []),
    { type: 'separator' },
    { label: 'Klingeln kurz zeigen', click: () => win && win.webContents.send('command', { type: 'alarm' }) },
  ];
}

// ---------- Fokus-Timer (Pomodoro): 25 Minuten Fokus, 5 Minuten Pause, nach 4 Runden 15 Minuten ----------
const FOKUS = { arbeit: 25, pause: 5, langePause: 15 };
let fokus = null; // { phase, until, runde, handle }
function fokusSend(event) {
  sendAll('command', fokus ? { type: 'fokus', phase: fokus.phase, until: fokus.until, runde: fokus.runde, event } : { type: 'fokus', phase: null, event });
}
function fokusPhase(phase, runde, event, until = 0) {
  if (fokus) clearTimeout(fokus.handle);
  const min = phase === 'arbeit' ? FOKUS.arbeit : runde % 4 === 0 ? FOKUS.langePause : FOKUS.pause;
  fokus = { phase, runde, until: until || Date.now() + min * 60000 };
  fokus.handle = setTimeout(fokusNext, Math.max(0, fokus.until - Date.now()));
  settings.fokus = { phase, runde, until: fokus.until };
  saveSettings();
  fokusSend(event);
  buildMenu();
}
// nach dem Start: laufenden Fokus weiterführen (abgelaufen, während die App zu war: einfach beenden)
function fokusRestore() {
  const f = settings.fokus;
  if (f && (f.phase === 'arbeit' || f.phase === 'pause') && f.until > Date.now()) fokusPhase(f.phase, Number(f.runde) || 1, 'restore', f.until);
  else if (f) { settings.fokus = null; saveSettings(); }
}
function fokusNext() {
  if (!fokus) return;
  const done = fokus.phase === 'arbeit';
  if (done) traitPoint('fleiss', 4);
  const balloon = done ? `Runde ${fokus.runde} geschafft – ${fokus.runde % 4 === 0 ? FOKUS.langePause : FOKUS.pause} Minuten Pause.` : 'Pause vorbei – weiter geht’s.';
  if (tray && process.platform === 'win32') tray.displayBalloon({ title: 'Fokus-Timer', content: balloon, iconType: 'info' });
  log('fokus', balloon);
  if (done) fokusPhase('pause', fokus.runde, 'done');
  else fokusPhase('arbeit', fokus.runde + 1, 'resume');
}
function fokusToggle() {
  if (fokus) { clearTimeout(fokus.handle); fokus = null; settings.fokus = null; saveSettings(); fokusSend('stop'); buildMenu(); return; }
  fokusPhase('arbeit', 1, 'start');
}
const fokusLabel = () => (fokus ? `${fokus.phase === 'arbeit' ? 'Fokus' : 'Pause'} bis ${clock(fokus.until)} · Runde ${fokus.runde}` : '');

// ---------- Menü am Taskleisten-Symbol (Links- und Rechtsklick, auch Rechtsklick auf die Figur) ----------
let updateStatus = { text: 'Noch nicht geprüft', ready: false, token: null };

function tokenWarning() {
  const t = updateStatus.token || {};
  if (t.problem === 'expired') return 'Update-Schlüssel abgelaufen – neu eingeben …';
  if (t.problem === 'noaccess') return 'Update-Schlüssel ohne Zugriff – neu eingeben …';
  if (t.problem === 'soon' && t.expiresAt) {
    return `Update-Schlüssel läuft am ${new Date(t.expiresAt).toLocaleDateString('de-DE')} ab – erneuern …`;
  }
  return null;
}

function extrasMenu() {
  const e = settings.extras;
  const check = (label, key) => ({ label, type: 'checkbox', checked: Boolean(e[key]), click: (item) => setExtra(key, item.checked) });
  let weatherLine = e.ort ? e.ort.name : 'Kein Ort eingetragen';
  let weatherMore = null;
  if (weather && e.wetter && e.ort) {
    weatherLine = `${e.ort.name.split(',')[0]}: ${Math.round(weather.temp)} °C, ${weatherApi.describe(weather)}`;
    const bits = [];
    if (typeof weather.feels === 'number') bits.push(`gefühlt ${Math.round(weather.feels)} °C`);
    if (typeof weather.prob === 'number') bits.push(`Regenrisiko ${weather.prob} %`);
    if (typeof weather.wind === 'number') bits.push(`Wind ${Math.round(weather.wind)} km/h`);
    weatherMore = bits.join(' · ');
  }
  if (weatherProblem) weatherLine = weatherProblem;
  return [
    check('Weihnachtsmütze im Dezember', 'weihnachten'),
    check('Partyhut an Silvester und Neujahr', 'silvester'),
    check('Saison-Teile (Lichterkette, Wunderkerze, Blumenkranz …)', 'saison'),
    check('Laterne am Abend', 'laterne'),
    check('Morgens Kaffee, abends Schlafmütze', 'outfits'),
    check('Hasenohren und Osterei an Ostern', 'ostern'),
    check('Kürbis und Fledermäuse an Halloween', 'halloween'),
    check('Schnee im Winter (Schneemann, Dez. bis Feb.)', 'winterschnee'),
    check('Geburtstag: Partyhut und Konfetti', 'geburtstag'),
    { label: e.geburtstagDatum ? `Geburtstag ändern … (${e.geburtstagDatum})` : 'Geburtstag eintragen …', click: askBirthday },
    { type: 'separator' },
    check('Wetter (Schirm, Sonnenbrille, Regen, Schnee)', 'wetter'),
    { label: weatherLine, enabled: false },
    ...(weatherMore ? [{ label: weatherMore, enabled: false }] : []),
    ...(weather && e.wetter ? [{ label: 'Wetter jetzt aktualisieren', click: refreshWeather }] : []),
    { label: e.ort ? 'Ort ändern …' : 'Ort eintragen …', click: askPlace },
    check('Wetter-Schild neben der Figur (mit Regenrisiko)', 'temperatur'),
    { type: 'separator' },
    { label: 'Extras kurz zeigen', click: () => sendAll('command', 'preview-extras') },
  ];
}

function buildMenu() {
  if (!tray) return;
  const pct = (v) => `${Math.round(v * 100)} %`;
  const isPreset = SIZE_PRESETS.some((v) => Math.abs(v - settings.groesse) < 0.001);
  const toggle = (label, key) => ({
    label, type: 'checkbox', checked: Boolean(settings[key]),
    click: (item) => { settings[key] = item.checked; saveSettings(); sendSettings(); buildMenu(); },
  });
  const setSmoke = (key, value) => { settings.rauchen = { ...settings.rauchen, [key]: value }; saveSettings(); sendSettings(); buildMenu(); };
  const smokeToggle = (label, key) => ({ label, type: 'checkbox', checked: settings.rauchen[key] !== false, click: (item) => setSmoke(key, item.checked) });
  const dnd = settings.nichtStoerenBis > Date.now();
  const warning = tokenWarning();

  const figureName = CHARACTERS[settings.figur] ? CHARACTERS[settings.figur].name : 'Claude Desktop Buddy';
  const name = settings.name ? `${settings.name} (${figureName.replace(/ \(.*\)$/, '')})` : figureName;
  tray.setToolTip(settings.name ? `${settings.name} · Claude Desktop Buddy` : 'Claude Desktop Buddy');
  const until = (ms) => new Date(ms).toLocaleTimeString('de-DE', { hour: '2-digit', minute: '2-digit' });

  // Aufgeräumt: oben das, was man oft braucht, darunter Aussehen / Verhalten / System in Untermenüs
  // Klein und aufgeräumt: alles Weitere steht im Einstellungsfenster
  tray.setContextMenu(Menu.buildFromTemplate([
    ...(warning ? [{ label: `⚠ ${warning}`, click: askToken }, { type: 'separator' }] : []),
    { label: settings.launeAn ? `${name} · ${moodWord(settings.laune)}` : name, enabled: false },
    { type: 'separator' },
    { label: 'Füttern', click: () => sendAll('command', { type: 'feed' }) },
    { label: ballOn ? 'Ball wegräumen' : 'Ball zum Spielen', click: () => win && win.webContents.send('command', { type: 'ball' }) },
    { label: fokus ? `${fokusLabel()} – beenden` : 'Fokus-Timer (25 Min.)', click: fokusToggle },
    {
      label: timers.length ? `Erinnerung (nächste um ${clock(timers[0].at)})` : 'Erinnerung / Wecker',
      submenu: timerMenu(),
    },
    {
      label: dnd ? `Nicht stören bis ${until(settings.nichtStoerenBis)} – aufheben` : 'Nicht stören (1 Stunde)',
      click: () => setDnd(dnd ? 0 : 60),
    },
    { type: 'separator' },
    { label: 'Tagesbilanz ansehen', click: () => openSettings('statistik') },
    { label: 'Einstellungen …', click: openSettings },
    ...(updateStatus.ready ? [{ label: 'Neue Version installieren', click: () => updater.installNow() }] : []),
    { type: 'separator' },
    { label: 'Beenden', click: () => app.quit() },
  ]));
  pushSettingsState();
}

function resetPet() {
  for (const w of pets()) { w.showInactive(); w.webContents.send('command', 'reset'); }
}

function openMenu() {
  if (!tray) return;
  buildMenu(); // frische Zahlen im Tippzähler
  tray.popUpContextMenu(undefined, screen.getCursorScreenPoint());
}

function buildTray() {
  const icon = nativeImage.createFromPath(path.join(__dirname, '..', 'assets', 'icon.png')).resize({ width: 16, height: 16 });
  tray = new Tray(icon);
  tray.setToolTip('Claude Desktop Buddy');
  // Linksklick: sofort das Einstellungsfenster (Start-Seite). Rechtsklick: kleines Menü.
  tray.on('click', () => openSettings('start'));
  tray.on('right-click', openMenu);
  buildMenu();
}

// ---------- Einstellungsfenster (im Windows-11-Stil, schwarz-weiß) ----------
let settingsWin = null;
function openSettings(page) {
  if (settingsWin && !settingsWin.isDestroyed()) {
    if (settingsWin.isMinimized()) settingsWin.restore();
    settingsWin.show(); settingsWin.focus();
    if (typeof page === 'string') settingsWin.webContents.send('cfg:goto', page);
    return;
  }
  settingsWin = new BrowserWindow({
    width: 900, height: 640, minWidth: 640, minHeight: 480,
    title: 'Claude Desktop Buddy – Einstellungen',
    icon: path.join(__dirname, '..', 'assets', 'icon.png'),
    autoHideMenuBar: true, show: false,
    backgroundColor: nativeTheme.shouldUseDarkColors ? '#202020' : '#f3f3f3',
    webPreferences: { preload: path.join(__dirname, 'preload-settings.js'), spellcheck: false },
  });
  settingsWin.setMenu(null);
  settingsWin.loadFile(path.join(__dirname, 'settings.html'));
  settingsWin.once('ready-to-show', () => {
    if (typeof page === 'string') settingsWin.webContents.send('cfg:goto', page);
    settingsWin.show();
  });
  settingsWin.on('closed', () => { settingsWin = null; });
}
// Was ist neu: einmal nach jedem Update auf der Startseite der Einstellungen
const CHANGELOG = [
  'Fenster-Parkour: klettert ab und zu auf deine Fenster, läuft auf den Kanten, springt von Fenster zu Fenster und sitzt mit baumelnden Beinen oben drauf; schiebst du ein Fenster schnell weg, fällt sie herunter',
  'Claude Code: tippt mit, solange Claude arbeitet, jubelt, wenn es fertig ist, und meldet sich, wenn Claude auf dich wartet; per Knopf „Genauer verbinden“ ganz sicher',
  'Klettert an Fensterseiten hoch, wenn ein Fenster zu hoch zum Springen ist',
  'Desktop voll: fegt ab und zu mit dem Besen und guckt vorwurfsvoll',
  'Zwei Figuren spielen zusammen: High-Five, Fangen, Snack teilen, kurzer Streit um einen Keks',
  'Persönlichkeit: wird mit der Zeit verspielt, gemütlich oder fleißig, je nachdem, wie du mit ihr umgehst (Statistik)',
  'Wiedersehensfreude nach dem Entsperren: je länger du weg warst, desto größer die Freude',
  'Saison-Teile: Lichterkette, Wunderkerze und Feuerwerk, Valentins-Herzen, Blumenkranz, Sonnenblume, Martinslaterne',
  'Abends eine Laterne mit warmem Licht; morgens Kaffee, ab 22 Uhr Schlafmütze',
  'Mit DesktopFlora: Schirm bei Regen und Hagel, duckt sich bei Hagel, guckt bei Nebel verwirrt',
  'Pendeln beim Ziehen wieder entfernt',
];
// Tagesbilanz als Balken: Minuten am PC und je Art (die größten zuerst)
function todayBars() {
  const z = settings.appZeit.tag === dayKey() ? settings.appZeit : { pc: 0, cats: {} };
  const cats = Object.entries(z.cats || {}).filter(([, sec]) => sec >= 60).sort((a, b) => b[1] - a[1])
    .map(([c, sec]) => ({ key: c, name: apps.NAMES[c] || c, min: Math.round(sec / 60), text: apps.fmtMin(sec / 60) }));
  return { min: Math.round((z.pc || 0) / 60), text: apps.fmtMin((z.pc || 0) / 60), cats };
}
let updateDone = ''; // „Update auf 1.67.0 hat geklappt“ – einmal nach dem ersten Start einer neuen Version
function settingsState() {
  const z = settings.zaehler;
  const owned = new Set(settings.sammlung);
  const e = settings.extras;
  return {
    figur: settings.figur, zweiteFigur: settings.zweiteFigur, name: settings.name, name2: settings.name2,
    groesse: settings.groesse, farbe: sorteOf(settings.figur, settings.farbe), farbe2: sorteOf(settings.zweiteFigur, settings.farbe2),
    neu: settings.gesehenVersion === app.getVersion() ? [] : CHANGELOG,
    slots: Object.fromEntries(Object.entries(SLOTS).map(([slot, key]) => [slot, settings[key] || null])),
    items: ITEMS.map((it) => ({ key: it[0], name: it[1], slot: it[2], golden: Boolean(it[3]), owned: owned.has(it[0]), gold: settings.goldTeile.includes(it[0]), goldOn: settings.goldTeile.includes(it[0]) && !settings.goldAus.includes(it[0]) })),
    neuestes: settings.sammlung[settings.sammlung.length - 1] || null, // zuletzt bekommenes Teil (fürs „Neu“ im Album)
    figures: ORDER.map((id) => ({ id, name: CHARACTERS[id].name })),
    colors: colorsFor(settings.figur).map(([key, label]) => ({ key, label })),
    colors2: colorsFor(settings.zweiteFigur).map(([key, label]) => ({ key, label })),
    toggles: Object.fromEntries(BOOL_KEYS.map((k) => [k, Boolean(settings[k])])),
    rauchen: settings.rauchen,
    lebhaft: settings.lebhaft || 'ruhig',
    energiesparen: settings.energiesparen, energy: ENERGY.map((l) => `${l.name} – ${l.info}`),
    autostart: app.getLoginItemSettings().openAtLogin,
    extras: { ...e, ort: e.ort ? e.ort.name : '' },
    weather: weather && e.wetter && e.ort ? `${Math.round(weather.temp)} °C, ${weatherApi.describe(weather)}` : (weatherProblem || ''),
    stats: {
      heute: z.tag === dayKey() ? z.heute : 0, gesamt: z.gesamt, rekord: z.rekord,
      zeit: formatDuration(settings.laufzeitMin),
      spiel: Object.entries(PLAY_STATS).map(([k, st]) => ({ label: st.label, n: settings.spielzeit[k] || 0 })),
    },
    version: app.getVersion(), update: updateStatus.text, updateReady: Boolean(updateStatus.ready), hasToken: Boolean(getToken()),
    updateChecked: updateStatus.checkedAt ? clock(updateStatus.checkedAt) : '', updateBusy: Boolean(updateStatus.busy), updateDone,
    fokus: fokus ? { phase: fokus.phase, bis: clock(fokus.until), runde: fokus.runde, until: fokus.until } : null,
    heute: todayBars(),
    charakter: charakterInfo(),
    ccHooks: hooksInstalled(), ccHookError,
    warning: tokenWarning() || '',
    mood: settings.launeAn ? `${moodWord(settings.laune)} (${Math.round(settings.laune)} %)` : '',
    ballOn,
    dndUntil: settings.nichtStoerenBis > Date.now() ? clock(settings.nichtStoerenBis) : '',
    timers: timers.map((tm) => ({ id: tm.id, at: clock(tm.at), label: tm.label.replace(' sind um', '') })),
    schnick: settings.schnick, schnickLast,
  };
}
function pushSettingsState() {
  if (settingsWin && !settingsWin.isDestroyed()) settingsWin.webContents.send('cfg:state', settingsState());
}
const BOOL_KEYS = ['fangen', 'laufen', 'schwerkraft', 'aufFenstern', 'fensterSpringen', 'tastatur', 'mikrofon', 'pausen', 'launeAn', 'imVollbild', 'appReaktionen', 'pcZeit', 'mausReaktionen', 'bilanzMeldung', 'symbole', 'autoRuhe', 'trinken', 'claudeCode', 'parkour', 'zusammenSpielen', 'aufraeumen'];
const EXTRA_BOOLS = ['weihnachten', 'silvester', 'saison', 'laterne', 'outfits', 'ostern', 'halloween', 'winterschnee', 'geburtstag', 'wetter', 'temperatur'];
async function setFromSettings(key, value) {
  if (key === 'figur') setFigur(String(value));
  else if (key === 'zweiteFigur') setSecondPet(value || null);
  else if (key === 'name' || key === 'name2') {
    settings[key] = String(value || '').trim().slice(0, 24);
    saveSettings(); sendSettings(); sendAll('command', { type: 'name' }); buildMenu();
  } else if (key === 'groesse') setSize(Number(value) || 1);
  else if (key === 'gesehenVersion') { settings.gesehenVersion = app.getVersion(); saveSettings(); }
  else if (key === 'farbe' || key === 'farbe2') { if (colorsFor(key === 'farbe2' ? settings.zweiteFigur : settings.figur).some(([k]) => k === value)) setColor(value, key === 'farbe2'); }
  else if (key.startsWith('slot:')) {
    const slot = key.slice(5);
    if (!SLOTS[slot]) return;
    if (value && (!itemOf(value) || itemOf(value)[2] !== slot || !settings.sammlung.includes(value))) return;
    setAccessory(SLOTS[slot], value || null);
  } else if (key === 'lebhaft') { if (['ruhig', 'normal', 'lebhaft'].includes(value)) { settings.lebhaft = value; saveSettings(); sendSettings(); } }
  else if (BOOL_KEYS.includes(key)) { settings[key] = Boolean(value); saveSettings(); sendSettings(); buildMenu(); if (key === 'claudeCode') applyClaudeCode(); }
  else if (key.startsWith('rauchen:')) {
    const k = key.slice(8);
    if (!['selbst', 'oft', 'abbrennen', 'effekt'].includes(k)) return;
    settings.rauchen = { ...settings.rauchen, [k]: value }; saveSettings(); sendSettings(); buildMenu();
  } else if (key === 'energiesparen') {
    const i = Number(value);
    if (!ENERGY[i]) return;
    settings.energiesparen = i; saveSettings(); sendSettings(); applyEnergyMode(); buildMenu();
  } else if (key === 'autostart') { app.setLoginItemSettings({ openAtLogin: Boolean(value) }); buildMenu(); }
  else if (key.startsWith('extra:')) { const k = key.slice(6); if (EXTRA_BOOLS.includes(k)) setExtra(k, Boolean(value)); }
  else if (key === 'geburtstagDatum') {
    const m = String(value || '').trim().match(/^(\d{1,2})\.(\d{1,2})\.?$/);
    if (!m || +m[1] < 1 || +m[1] > 31 || +m[2] < 1 || +m[2] > 12) return 'Bitte als Tag.Monat eingeben, z. B. 17.03.';
    settings.extras.geburtstag = true;
    setExtra('geburtstagDatum', `${m[1].padStart(2, '0')}.${m[2].padStart(2, '0')}.`);
  } else if (key === 'timer') {
    const m = parseFloat(String(value || '').replace(',', '.'));
    if (!Number.isFinite(m) || m <= 0 || m > 24 * 60) return 'Bitte Minuten zwischen 1 und 1440 eingeben.';
    addTimer(Date.now() + m * 60000, `${minutesText(Math.round(m * 10) / 10)} sind um`);
  } else if (key === 'alarm') {
    const match = String(value || '').trim().match(/^(\d{1,2})(?:[:.](\d{2}))?$/);
    if (!match || Number(match[1]) > 23 || Number(match[2] || 0) > 59) return 'Bitte eine Uhrzeit wie 7:30 eingeben.';
    const at = new Date();
    at.setHours(Number(match[1]), Number(match[2] || 0), 0, 0);
    if (at <= new Date()) at.setDate(at.getDate() + 1);
    addTimer(at.getTime(), `Wecker: ${clock(at.getTime())}`);
  } else if (key === 'timerCancel') cancelTimer(Number(value));
  else if (key === 'gold') {
    // Gold-Variante an/aus (nur für Teile, die man in Gold bekommen hat)
    const { item, on } = value || {};
    if (!settings.goldTeile.includes(item)) return null;
    settings.goldAus = settings.goldAus.filter((k) => k !== item);
    if (!on) settings.goldAus.push(item);
    saveSettings(); sendSettings();
  }
  else if (key === 'rps') {
    // Schere, Stein, Papier: die Figur wählt zufällig, das Ergebnis zeigt sie über dem Kopf
    const picks = ['schere', 'stein', 'papier'];
    if (!picks.includes(value)) return null;
    const pet = picks[Math.floor(Math.random() * 3)];
    const beats = { schere: 'papier', stein: 'schere', papier: 'stein' };
    const result = value === pet ? 'gleich' : beats[value] === pet ? 'you' : 'pet';
    settings.schnick[result === 'you' ? 'du' : result === 'pet' ? 'buddy' : 'gleich']++;
    saveSettings();
    const name = { schere: 'Schere', stein: 'Stein', papier: 'Papier' };
    schnickLast = `Du: ${name[value]} · ${settings.name || 'Buddy'}: ${name[pet]} – ${result === 'you' ? 'Du gewinnst!' : result === 'pet' ? 'Verloren!' : 'Unentschieden'}`;
    if (win) win.webContents.send('command', { type: 'rps', you: value, pet, result });
    if (result !== 'pet') changeMood(2);
  }
  else if (key === 'ort') {
    const q = String(value || '').trim();
    if (!q) return 'Bitte einen Ort eingeben.';
    try {
      const place = await weatherApi.findPlace(q);
      if (!place) return `„${q}“ nicht gefunden.`;
      settings.extras.ort = place; settings.extras.wetter = true; weatherProblem = '';
      saveSettings(); sendSettings(); refreshWeather(); buildMenu();
    } catch (err) { log('wetter', err.message); return 'Wetter gerade nicht erreichbar.'; }
  }
  return null;
}
let schnickLast = '';
// Fehlerbericht: Version, System, wichtige Einstellungen und das Ende des Fehler-Logs in die Zwischenablage
// (keine Schlüssel, keine Fenstertitel, kein Ort)
function copyReport() {
  let tail = '';
  try { tail = fs.readFileSync(logPath(), 'utf8').split('\n').slice(-80).join('\n'); } catch { tail = '(kein Log)'; }
  tail = tail.replace(/(Bearer |token[=: ]+)[A-Za-z0-9_\-.]+/gi, '$1***');
  const os = require('os');
  const text = [
    `Claude Desktop Buddy ${app.getVersion()} · Electron ${process.versions.electron} · ${process.platform} ${os.release()} · ${app.isPackaged ? 'installiert' : 'Entwicklung'}`,
    `Figur ${settings.figur} · Größe ${settings.groesse} · Energiesparen ${settings.energiesparen} · lebhaft ${settings.lebhaft} · Update: ${updateStatus.text}`,
    `Speicher ${Math.round(process.memoryUsage().rss / 1048576)} MB · läuft seit ${Math.round(process.uptime() / 60)} min`,
    '', '--- Fehler-Log (Ende) ---', tail,
  ].join('\n');
  clipboard.writeText(text);
  log('fehlerbericht kopiert');
}
function settingsAction(name) {
  // Claude Code genauer verbinden: zwei Hooks in den Claude-Code-Einstellungen ein- oder austragen
  if (name === 'cc-hooks-on' || name === 'cc-hooks-off') {
    try { setHooks(name === 'cc-hooks-on'); log('claude code hooks', name); } catch (err) { log('claude code hooks fehler', err.message); ccHookError = 'Die Claude-Code-Einstellungen ließen sich nicht lesen. Nichts geändert.'; }
    pushSettingsState();
    ccHookError = '';
  }
  if (name === 'hoop' && win) win.webContents.send('command', { type: 'hoop' });
  if (name === 'feed') sendAll('command', { type: 'feed' });
  if (name === 'ball' && win) win.webContents.send('command', { type: 'ball' });
  if (name === 'dnd') setDnd(settings.nichtStoerenBis > Date.now() ? 0 : 60);
  if (name === 'ring' && win) win.webContents.send('command', { type: 'alarm' });
  if (name === 'quit') app.quit();
  if (name === 'update-check') updater.check();
  if (name === 'update-install') updater.installNow();
  if (name === 'token') askToken();
  if (name === 'reset') resetPet();
  if (name === 'log') { log('log geöffnet'); shell.openPath(logPath()); }
  if (name === 'preview-extras') sendAll('command', 'preview-extras');
  if (name === 'weather') refreshWeather();
  if (name === 'recap') showRecap();
  if (name === 'fokus') fokusToggle();
  if (name === 'report') copyReport();
}
function setupSettingsIpc() {
  const fromSettings = (e) => settingsWin && !settingsWin.isDestroyed() && e.sender === settingsWin.webContents;
  ipcMain.handle('cfg:get', (e) => (fromSettings(e) ? settingsState() : null));
  ipcMain.handle('cfg:set', async (e, key, value) => {
    if (!fromSettings(e) || typeof key !== 'string') return { error: null, state: null };
    const error = await setFromSettings(key, value);
    return { error, state: settingsState() };
  });
  ipcMain.on('cfg:action', (e, name) => { if (fromSettings(e)) settingsAction(String(name)); });
}

// ---------- Start ----------
if (!app.requestSingleInstanceLock()) {
  app.quit();
} else {
  app.on('second-instance', openMenu);
  app.whenReady().then(() => {
    loadSettings();
    trimLog();
    migrateAccessories();
    markOldBadges();
    decayMood();
    setInterval(decayMood, 10 * 60 * 1000);
    moveOldAutostart();
    // Mikrofon nur für die eigene Figur freigeben (nur messen, nie speichern)
    session.defaultSession.setPermissionRequestHandler((_wc, perm, cb) => cb(perm === 'media'));
    session.defaultSession.setPermissionCheckHandler((_wc, perm) => perm === 'media');
    createWindow();
    applySecondPet();
    watchDisplays();
    watchDownloads();
    watchDesktop();
    buildTray();
    startWatchers();
    win.webContents.once('did-finish-load', applyEnergyMode);
    refreshWeather();
    powerMonitor.on('on-battery', sendPower);
    // Begrüßung: nach dem Entsperren / Aufwachen und morgens beim Start
    // Wiedersehensfreude: wie lange der PC gesperrt war oder schlief, entscheidet, wie groß die Freude ist
    let awaySince = 0;
    const welcome = () => { const away = awaySince ? Date.now() - awaySince : 0; awaySince = 0; sendAll('command', { type: 'welcome', away }); };
    powerMonitor.on('lock-screen', () => { if (!awaySince) awaySince = Date.now(); });
    powerMonitor.on('suspend', () => { if (!awaySince) awaySince = Date.now(); });
    powerMonitor.on('unlock-screen', welcome);
    powerMonitor.on('resume', () => setTimeout(() => { if (awaySince) welcome(); }, 3000));
    if (new Date().getHours() >= 5 && new Date().getHours() < 11) setTimeout(() => sendAll('command', 'greet'), 4000);
    powerMonitor.on('on-ac', sendPower);
    updater = setupUpdater({
      getToken,
      log,
      onStatus: (st) => { updateStatus = st; buildMenu(); },
    });
    // nach einem Update einmal zeigen, dass es geklappt hat
    if (settings.letzteVersion && settings.letzteVersion !== app.getVersion()) updateDone = `Update von ${settings.letzteVersion} auf ${app.getVersion()} hat geklappt ✓`;
    if (settings.letzteVersion !== app.getVersion()) { settings.letzteVersion = app.getVersion(); saveSettings(); }
    fokusRestore();
    log('start', `version ${app.getVersion()}`, `electron ${process.versions.electron}`, process.platform, require('os').release());

    // Selbsttest: DUCK_SELFTEST=<datei.png> speichert nach 3 s ein Bild des Fensters und beendet
    if (process.env.DUCK_SELFTEST_DARK) nativeTheme.themeSource = 'dark'; // Selbsttest im dunklen Modus
    if (process.env.DUCK_SELFTEST) {
      setTimeout(async () => {
        const img = await win.webContents.capturePage();
        fs.writeFileSync(process.env.DUCK_SELFTEST, img.toPNG());
        if (win2) {
          fs.writeFileSync(process.env.DUCK_SELFTEST.replace(/\.png$/, '-2.png'), (await win2.webContents.capturePage()).toPNG());
          log('selbsttest zweite Figur', JSON.stringify(win2.getBounds()));
        }
        const mb = app.getAppMetrics().reduce((sum, m) => sum + m.memory.workingSetSize, 0) / 1024;
        log('selbsttest', JSON.stringify(win.getBounds()), `speicher ${mb.toFixed(0)} MB`, `prozesse ${app.getAppMetrics().length}`);
        if (process.env.DUCK_SELFTEST_SETTINGS) {
          // zusätzlich: jede Seite des Einstellungsfensters als Bild
          openSettings();
          await new Promise((r) => setTimeout(r, 1500));
          for (const name of ['start', 'figur', 'aussehen', 'verhalten', 'rauchen', 'extras', 'statistik', 'system']) {
            await settingsWin.webContents.executeJavaScript(`document.querySelector('[data-page=${name}]').click()`);
            await new Promise((r) => setTimeout(r, 300));
            fs.writeFileSync(path.join(process.env.DUCK_SELFTEST_SETTINGS, `${name}.png`), (await settingsWin.webContents.capturePage()).toPNG());
          }
        }
        app.quit();
      }, 3000);
    }
  });

  ipcMain.handle('get-settings', () => petSettings());
  setupSettingsIpc();
  ipcMain.on('get-area', (e) => { e.returnValue = areaOf(BrowserWindow.fromWebContents(e.sender)); });
  ipcMain.on('get-config', (e) => {
    const second = isSecond(e.sender);
    e.returnValue = settings
      ? {
        figur: second ? settings.zweiteFigur : settings.figur,
        homeX: second ? settings.home2X : settings.homeX,
        homeBottom: second ? null : settings.homeBottom,
        farbe: second ? settings.farbe2 : settings.farbe,
        schwerkraft: settings.schwerkraft,
        size: settings.groesse, energiesparen: settings.energiesparen, extras: petSettings().extras,
        second,
        // Ausflug: Nachbar-Bildschirme, ob sie gerade drüben ist und von welcher Seite sie hereinläuft
        neighbors: second ? [] : Object.keys(neighborDisplays()),
        visiting: !second && Boolean(visit),
        enter: second ? null : enterSide,
      }
      : {};
  });
  // zwei Figuren: Position und Zustand an die jeweils andere weitergeben
  ipcMain.on('pet-state', (e, state) => {
    const other = isSecond(e.sender) ? win : win2;
    if (other && !other.isDestroyed()) other.webContents.send('friend', state);
  });
  // zusammen spielen: Plan der einen Figur an die andere weitergeben
  ipcMain.on('pet-event', (e, ev) => {
    const other = isSecond(e.sender) ? win : win2;
    if (other && !other.isDestroyed() && ev && typeof ev === 'object') other.webContents.send('friend-event', ev);
  });
  ipcMain.on('stat', (_e, key) => countStat(String(key)));
  ipcMain.on('gift-open', (e) => { if (!isSecond(e.sender)) openGift(e.sender); });
  ipcMain.on('ball-state', (_e, on) => { ballOn = Boolean(on); buildMenu(); });
  ipcMain.on('mood', (_e, delta) => { if (typeof delta === 'number' && Number.isFinite(delta)) changeMood(Math.max(-20, Math.min(20, delta))); });
  // Ballspiel: Fenster wird zum breiten Streifen, danach wieder klein
  ipcMain.on('wide', (e, on) => {
    const w = BrowserWindow.fromWebContents(e.sender);
    if (!w) return;
    if (on) wideWindows.add(w); else wideWindows.delete(w);
    const a = workArea();
    const size = windowSize(w);
    const b = w.getBounds();
    w.setBounds(on ? { x: a.x, y: a.y + a.height - size.height, ...size } : { x: b.x + Math.round((b.width - size.width) / 2), y: b.y + b.height - size.height, ...size });
  });
  // „Auf Fenster setzen“: Kante suchen, dann regelmäßig nachsehen, wo das Fenster ist
  // box: Figur im Arbeitsbereich (DIP) → Fensterrand in der Nähe (physische Pixel)
  const findEdge = (box) => {
    const win32 = loadWin32();
    if (!win32 || !box) return { seen: ['Windows-Funktionen nicht geladen'] };
    const a = workArea();
    const dip = { x: Math.round(box.x + a.x), y: Math.round(box.y + a.y), width: Math.round(box.width), height: Math.round(box.height) };
    const p = screen.dipToScreenRect(null, dip);
    const k = screen.getDisplayNearestPoint({ x: dip.x, y: dip.y }).scaleFactor;
    try {
      return { ...win32.edgeNear(p, k), at: p };
    } catch (err) {
      return { seen: [`Fehler: ${err.message}`], at: p };
    }
  };
  // beim Ziehen: nur nachsehen, ob gerade ein Rand unter der Figur ist (sie hört dann auf zu zappeln)
  ipcMain.handle('perch-probe', (e, box) => {
    if (!settings.aufFenstern || visiting(e.sender)) return null;
    const hit = findEdge(box);
    return hit.hwnd ? hit.side : null;
  });
  // Wichtig: Bei sendSync zählt nur die erste Zuweisung an e.returnValue (sie geht sofort raus).
  // Darum wird das Ergebnis erst fertig berechnet und dann genau einmal zurückgegeben.
  const answer = (e, what, fn) => {
    let value = null;
    try { value = fn(); } catch (err) { log('fenster fehler', what, err.message); }
    e.returnValue = value === undefined ? null : value;
  };
  ipcMain.on('perch-find', (e, box) => answer(e, 'setzen', () => {
    if (!settings.aufFenstern || visiting(e.sender)) return null;
    const hit = findEdge(box);
    if (!hit.hwnd) {
      const at = hit.at ? `${hit.at.x},${hit.at.y} ${hit.at.width}x${hit.at.height}` : '?';
      log('fenster', `kein Rahmen bei ${at}`, hit.seen.join(' | ') || 'keine passenden Fenster gefunden');
      return null;
    }
    log('fenster', `${hit.side}:`, hit.seen[hit.seen.length - 1] || '');
    perch = { hwnd: hit.hwnd, key: '' };
    const result = { side: hit.side, rect: perchRect(hit.rect) };
    startPerchWatch();
    return result;
  }));
  ipcMain.on('renderer-log', (_e, text) => log('figur', String(text).slice(0, 300)));
  ipcMain.on('perch-release', () => { perch = null; });
  // „Springt auf das aktive Fenster“: Oberkante des Vordergrund-Fensters, wenn sie frei sichtbar ist
  ipcMain.on('perch-foreground', (e) => answer(e, 'springen', () => {
    const win32 = loadWin32();
    if (!win32 || !settings.fensterSpringen || visiting(e.sender)) return null;
    const fg = win32.foreground();
    if (!fg || fg.maximized || /Claude (Desktop )?Buddy/.test(fg.title) || IGNORED_WINDOW_CLASSES.has(fg.cls)) return null;
    const a = workArea();
    const pa = screen.dipToScreenPoint({ x: a.x, y: a.y });
    // Mitte der Oberkante muss frei sein (nicht von einem anderen Fenster verdeckt)
    const hit = win32.windowEdgeAt(Math.round(fg.x + fg.width / 2), fg.y + 4, 8, 8);
    if (!hit.hwnd || win32.address(hit.hwnd) !== fg.hwnd) return null;
    if (hit.rect.top < pa.y + 20) return null; // Kante zu weit oben: kein Platz zum Sitzen
    perch = { hwnd: hit.hwnd, key: '' };
    const result = perchRect(hit.rect);
    startPerchWatch();
    log('fenster', 'springt auf', fg.cls, `"${fg.title.slice(0, 30)}"`);
    return result;
  }));

  // Fenster-Parkour: sichtbare Oberkanten (DIP, relativ zum Arbeitsbereich) und auf eines davon „umsteigen“
  let platformHwnds = new Map();
  ipcMain.on('platforms', (e) => answer(e, 'parkour', () => {
    const win32 = loadWin32();
    if (!win32 || settings.parkour === false || visiting(e.sender) || isSecond(e.sender)) return null;
    const a = workArea();
    const pa = screen.dipToScreenPoint({ x: a.x, y: a.y });
    const list = win32.topEdges(pa.y + 30);
    platformHwnds = new Map(list.map((p) => [p.id, p.hwnd]));
    return list.map((p) => {
      const rect = perchRect(p.rect);
      const k = rect.width / Math.max(1, p.rect.right - p.rect.left); // physische Pixel → DIP
      return { id: p.id, ...rect, segs: p.segs.map(([x0, x1]) => [rect.left + (x0 - p.rect.left) * k, rect.left + (x1 - p.rect.left) * k]) };
    });
  }));
  ipcMain.on('perch-adopt', (e, id) => answer(e, 'parkour', () => {
    const hwnd = platformHwnds.get(String(id));
    if (!hwnd || visiting(e.sender) || isSecond(e.sender)) return false;
    perch = { hwnd, key: '' };
    startPerchWatch();
    return true;
  }));
  ipcMain.on('set-home', (e, x, bottom) => {
    if (typeof x !== 'number' || !Number.isFinite(x) || visiting(e.sender)) return;
    if (isSecond(e.sender)) { settings.home2X = x; saveSettings(); return; }
    settings.homeX = x;
    settings.homeBottom = typeof bottom === 'number' && Number.isFinite(bottom) ? bottom : null;
    saveSettings();
  });
  // Strg + Mausrad: Größe kommt von der Figur, kurz sammeln und dann speichern
  let sizeTimer = null;
  ipcMain.on('save-size', (_e, size) => {
    if (typeof size !== 'number' || !Number.isFinite(size)) return;
    settings.groesse = Math.round(Math.min(MAX_SIZE, Math.max(MIN_SIZE, size)) * 100) / 100;
    fitPetWindow();
    sendSettings(); // auch die andere Figur passt ihre Größe an
    clearTimeout(sizeTimer);
    sizeTimer = setTimeout(() => { saveSettings(); buildMenu(); }, 400);
  });
  ipcMain.on('open-menu', () => openSettings('start')); // Rechtsklick auf die Figur
  // Ausflug: 'left' / 'right' = hinüber auf den Nachbar-Bildschirm, 'home' = zurück
  ipcMain.on('visit', (e, side) => {
    if (!win || win.isDestroyed() || e.sender !== win.webContents) return;
    if (side === 'home') {
      if (!visit) return;
      enterSide = visit.from === 'left' ? 'right' : 'left'; visit = null; // drüben links hinaus = daheim von rechts herein
    } else {
      const d = neighborDisplays()[side];
      if (!d || visit) return;
      visit = { id: d.id, from: side === 'right' ? 'left' : 'right' };
      enterSide = visit.from;
      log('ausflug', side);
    }
    perch = null; clearTimeout(perchTimer);
    win.webContents.once('did-finish-load', () => { enterSide = null; });
    win.reload();
  });
  ipcMain.on('move-window', (e, x, y) => {
    const w = BrowserWindow.fromWebContents(e.sender);
    if (!w) return;
    const a = areaOf(w);
    w.setBounds({ x: Math.round(a.x + x), y: Math.round(a.y + y), ...windowSize(w) });
  });
  // DesktopFlora meldet in %LOCALAPPDATA%\\DesktopFlora\\figures.json, was fällt und was auf jeder Figur liegt
  // (nach Fenster-Handle). Alle 1,5 s lesen und der jeweiligen Figur schicken: Schnee abschütteln, Blätter fangen.
  if (process.platform === 'win32' && process.env.LOCALAPPDATA) {
    const floraFile = path.join(process.env.LOCALAPPDATA, 'DesktopFlora', 'figures.json');
    let floraSeen = 0;
    setInterval(() => {
      fs.readFile(floraFile, 'utf8', (err, text) => {
        if (err) return;
        let data;
        try { data = JSON.parse(text); } catch { return; }
        if (!data || !(Date.now() - Number(data.at) < 5000) || data.at === floraSeen) return; // alt oder schon gesehen
        floraSeen = data.at;
        for (const w of pets()) {
          if (!w || w.isDestroyed()) continue;
          let id = '';
          try { const h = w.getNativeWindowHandle(); id = (h.length >= 8 ? h.readBigUInt64LE(0) : BigInt(h.readUInt32LE(0))).toString(); } catch { continue; }
          const mine = (data.windows && data.windows[id]) || { snow: 0, leaves: 0 };
          w.webContents.send('command', { type: 'flora', weather: data.weather, snow: Number(mine.snow) || 0, leaves: Number(mine.leaves) || 0 });
        }
      });
    }, 1500);
  }
  // Für DesktopFlora (Schnee-App): der sichtbare Umriss der Figur steht im Fenstertitel,
  // „[flora-surface x,y,w,h]“ in DIP relativ zum Fenster, oder „[flora-surface none]“. So liegt Schnee nur auf der Figur.
  ipcMain.on('surface', (e, r) => {
    const w = BrowserWindow.fromWebContents(e.sender);
    if (!w || w.isDestroyed()) return;
    const ok = Array.isArray(r) && r.length === 4 && r.every((v) => Number.isFinite(v) && Math.abs(v) < 1e5);
    w.setTitle(`Claude Desktop Buddy [flora-surface ${ok ? r.map(Math.round).join(',') : 'none'}]`);
  });
  ipcMain.on('ignore-mouse', (e, ignore) => {
    const w = BrowserWindow.fromWebContents(e.sender);
    if (w) w.setIgnoreMouseEvents(ignore, { forward: true });
  });

  process.on('uncaughtException', (err) => log('main fehler', err.stack || err.message));
  app.on('before-quit', () => {
    if (stopWatcher) stopWatcher();
    if (settings) saveSettings(); // Tippzähler sichern
  });
  app.on('window-all-closed', () => app.quit());
}
