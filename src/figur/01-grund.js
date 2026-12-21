// Figur, Teil 1 von 11: Grundlagen: Einstellungen, Zustand der Figur, Figur und Farben laden, Größe, Animationen.
// Alle Teile laufen als normale Skripte nacheinander im selben Fenster (gemeinsame Variablen), Reihenfolge siehe index.html.
/* global DuckSprites */
const { KEYBOARD, WING, HEART } = DuckSprites;
const bridge = window.duckApp || null; // fehlt, wenn die Seite im Browser getestet wird
// In der App ist das Fenster nur so groß wie die Figur und wandert mit ihr mit.
// Gerechnet wird in Bildschirm-Koordinaten (Arbeitsbereich), gezeichnet relativ zum Fenster.
const AREA = bridge && bridge.area;
const FOLLOW = Boolean(AREA);

const GRAVITY = 2200;
const TYPING_HOLD = 1200;               // so lange tippt die Figur nach dem letzten Tastendruck weiter
// Müde und Schlaf nur nach längerer Pause (abends/nachts etwas früher)
const TIRED_AFTER = { day: 6 * 60 * 1000, late: 4 * 60 * 1000 };
const SLEEP_AFTER = { day: 12 * 60 * 1000, late: 7 * 60 * 1000 };
const MIN_SIZE = 0.1;
const MAX_SIZE = 3;
// Abstand zum unteren Rand (z. B. für eine Fake-Taskleiste in der Vorschau)
const GROUND_OFFSET = (window.duckConfig && window.duckConfig.groundOffset) || 0;

const canvas = document.getElementById('c');
const ctx = canvas.getContext('2d');

// Einstellungen aus der App (oder der Vorschau-Seite)
const CONFIG = (bridge && bridge.config) || window.duckConfig || {};
let SIZE = CONFIG.size || 1;
let onBattery = false;
// Schwerkraft aus: die Figur bleibt dort, wo sie abgesetzt wurde (gemerkt wird die Fußhöhe)
let gravity = CONFIG.schwerkraft !== false;
let restBottom = !gravity && typeof CONFIG.homeBottom === 'number' ? CONFIG.homeBottom : null;
// Energiesparmodus: 0 aus, 1 leicht, 2 mittel, 3 hart (alte Einstellung true = mittel)
const energyLevel = (v) => (v === true ? 2 : Number(v) || 0);
let energy = energyLevel(CONFIG.energiesparen);
const hardSave = () => energy >= 3;
let dndUntil = 0;                 // „Nicht stören“: schläft und reagiert auf nichts
let claudeSince = -Infinity;      // wann Claude nach vorne kam (Nachdenk-Punkte nur kurz)
let claudeActive = false;         // Claude-Fenster ist vorne: Mini-Claude denkt mit
let weather = null;               // { code, temp, isDay } von Open-Meteo
let extras = CONFIG.extras || {};
let previewExtrasUntil = 0;       // „Extras kurz zeigen“ im Menü
let sitOnWindows = Boolean(CONFIG.aufFenstern); // „Auf Fenster setzen“ ist an
let perch = null;                 // Fenster, an dem die Figur sitzt/hängt: { side, left, top, width, height, dy }
let walking = Boolean(CONFIG.laufen);         // „Läuft herum“
let windowJumps = Boolean(CONFIG.fensterSpringen); // „Springt auf das aktive Fenster“
let jumpTarget = null;            // Fenster, auf das sie gerade springt
let parkourOn = false;            // Fenster-Parkour (kommt mit den Einstellungen)
let trait = { spiel: 0, kuschel: 0, fleiss: 0, strength: 0, top: null }; // Persönlichkeit (Hauptprogramm zählt mit)
let homeX = null;                 // Stammplatz an der Taskleiste (x)
const SECOND = Boolean(CONFIG.second); // dies ist die zweite Figur
let twoPets = false;              // es laufen zwei Figuren
let pauses = true;                // Pausen-Erinnerung
let moodOn = true;                // Laune an
let moodValue = 70;               // Laune 0 … 100 (kommt aus dem Hauptprogramm)
let accessory = null;             // getragenes Zubehör: Kopf
let effectItem = null;            // Effekt (Flügel, Umhang, Aura …)
let mouthItem = null;             // Mund: Zigarette, Zigarre, Pfeife, Vape, Tröte … (Klick benutzt es)
let smokeCfg = { self: true, rate: 1, burn: true, high: true }; // Menü „Rauchen“
let handItem = null;               // Hand: Geldbeutel
let halsItem = null;               // Hals: Schal, Fliege, Kette
let catchGame = false;             // Fangen spielen (Einstellung)
let buddyItem = null;             // Begleiter: Kissen, Skateboard, Teddy
let giftReady = false;            // heutiges Geschenk liegt bereit
let giftGold = false;             // heute ist es ein seltenes goldenes Päckchen
let petName = '';                 // eigener Name der Figur
let nameUntil = 0;                // Namensschild kurz zeigen
let glowUntil = 0;                // Lichtschein hinter der Figur (Abzeichen, goldenes Geschenk)

const frameCache = new Map(); // fertig gemalte Posen der aktuellen Figur

// ---------- Farbvarianten: Farbton der Figur ändern (Augen, Mund und Bäckchen bleiben) ----------
// Farbvarianten: gemeinsamer Teil in sprites.js
const { recolor } = DuckSprites;



// Dosen-Kippeln statt Armbewegung (Winkel in Bogenmaß, 0 = gerade)
const CAN_SWAY = { wave: [0.10, 260], waveL: [0.10, 260], cheer: [0.14, 150], dance: [0.16, 200], bounce: [0.08, 180], greet: [0.10, 240], celebrate: [0.14, 150] };
function canTilt(t) {
  if (!CHAR.fizzy || PM === 1 || duck.dragging || !duck.onGround) return 0;
  const sway = duck.action && acting(t) && CAN_SWAY[duck.action];
  if (sway) return Math.sin(t / sway[1] * Math.PI) * sway[0];
  if (duck.pressedUntil > t) return (duck.wingDown ? 1 : -1) * 0.025; // beim Tippen leicht hin und her
  return 0;
}
// Größen wie 110 % oder 130 %: erst ganzzahlig hart vergrößern, dann weich auf die Zielgröße.
// So sind alle Pixel gleich breit (sonst sind manche doppelt so breit wie andere).
const sharp = { canvas: null, ctx: null, at: 0, scale: 0 };
function sharpSprite(scale) {
  // spart Rechenzeit: höchstens alle 40 ms neu (Bewegung über den Bildschirm bleibt flüssig, nur das Bild selbst wird seltener neu gerechnet)
  const now = performance.now();
  if (sharp.canvas && sharp.scale === scale && now - sharp.at < 40) return sharp.canvas;
  sharp.at = now; sharp.scale = scale;
  const n = Math.ceil(scale);
  const tw = spriteCanvas.width * n, th = spriteCanvas.height * n;
  if (!sharp.canvas) { sharp.canvas = document.createElement('canvas'); sharp.ctx = sharp.canvas.getContext('2d'); }
  if (sharp.canvas.width !== tw || sharp.canvas.height !== th) { sharp.canvas.width = tw; sharp.canvas.height = th; }
  sharp.ctx.imageSmoothingEnabled = false;
  sharp.ctx.clearRect(0, 0, tw, th);
  sharp.ctx.drawImage(spriteCanvas, 0, 0, tw, th);
  return sharp.canvas;
}
// Fein gezeichnete Figuren klein: erst sauber verkleinern, dann wieder auf klare Pixel und die eigenen Farben bringen
// (sonst wirkt z. B. die Dose bei 60 % verwaschen, während Mini-Claude mit groben Pixeln scharf bleibt)
const crisp = { canvas: null, ctx: null, colors: [], cache: new Map(), at: 0, scale: 0 };
function crispColors() {
  const seen = new Set();
  const add = (c) => { if (typeof c === 'string' && /^#[0-9a-f]{6}$/i.test(c)) seen.add(c.toLowerCase()); };
  Object.values(PALETTE).forEach(add);
  Object.values(PROP_PALETTE || {}).forEach(add);
  for (const pal of Object.values(CHAR.propPals || {})) Object.values(pal).forEach(add);
  crisp.at = 0;
  crisp.colors = [...seen].map((c) => [parseInt(c.slice(1, 3), 16), parseInt(c.slice(3, 5), 16), parseInt(c.slice(5, 7), 16)]);
  crisp.cache.clear();
}
function nearestColor(r, g, b) {
  const key = (r << 16) | (g << 8) | b;
  let hit = crisp.cache.get(key);
  if (hit) return hit;
  let best = null, bd = Infinity;
  for (const c of crisp.colors) {
    // Helligkeit zählt mehr als Farbton, damit Schrift und Kanten erhalten bleiben
    const dr = r - c[0], dg = g - c[1], db = b - c[2];
    const d = dr * dr * 0.3 + dg * dg * 0.59 + db * db * 0.11 + Math.abs((r + g + b) - (c[0] + c[1] + c[2])) * 6;
    if (d < bd) { bd = d; best = c; }
  }
  if (crisp.cache.size > 20000) crisp.cache.clear();
  crisp.cache.set(key, best);
  return best;
}
function crispSprite(scale) {
  // spart Rechenzeit: das scharf gerechnete Bild höchstens alle 40 ms neu (25 Bilder/s reichen bei kleiner Größe)
  const t = performance.now();
  if (crisp.canvas && crisp.scale === scale && t - crisp.at < 40) return crisp.canvas;
  crisp.at = t; crisp.scale = scale;
  const tw = Math.max(1, Math.round(spriteCanvas.width * scale));
  const th = Math.max(1, Math.round(spriteCanvas.height * scale));
  if (!crisp.canvas) { crisp.canvas = document.createElement('canvas'); crisp.ctx = crisp.canvas.getContext('2d', { willReadFrequently: true }); }
  if (crisp.canvas.width !== tw || crisp.canvas.height !== th) { crisp.canvas.width = tw; crisp.canvas.height = th; }
  const c = crisp.ctx;
  c.clearRect(0, 0, tw, th);
  c.imageSmoothingEnabled = true;
  c.imageSmoothingQuality = 'high';
  c.drawImage(spriteCanvas, 0, 0, tw, th);
  const img = c.getImageData(0, 0, tw, th);
  const d = img.data;
  for (let i = 0; i < d.length; i += 4) {
    const a = d[i + 3];
    if (a < 110) { d[i + 3] = 0; continue; }
    // halbdurchsichtige Effekte (Tropfen, Glanz) behalten ihre Durchsicht, alles andere wird deckend
    const [r, g, b] = nearestColor(d[i], d[i + 1], d[i + 2]);
    d[i] = r; d[i + 1] = g; d[i + 2] = b; d[i + 3] = a > 200 ? 255 : a;
  }
  c.putImageData(img, 0, 0);
  return crisp.canvas;
}
// Aktuelle Figur und davon abhängige Werte
let CHAR, PALETTE, FRAMES, EYE, ANCHORS, WIDTH, HEIGHT, SCALE, DW, DH;
const PROP_PAL_OF = new Map(); // Bild-Zeilen eines Teils → seine eigene Farbtabelle
const scarfCache = new Map(); // Schal je Figur auf Körperbreite
const PROP_ROWS = new WeakSet(); // alle Zubehör-Bilder (bekommen Licht und Schatten)
// Zubehör (Zigarette, Hut, Essen, Begleiter …) soll auf dem Bildschirm bei jeder Figur gleich groß sein.
// Fein aufgelöste Figuren (z. B. die Dosen, 1 Pixel = 1 Bildpunkt) bekommen das Zubehör deshalb hochgerechnet:
// PM = wie viele Figur-Pixel ein Zubehör-Pixel breit ist (Mini-Claude: scale 3 → PM 1; Dose: scale 1 → PM 3).
let PM = 1;
let PROP_PALETTE = null;
let PAD = 16; // Rand ums Figurbild (wächst mit PM)
const upCache = new WeakMap();
// feste kleine Teile (Dampf, Leuchte …) nur einmal anlegen, damit upscale() sie wiederfindet
const LIT = new Map();
const lit = (rows) => { const k = rows.join('|'); let v = LIT.get(k); if (!v) { v = rows; LIT.set(k, v); } return v; };
function upscale(rows) {
  if (PM === 1 || !Array.isArray(rows) || typeof rows[0] !== 'string') return rows;
  let byPm = upCache.get(rows);
  if (!byPm) { byPm = {}; upCache.set(rows, byPm); }
  if (!byPm[PM]) byPm[PM] = smoothScale(rows, PM);
  return byPm[PM];
}
const smoothScale = DuckSprites.smoothScale;
const cigCache = {};
function cigRows(n) {
  const key = PM + ':' + n;
  return cigCache[key] || (cigCache[key] = hiresOf('CIG' + Math.max(1, Math.min(9, Math.round(n)))) || upscale(DuckSprites.cigarette(n)));
}
// Alle Figuren auf eine gemeinsame Auflösung bringen (ca. 1 Pixel = 1 Bildpunkt bei 100 %): grobe Figuren werden
// ganzzahlig hochgerechnet. So sind alle Figuren bei jeder Größe ähnlich groß und gleich scharf, und das Zubehör
// (PM-fach hochgerechnet) ist überall gleich groß.
const normalizeCharacter = DuckSprites.normalize;
// fein gezeichnete Fassung eines Teils für die aktuelle Zubehör-Größe (falls vorhanden)
const hiresOf = (name) => { const h = DuckSprites.HIRES[name]; return (h && h[PM]) || null; };
function applyCharacter(id) {
  CHAR = DuckSprites.character(id);
  const base = CHAR;
  if (base.small && SIZE < SMALL_BELOW) {
    // klein (bis 80 %): Dose mit gröberen Pixeln, damit die Schrift lesbar bleibt
    const sid = base.small[CONFIG.farbe] || base.small.original;
    CHAR = { ...DuckSprites.character(sid), id: base.id, sorte: CONFIG.farbe, isSmall: true };
  } else {
    // Dosen: jede Farbe ist eine eigene Sorte mit eigenem Bild (statt alles einzufärben)
    const sorte = CHAR.variants && (CHAR.variants[CONFIG.farbe] || CHAR.variants.original);
    if (sorte) CHAR = { ...DuckSprites.character(sorte), id: CHAR.id, sorte: CONFIG.farbe };
  }
  CHAR.hasSmall = Boolean(base.small);
  CHAR = normalizeCharacter(CHAR);
  PM = Math.max(1, Math.round(3 / CHAR.scale));
  PAD = 16 * PM;
  if (PM > 1) {
    const props = {};
    for (const [name, rows] of Object.entries(CHAR.props)) props[name] = name === 'GLASSES' ? rows : (hiresOf(name) || upscale(rows));
    CHAR.props = props;
  }
  for (const rows of Object.values(CHAR.props)) if (Array.isArray(rows) && rows !== CHAR.props.GLASSES) PROP_ROWS.add(rows);
  PROP_PAL_OF.clear();
  for (const [name, pal] of Object.entries(CHAR.propPals || {})) if (CHAR.props[name]) PROP_PAL_OF.set(CHAR.props[name], pal);
  // fein gezeichnete Teile (auch Zigaretten-Längen, die nicht in props stehen) bringen ihre Farben mit
  for (const h of Object.values(DuckSprites.HIRES)) if (h[PM]) { PROP_PAL_OF.set(h[PM], h.pal); PROP_ROWS.add(h[PM]); }
  frameCache.clear(); scarfCache.clear();
  ({ palette: PALETTE, frames: FRAMES, eye: EYE, anchors: ANCHORS, width: WIDTH, height: HEIGHT } = CHAR);
  if (!CHAR.variants && !CHAR.sorte) PALETTE = recolor(PALETTE, CHAR.colorKeys || CHAR.ownColors || [], CONFIG.farbe, CHAR.variantTweaks);
  // Fein aufgelöste Figuren haben viele eigene Farbtöne; die sollen Zubehör nicht umfärben
  PROP_PALETTE = PALETTE;
  if (PM > 1 && DuckSprites.SHARED) {
    PROP_PALETTE = { ...DuckSprites.SHARED };
    for (const k of ['E', 'e', 'H', 'P', 'm', 't', CHAR.eyeBg]) if (PALETTE[k]) PROP_PALETTE[k] = PALETTE[k];
    // Becherfarben der Figur unter eigenen Zeichen, damit sie kein anderes Zubehör umfärben
    if (CHAR.mug) { PROP_PALETTE['¹'] = PALETTE[CHAR.mug[0]]; PROP_PALETTE['²'] = PALETTE[CHAR.mug[1]]; CHAR.mug = ['¹', '²']; }
    // Dinge links neben der Figur (Becher, Pilz) brauchen mehr Abstand, weil sie hochgerechnet breiter sind
    ANCHORS = { ...ANCHORS };
    if (!CHAR.fineFactor) for (const k of ['mug', 'mushroom']) if (ANCHORS[k] && ANCHORS[k][0] < 0) ANCHORS[k] = [ANCHORS[k][0] * PM, ANCHORS[k][1]];
  }
  applyGold();
  crispColors();
  applySize(SIZE);
}
// Gold-Varianten (seltenes Geschenk): dieselben Teile, alle Farben nach Helligkeit in Gold umgerechnet
let goldTeile = [];
const GOLD_KEEP = new Set([...'45678+-bdX x.']); // Glut, Lichter und Umriss bleiben
function goldify(hex) {
  const n = parseInt(String(hex).slice(1, 7), 16);
  if (Number.isNaN(n)) return hex;
  const l = ((n >> 16 & 255) * 0.3 + (n >> 8 & 255) * 0.59 + (n & 255) * 0.11) / 255;
  const stops = [[0, [106, 74, 12]], [0.5, [216, 160, 48]], [1, [255, 242, 176]]];
  const v = Math.min(1, 0.22 + l * 0.9);
  const [a, b] = v < 0.5 ? [stops[0], stops[1]] : [stops[1], stops[2]];
  const k = (v - a[0]) / (b[0] - a[0]);
  return '#' + a[1].map((c, i) => Math.round(c + (b[1][i] - c) * k).toString(16).padStart(2, '0')).join('');
}
function goldPal(rows, pal) {
  const out = {};
  for (const line of rows) for (const ch of line) {
    if (GOLD_KEEP.has(ch) || out[ch]) continue;
    const c = (pal && pal[ch]) || (PROP_PALETTE && PROP_PALETTE[ch]);
    if (c) out[ch] = goldify(c);
  }
  return out;
}
function applyGold() {
  if (!CHAR || !CHAR.props) return;
  for (const key of goldTeile) {
    const h = DuckSprites.HIRES[key];
    for (const rows of [CHAR.props[key], h && h[PM]]) {
      if (!Array.isArray(rows) || typeof rows[0] !== 'string') continue;
      const own = PROP_PAL_OF.get(rows);
      if (own && own.__gold) continue;
      const gp = goldPal(rows, own || null); gp.__gold = true;
      PROP_PAL_OF.set(rows, gp);
    }
  }
}
const isGold = (key) => Boolean(key) && goldTeile.includes(key);
const SMALL_BELOW = 0.85; // ab hier (also bis 80 %) die Klein-Version der Dosen
function applySize(size) {
  SIZE = Math.min(MAX_SIZE, Math.max(MIN_SIZE, size));
  if (CHAR.hasSmall && (SIZE < SMALL_BELOW) !== Boolean(CHAR.isSmall)) { applyCharacter(CHAR.id); return; }
  SCALE = CHAR.scale * SIZE;
  DW = WIDTH * SCALE;
  DH = HEIGHT * SCALE;
}
applyCharacter(CONFIG.figur);

// Jede Pose wird nur einmal Pixel für Pixel gemalt und dann als fertiges Bild wiederverwendet (spart Rechenzeit)
function cachedFrame(frame, flip, map) {
  let entry = frameCache.get(frame);
  if (!entry) { entry = {}; frameCache.set(frame, entry); }
  const i = (flip ? 'f' : 'n') + (map ? JSON.stringify(map) : ''); // je Spiegelung und Farbtausch ein Bild
  if (!entry[i]) {
    const c = document.createElement('canvas');
    c.width = WIDTH;
    c.height = frame.length;
    const cx = c.getContext('2d');
    frame.forEach((line, r) => {
      for (let col = 0; col < line.length; col++) {
        let ch = line[col];
        if (map && map[ch]) ch = map[ch];
        const color = PALETTE[ch];
        if (!color) continue;
        cx.fillStyle = color;
        cx.fillRect(flip ? WIDTH - 1 - col : col, r, 1, 1);
      }
    });
    entry[i] = c;
  }
  return entry[i];
}

// Die Figur wird erst in Original-Pixeln auf diese Leinwand gemalt und dann skaliert.
// Ränder lassen Platz für Zubehör, das über die Figur hinausragt (Tastatur, Glühbirne).
const sprite = document.createElement('canvas');
const spriteCanvas = sprite; // dasselbe Bild, Name für die Schärfe-Funktion
const sctx = sprite.getContext('2d', { willReadFrequently: true }); // wird für DesktopFlora gelesen (Umriss)

const duck = {
  x: 200, y: 0, vy: 0, dir: -1,
  state: 'idle', until: 0, action: null, actionUntil: 0, lookUntil: 0,
  onGround: false, dragging: false, dragDX: 0, dragDY: 0, downAt: null,
  frameT: 0, blinkUntil: 0, nextBlink: 0, beakUntil: 0, happyUntil: 0,
  lastKeyAt: -Infinity, wingDown: false,
  squash: { sx: 1, sy: 1, start: 0, ms: 0 }, // Stauchen/Strecken bei Sprung, Landung, Drehung
  vx: 0, thrown: false, sliding: false, bounces: 0, // geworfen / rutscht / hüpft mehrmals
  rollStart: -Infinity,                            // kugelt sich (Mausrad, Lachen)
  lookTarget: null,                                 // schaut zu einem Fenster statt zum Zeiger
  pressedKey: null, pressedUntil: 0,          // gerade gedrückte Taste auf der Mini-Tastatur
};

// Geist: beim Erschrecken und beim Verblassen halb durchsichtig
// Verstecken: sinkt hinter die Taskleiste, nur der Kopf guckt raus
function peekOffset(t) {
  if (duck.action !== 'peek' || !acting(t)) return 0;
  const since = t - (duck.actionUntil - ACTIONS.peek.ms);
  const left = duck.actionUntil - t;
  const k = Math.min(1, since / 400, left / 400);
  return DH * 0.62 * Math.max(0, k);
}
function figureAlpha() { return 1; }

// Figur kurz stauchen oder strecken; federt von selbst zurück
function squash(sx, sy, ms) {
  duck.squash = { sx, sy, start: now(), ms };
}
function squashNow(t) {
  const q = duck.squash;
  const k = Math.max(0, 1 - (t - q.start) / q.ms);
  if (!k) return { sx: 1, sy: 1 };
  const e = k * k; // weich auslaufen
  return { sx: 1 + (q.sx - 1) * e, sy: 1 + (q.sy - 1) * e };
}

// Tasten-Positionen auf der Mini-Tastatur (für das Aufleuchten beim Tippen)
const KEY_CELLS = [];
KEYBOARD.forEach((line, r) => [...line].forEach((ch, c) => { if (ch === 'L') KEY_CELLS.push([c, r]); }));

const cursor = { x: -1, y: -1 };
let lastActivity = performance.now();
let hoverSince = 0; // seit wann der Zeiger ruhig auf der Figur liegt
let fallStartY = null; // für „tief gefallen → schwindelig“
let lastAttention = performance.now(); // zuletzt gestreichelt oder angeklickt
const keyTimes = [];
const clickTimes = [];
let focusMs = 0;          // wie lange schon konzentriert getippt wird
let startleCooldown = 0;
const pet = { amount: 0 };
const particles = [];
const mic = { on: false, stream: null, analyser: null, data: null, level: 0 };

let W = 0, H = 0;
const view = { x: 0, y: 0 }; // linke obere Ecke des Fensters im Arbeitsbereich
// Windows-Skalierung (125 %, 150 % …): in echter Bildschirmauflösung malen, sonst vergrößert Windows das Bild unscharf
let DPR = window.devicePixelRatio || 1;
let VW = 0, VH = 0; // Fenstergröße in CSS-Pixeln
function resize() {
  DPR = window.devicePixelRatio || 1;
  VW = window.innerWidth;
  VH = window.innerHeight;
  canvas.width = Math.round(VW * DPR);
  canvas.height = Math.round(VH * DPR);
  canvas.style.width = VW + 'px';
  canvas.style.height = VH + 'px';
  W = FOLLOW ? AREA.width : VW;
  H = FOLLOW ? AREA.height : VH;
}
window.addEventListener('resize', () => {
  resize();
  view.x = view.y = NaN; // Fenster hat sich geändert (z. B. nach dem Ballspiel): beim nächsten Bild neu platzieren
});
resize();
duck.y = groundY();
// Stammplatz: unten rechts, oder wo du die Figur zuletzt hingesetzt hast
// Abstand zum Fensterrand, damit Zubehör links/rechts (Becher, Begleiter, Zigarette) nie abgeschnitten wird
const EDGE = () => Math.max(0, Math.min(Math.max(36, Math.round(PAD * SCALE * 1.2)), (W - DW) / 2));
const defaultX = () => W - DW - Math.max(24, EDGE());
duck.x = typeof CONFIG.homeX === 'number' ? Math.min(Math.max(CONFIG.homeX, EDGE()), W - DW - EDGE()) : defaultX();
if (SECOND && typeof CONFIG.homeX !== 'number') duck.x = Math.max(0, defaultX() - DW - 60 * Math.max(0.6, SIZE));
homeX = duck.x;
// Ausflug auf den Nachbar-Bildschirm (versteckt): von der Seite hereinlaufen, drüben eine Weile bleiben, dann zurück
const VISITING = Boolean(CONFIG.visiting);
const NEIGHBORS = Array.isArray(CONFIG.neighbors) ? CONFIG.neighbors.filter((x) => x === 'left' || x === 'right') : [];
const trip = { until: 0, nextAt: performance.now() + (45 + Math.random() * 75) * 60 * 1000 };
if (CONFIG.enter === 'left' || CONFIG.enter === 'right') {
  const target = VISITING ? (CONFIG.enter === 'left' ? W * (0.15 + Math.random() * 0.25) : W * (0.6 + Math.random() * 0.25)) : homeX;
  if (VISITING) homeX = target;
  duck.x = CONFIG.enter === 'left' ? -DW * 1.2 : W + DW * 0.2;
  trip.enterTo = target; // losgelaufen wird, sobald sie steht
  trip.until = performance.now() + (3 + Math.random() * 5) * 60 * 1000;
}
function saveHome(bottom) {
  if (VISITING) return; // drüben ist nicht zu Hause
  homeX = Math.round(duck.x);
  if (bridge) bridge.setHome(homeX, bottom);
}

// echter Boden (Taskleiste) und der Platz, auf dem die Figur gerade steht
function bottomY() { return H - DH - GROUND_OFFSET; }
function groundY() {
  if (perch) return perch.side === 'top' ? Math.max(0, perch.top - DH + (perch.sit ? Math.round(DH * 0.2) : 0)) : perchAnchorY(perch) + perch.dy;
  if (!gravity && restBottom !== null) return Math.min(bottomY(), Math.max(0, restBottom - DH));
  return bottomY();
}
const rand = (a, b) => a + Math.random() * (b - a);
const now = () => performance.now();
const isTyping = (t) => t - duck.lastKeyAt < TYPING_HOLD || ccTyping(t);
const isFlipped = () => !CHAR.front && duck.dir < 0;

// Müdigkeit hängt an der Pause, nicht an der Uhrzeit. Abends/nachts kommt sie nur etwas früher.
function hour() {
  const forced = window.duckConfig && window.duckConfig.hour;
  return typeof forced === 'number' ? forced : new Date().getHours();
}
const late = () => hour() >= 21 || hour() < 6;
const dnd = () => Date.now() < dndUntil;
function mood() {
  if (dnd()) return 'sleep';
  const quiet = now() - lastActivity;
  const key = late() ? 'late' : 'day';
  if (quiet > SLEEP_AFTER[key]) return 'sleep';
  if (quiet > TIRED_AFTER[key]) return 'tired';
  return 'awake';
}
let greetedDay = '';
function wake() {
  if (dnd()) return;
  const t = now();
  const away = t - lastActivity;
  lastActivity = t;
  const busy = duck.action && ACTIONS[duck.action].priority && acting(t);
  if (duck.action === 'nap') duck.action = null;
  const today = new Date().toDateString();
  if (duck.state === 'sleep') {
    // aufwachen: erst mal strecken, morgens danach winken
    duck.state = 'idle';
    duck.until = t + 2500;
    if (!busy) startAction('stretch', t);
    if (hour() >= 5 && hour() < 11 && greetedDay !== today) {
      greetedDay = today;
      setTimeout(() => { if (!dnd()) { startAction(CHAR.front ? 'wave' : 'hop', now()); sparkle(4); } }, 1350);
    }
  } else if (away > 10 * 60 * 1000 && !busy) {
    // nach einer längeren Pause: willkommen zurück
    startAction(CHAR.front ? 'wave' : 'hop', t);
    for (let i = 0; i < 2; i++) spawn('heart', duck.x + rand(0, DW), duck.y + rand(0, DH * 0.3));
  }
}
function sparkle(n) { for (let i = 0; i < n; i++) spawn('star', duck.x + rand(0, DW), duck.y + rand(0, DH * 0.4)); }

// ---------- Animationen ----------
const ACTIONS = {
  yawn: { frames: ['yawn'], ms: 1400 },
  stretch: { frames: ['stretch', 'stretch', 'idle'], step: 500, ms: 1300 },
  preen: { frames: ['preen', 'idle'], step: 350, ms: 1600 },
  wave: { frames: ['wave1', 'wave2'], step: 220, ms: 1800 },
  waveL: { frames: ['waveL1', 'waveL2'], step: 220, ms: 1800 },
  look: { ms: 2000 },
  idea: { ms: 2200 },
  hop: { ms: 400 },
  sad: { frames: ['sad'], ms: 3500 },
  peck: { frames: ['peck', 'idle', 'peck', 'idle'], step: 260, ms: 1600 },
  shake: { frames: ['shake1', 'shake2'], step: 90, ms: 720 },
  waddle: { frames: ['step1', 'step2'], step: 230, ms: 1840 },
  wink: { frames: ['wink'], ms: 480 },
  dance: { frames: ['dance1', 'dance2'], step: 260, ms: 3100 },
  mushroom: { frames: ['idle', 'idle', 'happy', 'happy'], step: 750, ms: 3000 },
  bounce: { frames: ['happy'], ms: 1300 },                 // zwei, drei kleine Freudenhüpfer
  melt: { frames: ['happy'], ms: 1900 },                   // Schleim zerfließt und ploppt zurück
  nap: { frames: ['sleep', 'sleep2'], step: 1300, ms: 15000 }, // Mittagsschläfchen
  sneeze: { frames: ['sleepy', 'yawn', 'startle', 'idle'], step: 330, ms: 1400 }, // Hatschi!
  spin: { frames: ['happy'], ms: 900 },                    // einmal im Kreis drehen
  juggle: { frames: ['cheer1', 'cheer2'], step: 300, ms: 3600 }, // Otter: Stein jonglieren
  relight: { frames: ['happy', 'idle', 'idle', 'idle', 'smokeUp', 'smokeUp', 'smokeUp', 'smokeUp', 'happy'], step: 350, ms: 3100 }, // ausdrücken, neu anzünden
  shisha: { frames: ['idle', 'smokeUp', 'smokeUp', 'smokeUp', 'smokeUp', 'idle', 'happy', 'happy'], step: 300, ms: 2400 }, // am Schlauch ziehen
  bong: { frames: ['coffee', 'sip', 'sip', 'sip', 'sip', 'coffee', 'happy'], step: 350, ms: 2450 },
  energy: { frames: ['coffee', 'sip', 'sip', 'sip', 'coffee'], step: 380, ms: 1900 },
  snus: { frames: ['idle', 'smokeHold', 'smokeHold', 'happy'], step: 400, ms: 1600 },
  boba: { frames: ['coffee', 'sip', 'sip', 'sip', 'coffee', 'happy'], step: 380, ms: 2280 }, // Bubble-Tea schlürfen
  lift: { frames: ['cheer1', 'idle', 'cheer1', 'idle', 'cheer2', 'idle', 'happy'], step: 380, ms: 2660 }, // Hantel stemmen
  fridge: { frames: ['idle', 'happy', 'happy'], step: 400, ms: 1200 }, // Kühlschrank auf
  // neue Leerlauf-Animationen
  pushups: { frames: ['pushdown', 'idle'], step: 380, ms: 3040 },
  moonwalk: { frames: ['step1', 'step2'], step: 170, ms: 2600 },
  breakdance: { frames: ['dance1', 'dance2'], step: 120, ms: 2600 },
  handstand: { frames: ['cheer2'], ms: 2600 },
  roll: { frames: ['happy'], ms: 900 },
  boxing: { frames: ['punchL', 'idle', 'punchR', 'idle'], step: 140, ms: 2240 },
  selfie: { frames: ['wave1', 'wave1', 'wink', 'happy'], step: 450, ms: 1800 },
  phone: { frames: ['idle'], ms: 4800 },
  newspaper: { frames: ['idle'], ms: 5200 },
  fart: { frames: ['idle', 'wink', 'wink', 'idle'], step: 380, ms: 1520 },
  burp: { frames: ['quack', 'happy'], step: 300, ms: 900 },
  tickle: { frames: ['cheer1', 'happy', 'cheer2', 'happy'], step: 110, ms: 1700, priority: true }, // gekitzelt: lacht und zappelt
  peek: { frames: ['idle'], ms: 6500 },              // versteckt sich hinter der Taskleiste und guckt raus
  greet: { frames: ['wave1', 'wave2'], step: 220, ms: 2200 },
  drink: { frames: ['coffee', 'sip', 'sip', 'coffee', 'happy'], step: 420, ms: 2100 }, // Schluck aus dem Glas
  wallet: { frames: ['coffee', 'happy', 'coffee', 'happy'], step: 400, ms: 1600 }, // Geldbeutel auf, Geld zählen
  water: { frames: ['coffee', 'coffee', 'sip', 'sip', 'coffee', 'sip', 'coffee', 'happy'], step: 480, ms: 3840 }, // Glas Wasser (Trinken-Erinnerung)
  sweep: { frames: ['step1', 'step2'], step: 320, ms: 3800 }, // Desktop voll: mit dem Besen fegen
  glare: { frames: ['sleepy'], ms: 2000 },                // danach vorwurfsvoll gucken
  coffee: { frames: ['coffee', 'coffee', 'coffee', 'sip', 'sip', 'coffee', 'coffee', 'sip', 'coffee'], step: 600, ms: 5400 }, // Kaffeepause
  // Reaktionen haben Vorrang vor allem anderen
  startle: { frames: ['startle'], ms: 900, priority: true },
  dizzy: { frames: ['dizzy1', 'dizzy2'], step: 200, ms: 2400, priority: true },
  cheer: { frames: ['cheer1', 'cheer2'], step: 250, ms: 2200, priority: true },
  alarm: { frames: ['cheer1', 'cheer2'], step: 200, ms: 30000, priority: true }, // Wecker / Timer
};
const DUCK_ACTIONS = ['yawn', 'stretch', 'preen', 'look', 'idea', 'hop', 'peck', 'shake', 'waddle', 'mushroom', 'bounce', 'sneeze', 'spin'];

function actionFrame(t) {
  const a = ACTIONS[duck.action];
  if (!a.frames) return FRAMES.idle;
  return FRAMES[a.frames[Math.floor(t / (a.step || 400)) % a.frames.length]];
}
const acting = (t) => duck.action && duck.actionUntil > t;

// Feste Rangfolge: in jedem Moment entscheidet genau eine Sache, was die Figur zeigt.
// So vermischt sich nichts (z. B. Mikrofon-Mund, während man sie festhält).
function currentFrame(t) {
  // 1. festgehalten: zappeln
  // festgehalten: zappeln, außer über einem Fensterrand (dann ruhig: hier kann man loslassen)
  if (duck.dragging) {
    if (edgeUnder) return edgeUnder === 'top' ? FRAMES.happy : FRAMES.reach;
    return Math.floor(t / 140) % 2 ? FRAMES.drag1 : FRAMES.drag2;
  }
  if (duck.sliding) return FRAMES.slide;
  if (hanging()) {
    if (duck.action === 'nap' && acting(t)) return Math.floor(t / 1300) % 2 ? FRAMES.sleep2 : FRAMES.sleep; // Koala schläft dort
    if (perch.climbing) return Math.floor(t / 300) % 2 ? FRAMES.reach : FRAMES.drag1; // klettert hoch
    return FRAMES.reach; // hält sich seitlich oder unten am Fenster fest
  }
  // 2. Reaktionen (erschrecken, schwindelig, jubeln)
  if (acting(t) && ACTIONS[duck.action].priority) return actionFrame(t);
  // 3. in der Luft (Hüpfer, Sprung, Fall)
  if (!duck.onGround) return duck.beakUntil > t ? FRAMES.quack : FRAMES.flap;
  if (duck.beakUntil > t) return FRAMES.quack;
  // 4. Schlaf
  if (duck.state === 'sleep') return Math.floor(t / 1300) % 2 ? FRAMES.sleep2 : FRAMES.sleep;
  // 5. Mittippen
  if (isTyping(t) && CHAR.typingFrames) return FRAMES[CHAR.typingFrames[duck.wingDown ? 1 : 0]];
  // 6. Mikrofon-Mund
  const talk = micMouth();
  if (talk === 1) return FRAMES.quack;
  if (talk === 2) return FRAMES.talk;
  // 6b. läuft gerade
  if (duck.walkTo !== null && duck.walkTo !== undefined) return Math.floor(t / 200) % 2 ? FRAMES.step1 : FRAMES.step2;
  // 6c. sitzt auf einer Fensterkante und lässt die Beine baumeln
  if (perch && perch.sit && !acting(t) && duck.happyUntil <= t) return Math.floor(t / 650) % 2 ? FRAMES.step1 : FRAMES.step2;
  // 7. gestreichelt / Zeiger ruht auf ihr
  if (duck.happyUntil > t) return FRAMES.happy;
  if (hoverSince && t - hoverSince > 800) return CHAR.front ? FRAMES.reach : FRAMES.happy;
  // 9. Leerlauf-Animationen
  if (acting(t) && ACTIONS[duck.action].frames) return actionFrame(t);
  if (duck.blinkUntil > t) return FRAMES.blink;
  // ruhiges Atmen im Stand, abends mit müden Augen
  if (stonedUntil > t) return FRAMES.sleepy; // nach dem Joint: kleine, müde Augen
  const base = mood() === 'tired' || (moodOn && moodValue < 25) ? FRAMES.sleepy : FRAMES.idle;
  return (duck.frameT % 3.4) < 1.5 ? FRAMES.breathe : base; // einatmen 1,5 s, ausatmen 1,9 s
}

// Pupillen-Versatz Richtung Mauszeiger (-1..1 in x und y)
function lookOffset(t, flip) {
  if (isTyping(t)) return { dx: CHAR.front ? 0 : 1, dy: 1 }; // schaut auf die Tastatur
  if (hardSave()) return { dx: 0, dy: 0 };                    // Hart: Augen folgen nicht
  if (duck.action === 'look' && acting(t)) return { dx: Math.floor(t / 500) % 2 ? 1 : -1, dy: 0 };
  if (duck.action === 'mushroom' && acting(t)) return { dx: 1, dy: 1 }; // guckt auf den Pilz
  if ((duck.action === 'phone' || duck.action === 'wallet') && acting(t)) return { dx: CHAR.front ? -1 : 0, dy: 1 }; // guckt aufs Handy
  if (duck.action === 'newspaper' && acting(t)) return { dx: Math.floor(t / 700) % 2 ? 1 : -1, dy: 1 };
  if (duck.action === 'peek' && acting(t)) return { dx: Math.floor(t / 1100) % 2 ? 1 : -1, dy: -1 };
  let target = duck.lookTarget && duck.lookTarget.until > t ? duck.lookTarget : cursor;
  if (target === cursor && friendNear(t) && t - lastCursorMove > 4000) target = { x: friend.x + friend.w / 2, y: friend.y + friend.h / 2 };
  if (target.x < 0) return { dx: 0, dy: 0 };
  if (target === cursor && t - lastCursorMove > 9000 && !(Math.floor(t / 1000) % 23 < 2)) return { dx: 0, dy: 0 };
  const [col, row] = EYE.positions[0];
  const ex = duck.x + (CHAR.front ? WIDTH / 2 : flip ? WIDTH - 1 - col : col) * SCALE;
  const ey = duck.y + row * SCALE;
  const vx = (target.x - ex) * (flip ? -1 : 1);
  const vy = target.y - ey;
  const want = { dx: vx > 30 ? 1 : vx < -30 ? -1 : 0, dy: vy < -50 ? -1 : vy > 50 ? 1 : 0 };
  // Blick wandert mit kurzer Verzögerung hinterher statt sofort zu springen
  const lk = duck.look || (duck.look = { dx: 0, dy: 0, wdx: 0, wdy: 0, since: 0 });
  if (want.dx !== lk.wdx || want.dy !== lk.wdy) { lk.wdx = want.dx; lk.wdy = want.dy; lk.since = t; }
  if (t - lk.since > 280) { lk.dx = lk.wdx; lk.dy = lk.wdy; }
  return { dx: lk.dx, dy: lk.dy };
}
