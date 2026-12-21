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

// ---------- Zeichnen ----------
// Malt ein Pixel-Raster auf die Figuren-Leinwand (col/row in Raster-Pixeln), gespiegelt wenn nötig.
// Zubehör mit Tiefe: Kante oben/links heller, unten/rechts dunkler (wie bei den Figuren)

const shadeOf = DuckSprites.shadeMap;
const tone = DuckSprites.tone;
// Schal so breit wie der Körper an dieser Stelle (plus etwas Überstand)
function fittedScarf(y) {
  const base = CHAR.props.SCARF, line = FRAMES.idle[Math.min(FRAMES.idle.length - 1, y + PM)] || '';
  const first = line.search(/[^.]/), last = line.length - 1 - [...line].reverse().join('').search(/[^.]/);
  const w = first < 0 ? 0 : last - first + 1 + 2 * PM;
  const key = CHAR.id + ':' + PM + ':' + w;
  let rows = scarfCache.get(key);
  if (!rows) {
    rows = DuckSprites.fitWidth(base, w, PM);
    if (rows !== base) { PROP_ROWS.add(rows); if (PROP_PAL_OF.has(base)) PROP_PAL_OF.set(rows, PROP_PAL_OF.get(base)); }
    scarfCache.set(key, rows);
  }
  return rows;
}
// Fertig gemalte Teile werden als kleines Bild zwischengespeichert (je Farbtabelle, Umfärbung und Spiegelung):
// statt jedes Bild hunderte Einzelpunkte zu setzen, wird nur noch ein fertiges Bild kopiert. Spart viel Rechenzeit,
// seit die Teile fein gezeichnet sind.
const paintCache = new WeakMap(); // PROP_PALETTE → WeakMap(rows → Map(schlüssel → Bild))
const palIds = new WeakMap();
let palNext = 1;
const palId = (o) => { if (!o) return 0; let id = palIds.get(o); if (!id) { id = palNext++; palIds.set(o, id); } return id; };
function paint(rows, col, row, flip, map = null, pal = null) {
  if (!pal) pal = PROP_PAL_OF.get(rows) || null; // Teile nach Bildern bringen ihre eigenen Farben mit
  const w = rows[0] ? rows[0].length : 0;
  if (w * rows.length >= 48) {
    let byRows = paintCache.get(PROP_PALETTE);
    if (!byRows) { byRows = new WeakMap(); paintCache.set(PROP_PALETTE, byRows); }
    let variants = byRows.get(rows);
    if (!variants) { variants = new Map(); byRows.set(rows, variants); }
    const key = `${flip ? 1 : 0}|${palId(pal)}|${map ? JSON.stringify(map) : ""}|${PROP_ROWS.has(rows) ? 1 : 0}`; // Umfärbungen nach Inhalt (werden oft jedes Bild neu angelegt)
    let img = variants.get(key);
    if (!img) {
      if (variants.size > 24) variants.clear(); // ständig neue Umfärbungen: nicht endlos sammeln
      img = document.createElement('canvas');
      img.width = Math.max(...rows.map((r) => r.length)); img.height = rows.length;
      paintRows(img.getContext('2d'), rows, 0, 0, flip ? img.width - 1 : -1, map, pal);
      variants.set(key, img);
    }
    sctx.drawImage(img, PAD + (flip ? WIDTH - col - img.width : col), PAD + row);
    return;
  }
  paintRows(sctx, rows, PAD + col, PAD + row, flip ? PAD + WIDTH - 1 - col : -1, map, pal);
}
// malt Punkt für Punkt; mirrorX ≥ 0: gespiegelt (x = mirrorX - Spalte), sonst x = x0 + Spalte
function paintRows(g, rows, x0, y0, mirrorX, map, pal) {
  const shade = PROP_ROWS.has(rows) ? shadeOf(rows) : null;
  for (let r = 0; r < rows.length; r++) {
    for (let c = 0; c < rows[r].length; c++) {
      let ch = rows[r][c];
      if (map && map[ch]) ch = map[ch];
      const color = (pal && pal[ch] && ch !== 'X' && ch !== 'x') ? pal[ch] : PROP_PALETTE[ch];
      if (!color) continue;
      const f = shade ? shade[r][c] : 0;
      g.fillStyle = f ? tone(color, f) : color;
      g.fillRect(mirrorX >= 0 ? mirrorX - c : x0 + c, y0 + r, 1, 1);
    }
  }
}

function paintFigure(t) {
  sprite.width = WIDTH + PAD * 2;
  sprite.height = HEIGHT + PAD * 2;
  const flip = isFlipped();
  const frame = currentFrame(t);
  const movingEye = frame.some((row) => row.includes('E'));
  const moving = !duck.onGround || duck.dragging || duck.sliding || (duck.walkTo !== null && duck.walkTo !== undefined);
  drawBehindFigure(t, frame, flip);
  // Gold-Umriss: Umrisslinie golden einfärben
  const eyeMap = movingEye ? { E: CHAR.eyeBg } : null;
  const outlineMap = effectItem === 'GOLDOUTLINE' ? { ...(eyeMap || {}), X: 'i', x: 'I', Y: 'i' } : eyeMap;
  sctx.drawImage(cachedFrame(frame, flip, outlineMap), PAD, PAD);
  drawCanFx(t, flip);
  drawColorFx(t, frame, flip);
  drawFrost(t, frame, flip);
  drawCanStack(flip);
  drawUnderFigure(t, frame, flip);
  if (movingEye) {
    const { dx, dy } = lookOffset(t, flip);
    for (const [col, row] of EYE.positions) paint(EYE.pattern, col + dx, row + (frame.eyeDy || 0) + dy, flip);
  }
  if (stonedUntil > t && frame === FRAMES.sleepy) {
    // gerötete Augen: obere Hälfte der halb geschlossenen Augen rot
    const w = EYE.pattern[0].length;
    for (const [col, row] of EYE.positions) paint(['+'.repeat(w)], col, row + Math.max(0, EYE.pattern.length - 2) + (frame.eyeDy || 0), flip);
  }
  if (accessory === 'SPIEGELBRILLE' && duck.state !== 'sleep') drawMirrorShades(t, flip, frame.eyeDy || 0);
  drawSideBuddy(t, frame, flip);
  if (buddyItem === 'ASHTRAY') {
    const rows = CHAR.props.ASHTRAY;
    const ty = HEIGHT - rows.length + 1;
    paint(rows, WIDTH + 1, ty, flip);
    // gesammelte Kippen
    const spots = [[2, 0], [5, -1], [3, -1], [6, 0], [1, -1]];
    for (let i = 0; i < Math.min(butts, spots.length); i++) paint(CHAR.props.BUTT, WIDTH + 1 + spots[i][0] * PM, ty + spots[i][1] * PM, flip);
  }
  if (isTyping(t) && CHAR.laptop && ANCHORS.laptop) {
    // Laptop vor ihm: Hände verschwinden hinter dem Deckel; beim Tastendruck blinkt die Leuchte
    const rows = CHAR.props.LAPTOP;
    paint(rows, ...ANCHORS.laptop, flip);
    if (duck.pressedKey && duck.pressedUntil > t) paint(upscale(lit(['i'])), ANCHORS.laptop[0] + rows[0].length - 4 * PM, ANCHORS.laptop[1] + rows.length - 2 * PM, flip);
  } else if (isTyping(t)) {
    paint(upscale(KEYBOARD), ...ANCHORS.keyboard, flip);
    if (duck.pressedKey && duck.pressedUntil > t) {
      const [kc, kr] = duck.pressedKey;
      paint(upscale(lit(['I'])), ANCHORS.keyboard[0] + kc * PM, ANCHORS.keyboard[1] + kr * PM, flip);
    }
    if (ANCHORS.wingUp) paint(WING, ...(duck.wingDown ? ANCHORS.wingDown : ANCHORS.wingUp), flip);
  }
  if (duck.action === 'look' && acting(t) && ANCHORS.lens) paint(CHAR.props.LENS, ...ANCHORS.lens, flip);
  if (duck.action === 'idea' && acting(t) && ANCHORS.idea) {
    // erst flackert die Glühbirne, dann geht sie an
    const since = t - (duck.actionUntil - ACTIONS.idea.ms);
    const lit = since > 700 || Math.floor(since / 120) % 2;
    paint(CHAR.props.IDEA, ANCHORS.idea[0], ANCHORS.idea[1] + Math.round(Math.sin(t / 250)), flip, lit ? null : { i: 'j', I: 'j' });
  }
  if (duck.action === 'mushroom' && acting(t) && ANCHORS.mushroom) paint(CHAR.props.MUSHROOM, ...ANCHORS.mushroom, flip);
  if (duck.action === 'coffee' && acting(t) && ANCHORS.mug) drawCoffee(t, frame, flip);
  drawActionProps(t, frame, flip);
  if (duck.action === 'lift' && acting(t)) {
    // Hantel über dem Kopf stemmen (hoch und runter)
    const up = frame === FRAMES.cheer1 || frame === FRAMES.cheer2;
    const rows = CHAR.props.DUMBBELL;
    paint(rows, Math.round(WIDTH / 2 - rows[0].length / 2), up ? -6 : -2, flip);
  }
  if ((duck.action === 'bong' || duck.action === 'energy' || duck.action === 'boba') && acting(t) && ANCHORS.mug) {
    const can = ['ORANGECAN', 'LIMECAN', 'BLACKCAN'].includes(buddyItem) ? buddyItem : 'ENERGYCAN';
    const rows = CHAR.props[{ bong: 'BONG', energy: can, boba: 'BUBBLETEA' }[duck.action]];
    const [mx, my] = ANCHORS.mug;
    const lift = frame === FRAMES.sip ? 3 * PM : 0;
    const hot = duck.action === 'bong' && frame === FRAMES.sip;
    paint(rows, mx + 8 * PM - rows[0].length, my - lift - (rows.length > 10 * PM ? 4 * PM : 0), flip, hot ? { R: '7' } : null);
  }

  if (munchiesUntil > t && duck.state !== 'sleep' && ANCHORS.idea) {
    // Heißhunger: Denkblase mit Keks
    const [bx, by] = ANCHORS.idea;
    const bob = Math.round(Math.sin(t / 400)) * PM;
    paint(upscale(THOUGHT), bx - 2 * PM, by - PM + bob, flip);
    paint(CHAR.props.COOKIE, bx - PM, by + bob, flip);
  }

  // Extras: Sonnenbrille, Mütze/Partyhut, Regenschirm
  const offY = frame.eyeDy || 0;
  // Mund-Zubehör (nicht beim Essen und Reden)
  // Hals-Teil: mittig unter den Augen (passt sich der Augengröße an)
  if (halsItem && CHAR.props[halsItem]) {
    const eh = EYE.pattern.length;
    const y = Math.max(...EYE.positions.map(([, ey]) => ey)) + eh + Math.round(eh * 0.7) + offY;
    const rows = halsItem === 'SCARF' ? fittedScarf(Math.max(0, y - offY)) : CHAR.props[halsItem];
    paint(rows, Math.round(WIDTH / 2 - rows[0].length / 2), y, flip);
  }
  drawSeason(t, frame, flip, offY);
  drawMouthItem(t, offY, flip);
  drawMouthExtras(t, frame, offY, flip);
  // Sonnenbrille bei Sonne (bleibt auch beim Blinzeln auf, sonst flackert sie)
  if (accessory === 'SPIEGELBRILLE') { /* wird nach den Augen gemalt */ }
  else if (sunny() && duck.state !== 'sleep') paint(CHAR.props.GLASSES, ANCHORS.glasses[0], ANCHORS.glasses[1] + offY, flip);
  const hat = activeHat(t);
  if (hat) {
    // Hüte sind verschieden hoch: an Mitte und Unterkante ausrichten (Heiligenschein schwebt darüber)
    const rows = hat === 'WREATH' ? upscale(lit(WREATH)) : CHAR.props[hat];
    const lift = hat === 'GOLDHALO' ? (3 + Math.round(Math.sin(t / 400))) * PM : 0;
    paint(rows, ANCHORS.hat[0] - Math.floor(rows[0].length / 2), ANCHORS.hat[1] - rows.length + 1 + offY - lift, flip);
  } else if (snow.cap > 0.5) {
    // kleine Schneehaube auf dem Kopf
    paint(CHAR.props.SNOWCAP, ANCHORS.hat[0] - 3 * PM, ANCHORS.hat[1] - PM + offY, flip);
  }
  if (rainy() || floraWeather('rain') || floraWeather('hail')) paint(CHAR.props.UMBRELLA, ...ANCHORS.umbrella, flip); // auch bei Regen und Hagel aus DesktopFlora
  // Wecker: Glocke über dem Kopf, wackelt beim Klingeln
  if (duck.action === 'alarm' && acting(t)) {
    const [bx, by] = ANCHORS.idea;
    paint(CHAR.props.BELL, bx + (Math.floor(t / 90) % 2 ? 1 : -1) * PM, by + 2 * PM, flip);
  }
  if (duck.action === 'juggle' && acting(t) && ANCHORS.stone) {
    const phase = (t % 600) / 600; // Stein fliegt hoch und fällt zurück
    paint(CHAR.props.STONE, ANCHORS.stone[0], ANCHORS.stone[1] - Math.round(Math.sin(phase * Math.PI) * 5), flip);
  }
  if (medalUntil > t) paint(CHAR.props.MEDAL, ANCHORS.idea[0], ANCHORS.idea[1] + Math.round(Math.sin(t / 200)), flip);
  if ((extras.ostern !== false && isEaster()) || previewPhase(t) === 'easter') paint(CHAR.props.EGG, -7 * PM, HEIGHT - 6 * PM, flip);
  drawAppProps(t, flip, frame);
  drawSweat(t, flip);
  daylight(t, flip);
}

// Fenster so verschieben, dass die Figur unten mittig drin steht
function updateView() {
  if (!FOLLOW) return;
  const vw = VW;
  const vh = VH;
  const x = Math.round(Math.min(Math.max(duck.x + DW / 2 - vw / 2, 0), W - vw));
  const y = Math.round(Math.min(Math.max(duck.y + DH - vh, 0), H - vh));
  if (x === view.x && y === view.y) return;
  view.x = x;
  view.y = y;
  bridge.moveWindow(x, y);
}

// Für DesktopFlora: wo die Figur gerade wirklich ist (sichtbare Pixel inkl. Hut und Zubehör), damit Schnee nur auf
// ihr liegt statt auf dem ganzen Fenster-Rechteck. Höchstens 5-mal pro Sekunde, nur bei Änderung.
const surface = { at: 0, key: '', holdUntil: 0 }; // holdUntil: kurz „nirgends“ melden, dann fällt der Schnee herunter
function reportSurface(t, x0, y0, kx, ky) {
  surface.args = [t, x0, y0, kx, ky];
  if (!bridge || !bridge.setSurface || t - surface.at < 200) return;
  surface.at = t;
  const r = figureSurface(t, x0, y0, kx, ky);
  const key = r ? r.join(',') : 'none';
  if (key === surface.key) return;
  surface.key = key;
  bridge.setSurface(r);
}
function figureSurface(t, x0, y0, kx, ky) {
  let r = null;
  if (figureAlpha(t) > 0.5 && t >= surface.holdUntil) {
    const w = spriteCanvas.width, h = spriteCanvas.height;
    const data = sctx.getImageData(0, 0, w, h).data;
    let top = -1, bottom = -1, left = w, right = -1;
    // nur die Spalten der Figur selbst (mit Hut), nicht Begleiter oder Becher daneben: dort soll kein Schnee schweben
    const c0 = Math.max(0, PAD), c1 = Math.min(w, PAD + WIDTH);
    for (let y = 0; y < h; y++) {
      const row = y * w * 4;
      for (let x = c0; x < c1; x++) {
        if (data[row + x * 4 + 3] < 128) continue;
        if (top < 0) top = y;
        bottom = y;
        if (x < left) left = x;
        if (x > right) right = x;
      }
    }
    if (top >= 0) {
      // Bild ist schon gespiegelt gemalt; Koordinaten relativ zum Fenster in CSS-Pixeln (= DIP)
      r = [x0 + left * kx - (FOLLOW ? view.x : 0), y0 + top * ky - (FOLLOW ? view.y : 0), (right - left + 1) * kx, (bottom - top + 1) * ky].map((v) => Math.round(v));
    }
  }
  return r;
}

function draw(t) {
  if ((window.devicePixelRatio || 1) !== DPR) resize(); // auf einen Bildschirm mit anderer Skalierung gezogen
  updateView();
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, canvas.width, canvas.height);
  ctx.setTransform(DPR, 0, 0, DPR, -view.x * DPR, -view.y * DPR);
  drawSnow();
  drawGift(t);
  drawGlow(t);
  drawShadow();
  paintFigure(t);
  // groß: harte Pixel; sehr klein: weich verkleinern, damit nichts verschwindet
  ctx.imageSmoothingEnabled = SCALE < 1;
  ctx.imageSmoothingQuality = 'high'; // verkleinert sauber statt Pixel zu verschlucken
  let sprite = spriteCanvas;
  const SD = SCALE * DPR; // Maßstab in echten Bildschirmpixeln
  if (PM > 1 && SD < 0.98) { sprite = crispSprite(SD); ctx.imageSmoothingEnabled = false; }
  else if (SD > 1 && Math.abs(SD - Math.round(SD)) > 0.02) { sprite = sharpSprite(SD); ctx.imageSmoothingEnabled = true; }
  else ctx.imageSmoothingEnabled = SD < 1;
  // Stauchen/Strecken mit Fußpunkt unten in der Mitte
  let { sx, sy } = squashNow(t);
  if (duck.sliding) { sx *= 1.18; sy *= 0.82; } // flach auf dem Bauch
  const w = spriteCanvas.width * SCALE * sx;
  const h = spriteCanvas.height * SCALE * sy;
  const footX = duck.x + DW / 2;
  const footY = duck.y + DH + peekOffset(t);
  ctx.globalAlpha = figureAlpha(t);
  const roll = t - duck.rollStart;
  if (duck.flipUntil > t) {
    // Handstand: kopfüber, leicht wackelnd
    ctx.save();
    ctx.translate(footX, footY - DH / 2);
    ctx.rotate(Math.PI + Math.sin(t / 160) * 0.06);
    ctx.drawImage(sprite, Math.round(-w / 2), Math.round(DH / 2 - (HEIGHT + PAD) * SCALE * sy), Math.round(w), Math.round(h));
    ctx.restore();
  } else if (roll >= 0 && roll < 900) {
    // einmal um sich selbst kugeln (Drehpunkt in der Mitte der Figur)
    ctx.save();
    ctx.translate(footX, footY - DH / 2);
    ctx.rotate((roll / 900) * Math.PI * 2);
    ctx.drawImage(sprite, Math.round(-w / 2), Math.round(DH / 2 - (HEIGHT + PAD) * SCALE * sy), Math.round(w), Math.round(h));
    ctx.restore();
  } else if (canTilt(t)) {
    // Dosen haben keine Arme: beim Winken, Jubeln, Tanzen und Tippen kippeln sie auf der Unterkante
    ctx.save();
    ctx.translate(footX, footY);
    ctx.rotate(canTilt(t));
    ctx.drawImage(sprite, Math.round(-w / 2), Math.round(-(HEIGHT + PAD) * SCALE * sy), Math.round(w), Math.round(h));
    ctx.restore();
  } else {
    ctx.drawImage(sprite, Math.round(footX - w / 2), Math.round(footY - (HEIGHT + PAD) * SCALE * sy), Math.round(w), Math.round(h));
    reportSurface(t, footX - w / 2, footY - (HEIGHT + PAD) * SCALE * sy, w / spriteCanvas.width, h / spriteCanvas.height);
  }
  ctx.globalAlpha = 1;
  if (flashUntil > t) {
    // Selfie-Blitz
    const k = (flashUntil - t) / 260;
    const g = ctx.createRadialGradient(duck.x + DW, duck.y, 0, duck.x + DW, duck.y, DW * 1.4);
    g.addColorStop(0, `rgba(255,255,255,${0.85 * k})`);
    g.addColorStop(1, 'rgba(255,255,255,0)');
    ctx.fillStyle = g;
    ctx.fillRect(duck.x - DW, duck.y - DH, DW * 3, DH * 2.5);
  }
  if (duck.state === 'sleep' || (duck.action === 'nap' && acting(t))) { drawZzz(t); drawSnore(t); }
  if (claudeActive && CHAR.thinks && duck.state !== 'sleep' && !isTyping(t) && (lively === 'lebhaft' || t - claudeSince < 5000)) drawThinking(t); // nur kurz nach dem Wechsel zu Claude
  drawMeal();
  drawTemperature();
  drawPauseSign(t);
  drawNameTag(t);
  drawFocus(t);
  drawHoop(t);
  drawBall();
  drawRps(t);
  if (duck.action === 'dizzy' && acting(t)) drawDizzyStars(t);
  drawParticles();
}

// Schnarchblase am Schnabel / Mund: wächst langsam und platzt
function drawSnore(t) {
  if (!ANCHORS.snore) return;
  const phase = (t % 3200) / 3200;
  if (phase > 0.85) return; // geplatzt
  const [col, row] = ANCHORS.snore;
  const sx = isFlipped() ? WIDTH - 1 - col : col;
  const x = duck.x + sx * SCALE + (isFlipped() ? -1 : 1) * SCALE * PM * 2;
  const y = duck.y + row * SCALE;
  const r = Math.max(1.5, (SCALE * PM) * (0.6 + phase * 2.4));
  ctx.globalAlpha = 0.75;
  ctx.fillStyle = '#e8f4ff';
  ctx.strokeStyle = '#9fc6e8';
  ctx.lineWidth = Math.max(1, (SCALE * PM) * 0.35);
  ctx.beginPath();
  ctx.arc(x, y, r, 0, Math.PI * 2);
  ctx.fill();
  ctx.stroke();
  ctx.fillStyle = '#ffffff';
  ctx.fillRect(Math.round(x - r * 0.45), Math.round(y - r * 0.45), Math.max(1, Math.round(r * 0.3)), Math.max(1, Math.round(r * 0.3)));
  ctx.globalAlpha = 1;
}


// weicher Schatten am Boden, wird kleiner, je höher die Figur ist
function drawShadow() {
  if (hanging()) return; // hängt am Fenster: kein Boden darunter
  const lift = Math.max(0, groundY() - duck.y);
  const k = Math.max(0.35, 1 - lift / 400);
  ctx.fillStyle = `rgba(20, 10, 15, ${0.22 * k})`;
  ctx.beginPath();
  ctx.ellipse(duck.x + DW * (CHAR.front ? 0.5 : 0.42), groundY() + DH - (SCALE * PM), DW * 0.36 * k, Math.max(1, (SCALE * PM) * 1.6 * k), 0, 0, Math.PI * 2);
  ctx.fill();
}

// Effekt-Größe wächst mit der Figur, bleibt aber lesbar
const fxPx = () => Math.max(1, Math.round(2 * Math.min(1.5, SIZE)));

function drawSmall(rows, x, y, px) {
  rows.forEach((line, r) => [...line].forEach((k, c) => {
    const color = PROP_PALETTE[k];
    if (!color) return;
    ctx.fillStyle = color;
    ctx.fillRect(Math.round(x + c * px), Math.round(y + r * px), px, px);
  }));
}

function drawZzz(t) {
  const size = Math.max(7, Math.round(13 * Math.min(1.5, SIZE)));
  ctx.fillStyle = '#ffffff';
  ctx.strokeStyle = '#2b2622';
  ctx.lineWidth = Math.max(2, size / 4);
  ctx.font = `bold ${size}px "Segoe UI", sans-serif`;
  const phase = (t / 1000) % 3;
  for (let i = 0; i < 3; i++) {
    if (phase < i) continue;
    const zx = duck.x + DW * 0.72 + i * size * 0.7;
    const zy = duck.y - 2 - i * size * 0.85;
    ctx.strokeText('z', zx, zy);
    ctx.fillText('z', zx, zy);
  }
}

// drei Sterne kreisen um den Kopf
function drawDizzyStars(t) {
  const cx = duck.x + DW * (CHAR.front ? 0.5 : 0.6);
  const cy = duck.y + DH * 0.08;
  for (let i = 0; i < 3; i++) {
    const a = t / 220 + (i * Math.PI * 2) / 3;
    drawSmall(CHAR.props.STAR, cx + Math.cos(a) * DW * 0.3, cy + Math.sin(a) * 5 * SIZE, fxPx());
  }
}

// ---------- Partikel (Herzen, Sterne, Tipp-Funken, Staub, Ausrufezeichen) ----------
function spawn(type, x, y) {
  // Hart: nur Effekte, die etwas bedeuten (Herzen, Ausrufezeichen, Sterne bei Jubel/Schwindel)
  if (hardSave() && !['heart', 'bang', 'star'].includes(type)) return;
  const vy = { heart: rand(-70, -45), star: rand(-110, -60), bang: -40, confetti: rand(-90, -30), note: -45 }[type] ?? rand(-130, -70);
  const color = ['#ff5fa2', '#4aa3f0', '#f2cf63', '#6fdc8c', '#ff8a3d'][Math.floor(Math.random() * 5)];
  particles.push({ type, x, y, vx: type === 'bang' ? 0 : rand(-35, 35), vy, life: 1, color, alt: Math.random() < 0.4, seed: rand(0, 6.28), shape: Math.floor(rand(0, 3)) });
}

function updateParticles(dt) {
  if (particles.length > 250) particles.splice(0, particles.length - 250); // nie zu viele Effekte
  for (let i = particles.length - 1; i >= 0; i--) {
    const p = particles[i];
    p.x += p.vx * dt;
    p.y += p.vy * dt;
    if (p.type === 'tap') p.vy += 400 * dt;
    if (p.type === 'star') p.vy += 120 * dt;
    if (p.type === 'ember') { p.vy += 90 * dt; p.vx *= 0.98; }
    if (p.type === 'confetti') {
      // flattert beim Fallen hin und her
      p.vy = Math.min(p.vy + 160 * dt, 70);
      p.vx = p.vx * 0.98 + Math.sin(p.life * 18 + (p.seed || 0)) * 40 * dt;
    }
    if (p.type === 'heart') p.vx = Math.sin(p.life * 9 + (p.seed || 0)) * 14; // sanft schaukeln
    if (p.type === 'rainbow') { p.vy += 20 * dt; }
    if (p.type === 'flame') p.vx = Math.sin(p.life * 14 + p.seed) * 12;
    if (p.type === 'ring') { p.r += dt * 9; p.vx *= 0.97; }
    // ausgeatmeter Rauch wird langsamer, steigt auf und verwirbelt leicht
    if (p.type === 'smoke' && p.exhaled) { p.vx *= Math.exp(-2.2 * dt); p.vy -= 14 * dt; p.vx += Math.sin(p.life * 7 + p.seed) * 6 * dt; }
    if (p.type === 'wisp') {
      p.age += dt;
      const a = p.age;
      const amp = p.px * (0.6 + a * 2.2); // wird nach oben hin weiter
      p.x = p.x0 + Math.sin(a * 5.5 + p.line * 2.6) * amp + (p.line ? 1 : -1) * a * p.px * 1.2;
      p.y = p.y0 - a * p.px * 13;
    }
    if (p.type === 'bubble') p.vx = Math.sin(p.life * 12) * 6;
    if (p.type === 'gold') p.vx = Math.sin(p.life * 8 + p.seed) * 8;
    if (p.type === 'cloud') { p.r += dt * p.grow; p.vx *= 0.95; p.vy *= 0.97; }
    // Regen/Schnee verschwindet am Boden
    if ((p.type === 'rain' || p.type === 'snow') && p.y > groundY() + DH) p.life = 0;
    if (p.type === 'dust') { p.vy *= 0.9; p.vx *= 0.94; }
    if (p.type === 'food') updateFood(p, dt);
    if (p.type === 'crumb') { p.vy += 380 * dt; p.vx *= 0.97; }
    p.life -= dt * ({ heart: 0.8, dust: 1.6, star: 0.9, bang: 1.1, confetti: 0.35, note: 0.7, rain: 0.3, snow: 0.2, bat: 0.33, steam: 0.7, crumb: 1.4, rainbow: 1.1, flame: 1.6, spark: 4, peel: 0.2, smoke: 0.5, wisp: 0.7, fizz: 2.4, bubble: 2.2, gold: 0.6, glint: 1.8, diamond: 1.1, crystal: 0.5, bokeh: 0.35, ring: 0.55, cloud: 0.4, ember: 1.2 }[p.type] || 2.2);
    if (p.life <= 0) particles.splice(i, 1);
  }
}

const GLOW_OF = { star: '255, 236, 150', glint: '220, 240, 255', diamond: '190, 235, 255', crystal: '170, 230, 255', gold: '255, 210, 90', bokeh: '255, 245, 220', snow: '235, 245, 255', spark: '255, 190, 90', flame: '255, 140, 60', ring: '230, 230, 240', confetti: '255, 255, 255' };
const hexRgb = (h) => { const n = parseInt(String(h).slice(1, 7), 16); return `${n >> 16 & 255}, ${n >> 8 & 255}, ${n & 255}`; };
function drawParticles() {
  const px = fxPx();
  for (const p of particles) {
    ctx.globalAlpha = Math.max(0, Math.min(1, p.life * 1.5));
    const GLOW = GLOW_OF[p.type];
    if (GLOW && !hardSave()) {
      // weicher Leuchtschein hinter funkelnden Effekten
      const r = Math.max(4, px * 3.2);
      const g = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, r);
      g.addColorStop(0, `rgba(${p.color ? hexRgb(p.color) : GLOW}, ${0.45 * ctx.globalAlpha})`);
      g.addColorStop(1, `rgba(${p.color ? hexRgb(p.color) : GLOW}, 0)`);
      ctx.fillStyle = g;
      const op = ctx.globalCompositeOperation;
      ctx.globalCompositeOperation = 'lighter';
      ctx.fillRect(p.x - r, p.y - r, r * 2, r * 2);
      ctx.globalCompositeOperation = op;
    }
    if (p.type === 'heart') {
      // aus klein aufploppen, dann sanft ausblenden
      const pop = p.life > 0.9 ? 0.5 + (1 - p.life) * 5 : p.life > 0.8 ? 1 + (p.life - 0.8) * 2 : 1;
      ctx.globalAlpha = Math.max(0, Math.min(1, p.life * 2));
      drawSmall(HEART, p.x, p.y, Math.max(1, Math.round(px * pop)));
    }
    else if (p.type === 'star') {
      // funkeln: abwechselnd Plus und Kreuz, mit weißem Kern
      const twinkle = Math.floor(p.life * 14 + (p.seed || 0)) % 2;
      drawSmall(twinkle ? CHAR.props.STAR : ['i.i', '.I.', 'i.i'], p.x, p.y, px);
    } else if (p.type === 'ring') {
      ctx.strokeStyle = `rgba(232, 234, 240, ${0.6 * p.life})`;
      ctx.lineWidth = Math.max(1, px * 0.55);
      ctx.beginPath();
      ctx.ellipse(p.x, p.y, p.r * Math.max(0.8, SIZE), p.r * 0.6 * Math.max(0.8, SIZE), 0, 0, Math.PI * 2);
      ctx.stroke();
    } else if (p.type === 'cloud') {
      const g = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, p.r);
      const tc = p.tint || '240, 242, 248';
      g.addColorStop(0, `rgba(${tc}, ${0.55 * p.life})`);
      g.addColorStop(1, `rgba(${tc}, 0)`);
      ctx.fillStyle = g;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
      ctx.fill();
    } else if (p.type === 'ember') {
      const q = Math.max(2, Math.round(px * 0.8));
      ctx.globalAlpha = Math.max(0, Math.min(1, p.life * 2));
      ctx.fillStyle = p.color;
      ctx.fillRect(Math.round(p.x), Math.round(p.y), q, q);
    } else if (p.type === 'wisp') {
      // einzelne graue Pixel, aufs Raster gesetzt: wirkt wie gezeichnet
      const q = Math.max(2, Math.round(p.px));
      ctx.globalAlpha = Math.max(0, Math.min(1, p.life * 1.6));
      ctx.fillStyle = p.color || '#949494';
      ctx.fillRect(Math.round(p.x / q) * q, Math.round(p.y / q) * q, q, q);
    } else if (p.type === 'smoke') {
      // weiche, runde Rauchwölkchen: werden größer und lösen sich sanft auf
      const r = Math.max(1, px * (0.7 + (1 - p.life) * 2.4) * (p.big || 1));
      ctx.fillStyle = `rgba(230, 233, 240, ${(p.exhaled ? 0.3 : 0.34) * Math.min(1, p.life * 1.3)})`;
      ctx.beginPath();
      ctx.arc(p.x + Math.sin(p.life * 6 + p.seed) * 2.5, p.y, r, 0, Math.PI * 2);
      ctx.fill();
    } else if (p.type === 'flame') {
      // gelb → orange → rot, wird kleiner
      const hue = 50 - (1 - p.life) * 45;
      ctx.fillStyle = `hsla(${hue}, 100%, ${55 + p.life * 10}%, ${Math.min(1, p.life * 1.4)})`;
      const q = Math.max(2, Math.round(px * (0.8 + p.life * 1.6)));
      ctx.fillRect(Math.round(p.x), Math.round(p.y), q, q);
    } else if (p.type === 'spark') {
      // Zickzack-Blitz nach außen
      ctx.strokeStyle = Math.floor(p.seed + p.life * 20) % 2 ? '#ffffff' : '#8fe3ff';
      ctx.lineWidth = Math.max(1, px * 0.8);
      ctx.beginPath();
      let x = p.x;
      let y = p.y;
      ctx.moveTo(x, y);
      for (let i = 1; i <= 3; i++) {
        x += Math.cos(p.a) * 4 * px + (i % 2 ? 1 : -1) * 2 * px;
        y += Math.sin(p.a) * 4 * px + (i % 2 ? -1 : 1) * 2 * px;
        ctx.lineTo(x, y);
      }
      ctx.stroke();
    } else if (p.type === 'rainbow') {
      ctx.fillStyle = `hsl(${(p.hue + p.life * 200) % 360}, 95%, 62%)`;
      const q = Math.max(2, Math.round(px * 1.5 * p.life + 1));
      ctx.fillRect(Math.round(p.x), Math.round(p.y), q, q);
    } else if (p.type === 'bang') {
      const popBang = p.life > 0.85 ? 1.4 - (1 - p.life) * 2.6 : 1; // springt kurz groß auf
      ctx.font = `bold ${Math.max(9, Math.round(18 * Math.min(1.5, SIZE) * popBang))}px "Segoe UI", sans-serif`;
      ctx.lineWidth = 3;
      ctx.strokeStyle = '#ffffff';
      ctx.fillStyle = '#d4471c';
      ctx.strokeText('!', p.x, p.y);
      ctx.fillText('!', p.x, p.y);
    } else if (p.type === 'confetti') {
      // drei Formen: Streifen (dreht sich), Quadrat, Kringel
      ctx.fillStyle = p.color;
      const turn = Math.sin(p.life * 30 + (p.seed || 0));
      if (p.shape === 0) ctx.fillRect(Math.round(p.x), Math.round(p.y), Math.max(1, Math.round((px + 1) * Math.abs(turn))), px * 2);
      else if (p.shape === 1) ctx.fillRect(Math.round(p.x), Math.round(p.y), px + 1, px + 1);
      else { ctx.fillRect(Math.round(p.x), Math.round(p.y), px, px); ctx.fillRect(Math.round(p.x + px * (turn > 0 ? 1 : -1)), Math.round(p.y + px), px, px); }
    } else if (p.type === 'gold') {
      ctx.fillStyle = Math.floor(p.life * 20 + p.seed) % 3 ? '#f2cf63' : '#fff4c4';
      const q = Math.max(1, Math.round(px * 0.7));
      ctx.fillRect(Math.round(p.x), Math.round(p.y), q, q);
    } else if (p.type === 'glint') {
      // kleines Funkeln: Plus, das aufblitzt und vergeht
      const q = Math.max(1, Math.round(px * 0.6));
      const k = Math.sin(p.life * Math.PI);
      ctx.globalAlpha = k;
      ctx.fillStyle = p.color || '#ffffff';
      ctx.fillRect(Math.round(p.x - q), Math.round(p.y), q * 3, q);
      ctx.fillRect(Math.round(p.x), Math.round(p.y - q), q, q * 3);
    } else if (p.type === 'diamond' || p.type === 'crystal') {
      // Raute: Diamant weiß-hellblau gefüllt, Kristall nur als Umriss und dreht sich
      const r = Math.max(2, px * (p.type === 'diamond' ? 1.6 : 2.2));
      const rot = p.type === 'crystal' ? p.life * 3 + p.seed : 0;
      ctx.save();
      ctx.translate(p.x, p.y);
      ctx.rotate(rot);
      ctx.beginPath(); ctx.moveTo(0, -r); ctx.lineTo(r * 0.65, 0); ctx.lineTo(0, r); ctx.lineTo(-r * 0.65, 0); ctx.closePath();
      if (p.type === 'diamond') { ctx.fillStyle = '#e8f8ff'; ctx.fill(); ctx.strokeStyle = '#7fd3ff'; ctx.lineWidth = 1; ctx.stroke(); }
      else { ctx.strokeStyle = 'rgba(170, 230, 255, 0.95)'; ctx.lineWidth = 1; ctx.stroke(); }
      ctx.restore();
    } else if (p.type === 'bokeh') {
      const g = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, p.r);
      g.addColorStop(0, `hsla(${p.hue}, 90%, 80%, ${0.45 * p.life})`);
      g.addColorStop(1, `hsla(${p.hue}, 90%, 80%, 0)`);
      ctx.fillStyle = g;
      ctx.beginPath(); ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2); ctx.fill();
    } else if (p.type === 'bubble') {
      ctx.strokeStyle = 'rgba(255, 255, 255, 0.85)';
      ctx.lineWidth = 1;
      const q = Math.max(2, Math.round(px * 0.9));
      ctx.strokeRect(Math.round(p.x) + 0.5, Math.round(p.y) + 0.5, q, q);
    } else if (p.type === 'fizz') {
      ctx.fillStyle = 'rgba(255, 255, 255, 0.9)';
      const q = Math.max(2, Math.round(px * 0.8));
      ctx.fillRect(Math.round(p.x), Math.round(p.y), q, q);
    } else if (p.type === 'steam') {
      ctx.fillStyle = `rgba(235, 228, 220, ${0.55 * p.life})`;
      const s = Math.max(1, Math.round(px * (1.6 - p.life)));
      ctx.fillRect(Math.round(p.x + Math.sin(p.life * 9) * 2), Math.round(p.y), s, s);
    } else if (p.type === 'food') {
      // dreht sich im Flug ein wenig (abwechselnd gespiegelt) und wirft einen kleinen Glanz
      // doppelt so groß, mit hellem Schein dahinter, damit man es gut sieht
      const rows = CHAR.props[p.food];
      const fp = px * 2;
      const w = rows[0].length * fp, h = rows.length * fp;
      const g = ctx.createRadialGradient(p.x, p.y - h / 2, 0, p.x, p.y - h / 2, Math.max(w, h));
      g.addColorStop(0, 'rgba(255, 250, 220, 0.45)');
      g.addColorStop(1, 'rgba(255, 250, 220, 0)');
      ctx.fillStyle = g;
      ctx.fillRect(p.x - w, p.y - h * 1.5, w * 2, h * 2);
      const flipRows = Math.floor(p.spin) % 2 ? rows.map((r) => [...r].reverse().join('')) : rows;
      drawSmall(flipRows, p.x - w / 2, p.y - h, fp);
    } else if (p.type === 'peel') {
      drawSmall(CHAR.props.PEEL, p.x, p.y, px * 2);
    } else if (p.type === 'crumb') {
      ctx.fillStyle = p.color;
      ctx.globalAlpha = Math.max(0, p.life);
      ctx.fillRect(Math.round(p.x), Math.round(p.y), Math.max(1, px - 1), Math.max(1, px - 1));
      ctx.globalAlpha = 1;
    } else if (p.type === 'bat') {
      const wings = Math.floor(p.life * 40) % 2 ? ['k...k', 'kkkkk', '.kkk.'] : ['.....', 'kkkkk', 'k.k.k'];
      drawSmall(wings, p.x, p.y + Math.sin(p.life * 25) * 3, px);
    } else if (p.type === 'rain') {
      ctx.fillStyle = 'rgba(159, 208, 255, .8)';
      ctx.fillRect(Math.round(p.x), Math.round(p.y), Math.max(1, Math.round(px / 2)), px * 3);
    } else if (p.type === 'snow') {
      ctx.fillStyle = '#ffffff';
      ctx.fillRect(Math.round(p.x), Math.round(p.y), px, px);
    } else if (p.type === 'dust') {
      const size = Math.round((2 + (1 - p.life) * 4) * Math.min(1, SIZE + 0.3));
      ctx.fillStyle = '#e9dcc6';
      ctx.fillRect(Math.round(p.x), Math.round(p.y), size, size);
    } else {
      ctx.fillStyle = '#ffe28a';
      ctx.fillRect(Math.round(p.x), Math.round(p.y), px + 1, px + 1);
    }
  }
  ctx.globalAlpha = 1;
}

// ---------- Mini-Claude denkt mit (Claude-Fenster ist vorne) ----------
function drawThinking(t) {
  const px = fxPx();
  const cx = duck.x + DW / 2;
  const y = duck.y - px * 5;
  for (let i = 0; i < 3; i++) {
    const on = Math.floor(t / 280) % 3 === i;
    ctx.fillStyle = on ? '#ffffff' : 'rgba(255, 255, 255, .45)';
    const lift = on ? px : 0;
    ctx.fillRect(Math.round(cx + (i - 1) * px * 3 - px), Math.round(y - lift), px * 2, px * 2);
  }
}

// ---------- Extras: Jahreszeiten, Geburtstag ----------
function todayParts() {
  const d = new Date();
  return { day: d.getDate(), month: d.getMonth() + 1 };
}
function isBirthday() {
  if (!extras.geburtstag || !extras.geburtstagDatum) return false;
  const { day, month } = todayParts();
  const [bd, bm] = extras.geburtstagDatum.split('.').map(Number);
  return bd === day && bm === month;
}
const isNewYear = () => { const { day, month } = todayParts(); return (month === 12 && day === 31) || (month === 1 && day === 1); };
// Ostersonntag (anonymer gregorianischer Algorithmus); Hasenohren von Karfreitag bis Ostermontag
function easterSunday(year) {
  const a = year % 19, b = Math.floor(year / 100), c = year % 100, d = Math.floor(b / 4), e = b % 4;
  const f = Math.floor((b + 8) / 25), g = Math.floor((b - f + 1) / 3), h = (19 * a + b - d - g + 15) % 30;
  const i = Math.floor(c / 4), k = c % 4, l = (32 + 2 * e + 2 * i - h - k) % 7, m = Math.floor((a + 11 * h + 22 * l) / 451);
  const month = Math.floor((h + l - 7 * m + 114) / 31);
  const day = ((h + l - 7 * m + 114) % 31) + 1;
  return new Date(year, month - 1, day, 12);
}
function isEaster() {
  const today = new Date();
  today.setHours(12, 0, 0, 0);
  const diff = Math.round((today - easterSunday(today.getFullYear())) / 86400000);
  return diff >= -2 && diff <= 1;
}
const isHalloween = () => { const { day, month } = todayParts(); return month === 10 && day >= 24; };
// „Extras kurz zeigen“: nacheinander Mütze, Partyhut, Ostern, Halloween, Regen, Sonne (je 3 s)
const PREVIEW_PHASES = ['santa', 'lights', 'sparkler', 'party', 'valentine', 'spring', 'easter', 'summer', 'martin', 'halloween', 'snow', 'rain', 'sun'];
const PREVIEW_MS = PREVIEW_PHASES.length * 3000;
function previewPhase(t) {
  if (previewExtrasUntil <= t) return null;
  return PREVIEW_PHASES[Math.min(PREVIEW_PHASES.length - 1, Math.floor((t - (previewExtrasUntil - PREVIEW_MS)) / 3000))];
}
function activeHat(t) {
  const phase = previewPhase(t);
  if (phase === 'santa') return 'SANTA';
  if (phase === 'party') return 'PARTY';
  if (phase === 'easter') return 'EARS';
  if (phase === 'halloween') return 'PUMPKIN';
  if (phase) return null;
  // selbst gewähltes Zubehör aus dem Geschenk geht vor Feiertags-Hüten
  if (accessory && CHAR.props[accessory] && !SPECIAL_ACCESSORIES.has(accessory)) return accessory;
  if (extras.silvester && isNewYear()) return 'PARTY';
  if (isBirthday()) return 'PARTY';
  if (extras.weihnachten && todayParts().month === 12) return 'SANTA';
  if (extras.ostern !== false && isEaster()) return 'EARS';
  if (extras.halloween !== false && isHalloween()) return 'PUMPKIN';
  if (duck.state === 'sleep' && late()) return 'NIGHTCAP'; // nachts mit Schlafmütze
  if (pcReact && lateNight()) return 'NIGHTCAP'; // nach Mitternacht auch wach mit Schlafmütze
  if (outfitsOn() && hour() >= 22) return 'NIGHTCAP'; // Uhrzeit-Outfit: abends schon mit Schlafmütze
  if (seasonOn('spring')) return 'WREATH'; // Frühling: Blumenkranz (nur ohne anderen Hut)
  return null;
}
// ---------- Saison-Teile und Uhrzeit-Outfits ----------
// Lichterkette (Dezember bis 6. Januar), Wunderkerze und Feuerwerk (Silvester), Herzen (Valentinstag),
// Blumenkranz (Frühling), Sonnenblume (Sommer), Martinslaterne (November, abends)
const outfitsOn = () => extras.outfits !== false;
function seasonOn(what) {
  const phase = previewPhase(now());
  if (phase) return phase === what;
  if (extras.saison === false) return false;
  const { day, month } = todayParts(), h = hour();
  const md = month * 100 + day;
  if (what === 'lights') return month === 12 || md <= 106;
  if (what === 'sparkler') return (md === 1231 && h >= 18) || (md === 101 && h < 3);
  if (what === 'fireworks') return (md === 1231 && h >= 23.95) || (md === 101 && h < 0.5);
  if (what === 'valentine') return md === 214;
  if (what === 'spring') return md >= 320 && md <= 531 && !isEaster();
  if (what === 'summer') return md >= 621 && md <= 831;
  if (what === 'martin') return month === 11 && day <= 11 && (h >= 16.5 || h < 1);
  return false;
}
// Punkt neben der Körperkante auf Handhöhe (wie beim Wasserglas): dort hält sie Dinge
function handSpot(w, h) {
  const mug = ANCHORS.mug || [-9, Math.round(HEIGHT * 0.45)];
  const y = Math.min(FRAMES.idle.length - 1, mug[1] + PM + Math.round(h / 2));
  const edge = (FRAMES.idle[y] || '').search(/[^.]/);
  return [edge >= 0 ? edge - w + 2 * PM : mug[0] + PM, mug[1] + PM];
}
const LIGHT_COLORS = ['#ff4a4a', '#ffd23a', '#4ad16a', '#4aa8ff', '#ff7ad9'];
// Lichterkette: hängt in einem Bogen über den Bauch, die Lämpchen blinken nacheinander
function drawFairyLights(t, frame, flip, offY) {
  if (halsItem || duck.state === 'sleep') return;
  const eh = EYE.pattern.length;
  const y0 = Math.max(...EYE.positions.map(([, ey]) => ey)) + eh + Math.round(eh * 1.1) + offY;
  const line = frame[Math.min(frame.length - 1, Math.max(0, y0))] || '';
  const first = line.search(/[^.]/), last = line.length - 1 - [...line].reverse().join('').search(/[^.]/);
  if (first < 0 || last - first < 6 * PM) return;
  const sag = Math.max(2, Math.round((last - first) * 0.12));
  const pts = [];
  for (let x = first + PM; x <= last - PM; x++) {
    const k = (x - first) / (last - first);
    pts.push([x, y0 + Math.round(Math.sin(k * Math.PI) * sag)]);
  }
  sctx.fillStyle = '#2d3a2a';
  for (const [x, y] of pts) sctx.fillRect(PAD + (flip ? WIDTH - 1 - x : x), PAD + y, 1, Math.max(1, PM >> 1));
  const step = Math.max(3, 3 * PM), tick = Math.floor(t / 450);
  for (let i = 0, n = 0; i < pts.length; i += step, n++) {
    const [x, y] = pts[i];
    const on = hardSave() || (n + tick) % 3 !== 0;
    sctx.fillStyle = on ? LIGHT_COLORS[n % LIGHT_COLORS.length] : '#5a5a60';
    const q = Math.max(2, PM + 1);
    sctx.fillRect(PAD + (flip ? WIDTH - 1 - x - q + 1 : x) - (q >> 1) + 1, PAD + y + 1, q, q);
  }
}
// Wunderkerze in der Hand: Funken sprühen von der Spitze
const SPARKLER = ['..I..', '.III.', '..I..', '..j..', '..j..', '..j..', '..j..', '..j..', '..j..'];
const sparklerAt = { x: 0, y: 0, ok: false };
function drawSparkler(t, flip) {
  const rows = upscale(lit(SPARKLER));
  const [hx, hy] = handSpot(rows[0].length, rows.length);
  const top = hy - rows.length + 4 * PM;
  paint(rows, hx, top, flip, Math.floor(t / 90) % 2 ? null : { I: 'i' });
  const col = hx + Math.floor(rows[0].length / 2);
  const p = gridPoint(flip ? WIDTH - 1 - col : col, top + PM);
  sparklerAt.x = p.x; sparklerAt.y = p.y; sparklerAt.ok = true;
}
// Sonnenblume im Topf neben der Figur (Sommer, nur ohne Begleiter)
const WREATH = ['.g.a.i.g.', 'gIgaIaiIg', 'VVVVVVVVV'];
const SUNFLOWER = ['.i.iIi.i.', '.iIiIiIi.', 'iIiQQQiIi', '.iQQ_QQi.', 'iIiQQQiIi', '.iIiIiIi.', '.i.iIi.i.', '....V....', '.VV.V....', '..VVV....', '....V.VV.', '....VVV..', '....V....', '.XXXXXXX.', '.XyyyyyX.', '..XyyyX..', '..XXXXX..'];
// Laterne neben der Figur am Abend (im November die bunte Martinslaterne)
const LANTERN = ['...X...', '..XXX..', '.XXXXX.', '.XiIiX.', '.XIIIX.', '.XIIIX.', '.XiIiX.', '.XiiiX.', '.XXXXX.', '..XXX..'];
const MARTIN = ['....X....', '....X....', '..XXXXX..', '.XyyyyyX.', 'XyyiIiyyX', 'XyiIIIiyX', 'XyyiIiyyX', 'XQQQQQQQX', '.XQQQQQX.', '..XXXXX..'];
const lanternOn = () => extras.laterne !== false && (previewPhase(now()) === 'martin' || seasonOn('martin') || daylightTint() && daylightTint().night > 0.5);
let emberAcc = 0, nextFirework = 0;
function updateSeason(dt, t) {
  if (hardSave() || dnd()) return;
  // Funken der Wunderkerze
  if (seasonOn('sparkler') && sparklerAt.ok && duck.state !== 'sleep') {
    emberAcc += dt * 40;
    while (emberAcc >= 1) {
      emberAcc--;
      const a = rand(0, Math.PI * 2), v = rand(20, 70);
      particles.push({ type: 'ember', x: sparklerAt.x, y: sparklerAt.y, vx: Math.cos(a) * v, vy: Math.sin(a) * v - 10, life: rand(0.3, 0.6), color: Math.random() < 0.5 ? '#fff4c4' : '#ffd04a' });
    }
  }
  // Feuerwerk um Mitternacht
  if (seasonOn('fireworks') && t > nextFirework) {
    nextFirework = t + rand(900, 2200);
    const cx = duck.x + DW / 2 + rand(-DW, DW), cy = duck.y - rand(40, 90) * Math.max(0.6, SIZE);
    const hue = Math.floor(rand(0, 360));
    for (let i = 0; i < 26; i++) {
      const a = (i / 26) * Math.PI * 2, v = rand(50, 80) * Math.max(0.6, SIZE);
      particles.push({ type: 'ember', x: cx, y: cy, vx: Math.cos(a) * v, vy: Math.sin(a) * v, life: rand(0.8, 1.2), color: `hsl(${hue + rand(-20, 20)}, 95%, 65%)` });
    }
    if (duck.state === 'idle' && !acting(t) && Math.random() < 0.3) duck.happyUntil = t + 800;
  }
  // Valentinstag: ab und zu steigt ein Herz auf
  if (seasonOn('valentine') && duck.state !== 'sleep' && Math.random() < dt / 8) spawn('heart', duck.x + rand(DW * 0.2, DW * 0.8), duck.y + DH * 0.2);
}
function drawSeason(t, frame, flip, offY) {
  sparklerAt.ok = false;
  if (seasonOn('lights')) drawFairyLights(t, frame, flip, offY);
  if (seasonOn('sparkler') && duck.state !== 'sleep' && !acting(t)) drawSparkler(t, flip);
  if (seasonOn('summer') && !buddyItem) paint(upscale(lit(SUNFLOWER)), WIDTH + PM, HEIGHT - SUNFLOWER.length * PM + 1, flip);
  // Uhrzeit-Outfit: morgens Kaffee in der Hand (Mokka ist selbst ein Kaffee)
  const h = hour();
  if (outfitsOn() && h >= 6 && h < 9.5 && CHAR.id !== 'mokka' && ANCHORS.mug && CHAR.props.MUG && duck.state !== 'sleep' && !acting(t) && !handItem && !isTyping(t) && !perch) {
    const [mx, my] = ANCHORS.mug;
    paint(CHAR.props.MUG, mx, my, flip, CHAR.mug ? { '=': CHAR.mug[0], '#': CHAR.mug[1] } : null);
    for (let i = 0; i < 2; i++) {
      const k = ((t / 420 + i * 2.1) % 4.2);
      if (k < 3.4) paint(upscale(lit(['&'])), mx + (2 + i * 3) * PM, my - (1 + Math.floor(k * 1.5)) * PM, flip);
    }
  }
}
let nextConfetti = 0;
// Halloween-Abend: ab und zu flattert eine Fledermaus vorbei
let nextBat = 0;
function updateHalloween(t) {
  const on = previewPhase(t) === 'halloween' || (extras.halloween !== false && isHalloween() && hour() >= 17);
  if (!on || t < nextBat || dnd() || hardSave()) return;
  nextBat = t + (previewPhase(t) ? 900 : rand(20000, 45000));
  const fromLeft = Math.random() < 0.5;
  particles.push({ type: 'bat', x: duck.x + (fromLeft ? -DW : DW * 2), y: duck.y - rand(10, 40) * Math.max(0.6, SIZE),
    vx: (fromLeft ? 1 : -1) * rand(70, 110), vy: rand(-12, 6), life: 1 });
}
// Kaffeetasse: Dampf steigt auf, morgens und beim schnellen Tippen kräftiger
let steamAcc = 0;
let fizzAcc = 0;


// ---------- Dosen-Extras: zerdrücken, Dosenturm, Feierabend; Spiegelbrille; Frost ----------
function crushCan(t) {
  squash(1.3, 0.56, 520); // knautscht zusammen …
  for (let i = 0; i < 8; i++) particles.push({ type: 'dust', x: duck.x + DW / 2 + rand(-DW / 2, DW / 2), y: duck.y + DH - 6, vx: rand(-60, 60), vy: rand(-40, -10), life: 1 });
  say('Knack!', 900);
  setTimeout(() => { squash(0.88, 1.14, 220); popTab(now()); }, 470); // … und ploppt wieder auf
}
const STACK_EVERY = 300;                 // alle 300 Tastenanschläge eine leere Dose mehr
const STACK_MAX = 6;
const todayKey = () => { const d = new Date(); return `${d.getFullYear()}-${d.getMonth() + 1}-${d.getDate()}`; };
const stack = (() => {
  try { const v = JSON.parse(localStorage.getItem('buddy-dosenturm') || 'null'); if (v && v.day === todayKey()) return v; } catch (e) { /* egal */ }
  return { day: todayKey(), keys: 0 };
})();
function countStackKey() {
  if (stack.day !== todayKey()) { stack.day = todayKey(); stack.keys = 0; }
  const before = Math.floor(stack.keys / STACK_EVERY);
  stack.keys++;
  if (stack.keys % 25 === 0) { try { localStorage.setItem('buddy-dosenturm', JSON.stringify(stack)); } catch (e) { /* egal */ } }
  if (CHAR.fizzy && PM > 1 && Math.floor(stack.keys / STACK_EVERY) > before && before < STACK_MAX) { sparkle(3); say(`Dose ${before + 1} leer!`, 1600); }
}
function drawCanStack(flip) {
  if (!CHAR.fizzy || PM === 1 || stack.day !== todayKey()) return;
  const n = Math.min(STACK_MAX, Math.floor(stack.keys / STACK_EVERY));
  if (!n) return;
  const name = CHAR.id === 'orangi' ? 'STACKCAN_O' : 'STACKCAN_M';
  const rows = CHAR.props[name];
  const w = rows[0].length, h = rows.length;
  for (let i = 0; i < n; i++) {
    const col = i % 2, row = Math.floor(i / 2);
    paint(rows, -3 - (2 - col) * w + (row % 2 ? Math.round(w / 2) * 0 : 0), HEIGHT - (row + 1) * h + 1, flip);
  }
}
let feierabendDay = (() => { try { return localStorage.getItem('buddy-feierabend') || ''; } catch (e) { return ''; } })();
const startedAt = new Date();
function checkFeierabend(t) {
  const h = hour();
  if (h < 18 || h >= 23 || feierabendDay === todayKey() || dnd() || calmNow() || duck.state === 'sleep' || duck.dragging || acting(t)) return;
  // nur wenn die Figur schon vor 18 Uhr lief (wer abends erst einschaltet, hat keinen Feierabend)
  const sameDay = startedAt.toDateString() === new Date().toDateString();
  if (!sameDay || startedAt.getHours() >= 18) { feierabendDay = todayKey(); return; }
  feierabendDay = todayKey();
  try { localStorage.setItem('buddy-feierabend', feierabendDay); } catch (e) { /* egal */ }
  say(CHAR.fizzy ? 'Pssst … Feierabend! 🍻' : 'Feierabend! 🎉', 3500);
  react('cheer', t); // Dosen: Lasche springt dabei auf
}
function drawMirrorShades(t, flip, eyeDy = 0) {
  // Gläser genau über den Augen der Figur (passt zu jeder Augengröße), dunkler Rahmen, wandernde Spiegelung
  const ew = EYE.pattern[0].length, eh = EYE.pattern.length;
  const xs = EYE.positions.map(([x]) => x);
  const y0 = EYE.positions[0][1] + eyeDy - 1;
  const left = Math.min(...xs) - 1, right = Math.max(...xs) + ew;
  const span = right - left + 1;
  const sweep = ((t / 1400) % 2.6) * span - span * 0.5;
  const put = (x, y, color) => { sctx.fillStyle = color; sctx.fillRect(PAD + (flip ? WIDTH - 1 - x : x), PAD + y, 1, 1); };
  for (let x = left; x <= right; x++) put(x, y0, '#14161c');                    // Bügel oben durchgehend
  for (const ex of xs) {
    for (let y = y0 + 1; y <= y0 + eh + 1; y++) {
      for (let x = ex - 1; x <= ex + ew; x++) {
        const edge = x === ex - 1 || x === ex + ew || y === y0 + eh + 1;
        if (edge) { put(x, y, '#14161c'); continue; }
        const k = (y - y0) / (eh + 1);
        let color = k < 0.45 ? '#41609a' : '#253352';                              // Verlauf: oben heller
        const d = Math.abs((x - left) + (y - y0) - sweep);
        if (d < 1.1) color = d < 0.55 ? '#f4fbff' : '#a8d4ff';                   // Spiegelung
        put(x, y, color);
      }
    }
  }
}

const frostEdges = new WeakMap();
function drawFrost(t, frame, flip) {
  if (effectItem !== 'FROST') return;
  let edges = frostEdges.get(frame);
  if (!edges) {
    edges = [];
    const at = (x, y) => (frame[y] && frame[y][x]) || '.';
    for (let y = 0; y < frame.length; y++) for (let x = 0; x < frame[y].length; x++) {
      if (at(x, y) === '.') continue;
      if (at(x, y - 1) === '.') edges.push([x, y, 'top']);
      else if (at(x - 1, y) === '.' || at(x + 1, y) === '.') { if ((x * 7 + y * 3) % 3 === 0) edges.push([x, y, 'side']); }
      if (at(x, y + 1) === '.' && y < frame.length - 3 && (x * 5 + y) % 4 === 0) edges.push([x, y + 1, 'icicle']);
      if (PM > 1 && (((x * 73856093) ^ (y * 19349663)) >>> 0) % 23 === 0) edges.push([x, y, 'speck']); // beschlagenes, vereistes Blech
    }
    frostEdges.set(frame, edges);
  }
  const k = PM; // auf fein gezeichneten Figuren etwas dicker
  for (const [x, y, kind] of edges) {
    const px = PAD + (flip ? WIDTH - 1 - x : x);
    if (kind === 'top') { sctx.fillStyle = 'rgba(176, 222, 255, 0.95)'; sctx.fillRect(px, PAD + y, 1, Math.max(1, Math.round(k * 0.7))); sctx.fillStyle = 'rgba(255, 255, 255, 0.95)'; sctx.fillRect(px, PAD + y, 1, 1); }
    else if (kind === 'speck') { sctx.fillStyle = 'rgba(235, 247, 255, 0.7)'; sctx.fillRect(px, PAD + y, 1, 1); }
    else if (kind === 'side') { sctx.fillStyle = 'rgba(160, 210, 250, 0.75)'; sctx.fillRect(px, PAD + y, 1, Math.max(1, k - 1)); }
    else {
      const len = 1 + ((x + y) % 3) * Math.max(1, Math.round(k * 0.7));
      sctx.fillStyle = 'rgba(150, 205, 250, 0.9)'; sctx.fillRect(px, PAD + y, Math.max(1, k - 1), len);
      sctx.fillStyle = 'rgba(255, 255, 255, 0.9)'; sctx.fillRect(px, PAD + y, 1, 1);
    }
  }
}
// Farbvarianten mit Extra: Gold glänzt, Mitternacht hat funkelnde Sterne auf dem Körper
function drawColorFx(t, frame, flip) {
  const farbe = CONFIG.farbe;
  if (CHAR.sorte || (farbe !== 'gold' && farbe !== 'mitternacht') || hardSave()) return;
  const slot = Math.floor(t / 650);
  const k = (t % 650) / 650;
  const alpha = Math.sin(k * Math.PI);
  const count = farbe === 'mitternacht' ? 3 : 1;
  for (let i = 0; i < count; i++) {
    // fester Zufall je Zeitfenster, damit das Funkeln nicht flackert
    let seed = (slot * 7919 + i * 104729) % 2147483647;
    const rnd = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
    for (let tries = 0; tries < 12; tries++) {
      const y = Math.floor(rnd() * frame.length);
      const x = Math.floor(rnd() * WIDTH);
      const ch = frame[y] && frame[y][x];
      if (!ch || ch === '.' || ch === 'E' || ch === 'e' || ch === 'X' || ch === 'x') continue;
      const px = PAD + (flip ? WIDTH - 1 - x : x), py = PAD + y;
      sctx.fillStyle = farbe === 'gold' ? `rgba(255, 250, 220, ${alpha})` : `rgba(235, 240, 255, ${alpha * 0.9})`;
      sctx.fillRect(px, py, 1, 1);
      if (farbe === 'gold' && alpha > 0.6) { sctx.fillStyle = `rgba(255, 245, 200, ${alpha * 0.6})`; sctx.fillRect(px - 1, py, 3, 1); sctx.fillRect(px, py - 1, 1, 3); }
      break;
    }
  }
}
// Dosen: Kondenstropfen laufen ab und zu am Blech herunter, beim Erschrecken/Freuen springt die Lasche auf
const canFx = { drops: [], nextDrop: 0, tabUntil: 0 };
function updateCanFx(dt, t) {
  if (!CHAR.fizzy || PM === 1) { canFx.drops.length = 0; return; }
  if (!hardSave() && t > canFx.nextDrop && canFx.drops.length < 3) {
    canFx.nextDrop = t + rand(2500, 7000);
    canFx.drops.push({ x: Math.round(rand(3, WIDTH - 4)), y: rand(HEIGHT * 0.15, HEIGHT * 0.45), v: rand(5, 10), pauseUntil: 0 });
  }
  for (const d of canFx.drops) {
    if (t < d.pauseUntil) continue;
    d.y += d.v * dt;
    if (Math.random() < dt * 0.6) d.pauseUntil = t + rand(200, 900); // Tropfen bleibt kurz hängen
  }
  canFx.drops = canFx.drops.filter((d) => d.y < HEIGHT - 6);
}
function popTab(t) {
  if (!CHAR.fizzy || PM === 1) return;
  canFx.tabUntil = t + 800;
  const [fc, fr] = ANCHORS.fizz || [11.5, 2];
  for (let i = 0; i < 10; i++) particles.push({ type: 'fizz', x: duck.x + (isFlipped() ? WIDTH - fc : fc) * SCALE, y: duck.y + fr * SCALE, vx: rand(-40, 40), vy: rand(-120, -60), life: 1 });
}
function drawCanFx(t, flip) {
  if (!CHAR.fizzy || PM === 1) return;
  const col = (x) => PAD + (flip ? WIDTH - 1 - x : x);
  for (const d of canFx.drops) {
    const y = Math.round(d.y);
    sctx.fillStyle = 'rgba(235, 246, 255, 0.35)';
    sctx.fillRect(col(d.x), PAD + y - 4, 2, 4);           // nasse Spur
    sctx.fillStyle = 'rgba(245, 252, 255, 0.95)';
    sctx.fillRect(col(d.x), PAD + y, 2, 2);               // Tropfen
    sctx.fillStyle = 'rgba(120, 150, 180, 0.55)';
    sctx.fillRect(col(d.x), PAD + y + 2, 2, 1);           // Schatten unten am Tropfen
  }
  if (t < canFx.tabUntil) {
    // Lasche steht hoch
    const [fc, fr] = ANCHORS.fizz || [11.5, 2];
    sctx.fillStyle = '#d7dbe0';
    sctx.fillRect(col(Math.round(fc) + (flip ? 2 : -2)) - 0, PAD + Math.round(fr) - 4, 5, 2);
    sctx.fillStyle = '#8f959c';
    sctx.fillRect(col(Math.round(fc) + (flip ? 2 : -2)), PAD + Math.round(fr) - 2, 5, 1);
  }
}
function updateSteam(dt, t) {
  updateCanFx(dt, t);
  checkFeierabend(t);
  if (CHAR.fizzy && !hardSave() && duck.state !== 'sleep' && keyTimes.length > 2) {
    // Energydose sprudelt: kleine Bläschen aus der Lasche, je schneller getippt, desto mehr
    fizzAcc += dt * Math.min(12, keyTimes.length * 1.5);
    while (fizzAcc >= 1) {
      fizzAcc--;
      const [fc, fr] = ANCHORS.fizz || [11.5, 2];
      particles.push({ type: 'fizz', x: duck.x + (isFlipped() ? WIDTH - fc : fc) * SCALE, y: duck.y + fr * SCALE, vx: rand(-14, 14), vy: rand(-70, -40), life: 1 });
    }
  }
  if (!CHAR.steams || hardSave() || duck.state === 'sleep') return;
  const morning = hour() >= 5 && hour() < 11;
  steamAcc += dt * (0.8 + (morning ? 1.6 : 0) + Math.min(3, keyTimes.length * 0.4));
  while (steamAcc >= 1) {
    steamAcc--;
    particles.push({ type: 'steam', x: duck.x + DW * rand(0.3, 0.6), y: duck.y + DH * 0.35, vx: rand(-6, 6), vy: rand(-28, -18), life: 1 });
  }
}
function updateExtras(t, dt = 0.05) {
  updateHalloween(t);
  updateSeason(dt, t);
  updateSteam(dt, t);
  const party = previewPhase(t) === 'party' || isBirthday() || (extras.silvester && isNewYear());
  if (!party || t < nextConfetti || dnd()) return;
  nextConfetti = t + (previewPhase(t) ? 1200 : rand(15000, 30000));
  for (let i = 0; i < 14; i++) spawn('confetti', duck.x + rand(-DW * 0.3, DW * 1.3), duck.y - rand(10, 40) * Math.max(0.5, SIZE));
}

// ---------- Wetter (Open-Meteo, vom Hauptprozess geholt) ----------
const wCode = () => (weather && extras.wetter ? weather.code : -1);
// neue Wetterdaten haben rainNow/snowNow (gemessener Niederschlag); alte nur den Code
const measured = () => weather && typeof weather.rainNow === 'boolean';
const rainy = () => {
  if (previewPhase(now()) === 'rain') return true;
  if (!weather || !extras.wetter) return false;
  if (measured()) return weather.rainNow || weather.storm;
  const c = wCode(); return (c >= 51 && c <= 67) || (c >= 80 && c <= 82) || c >= 95;
};
const snowy = () => {
  if (!weather || !extras.wetter) return false;
  if (measured()) return weather.snowNow;
  const c = wCode(); return (c >= 71 && c <= 77) || c === 85 || c === 86;
};
const sunny = () => (weather && extras.wetter && weather.isDay && wCode() <= 1 && weather.temp >= 22) || previewPhase(now()) === 'sun';
// Schnee im Winter: Dezember bis Februar ist jeder dritte Tag ein Schneetag (auch ohne Wetter-Ort)
function winterSnow() {
  if (previewPhase(now()) === 'snow') return true;
  if (extras.winterschnee === false) return false;
  const d = new Date();
  const m = d.getMonth() + 1;
  if (m !== 12 && m > 2) return false;
  return Math.floor((d.getTime() - d.getTimezoneOffset() * 60000) / 86400000) % 3 === 0;
}
const snowFalls = () => snowy() || winterSnow();
const weatherFalling = () => rainy() || snowFalls();
let dropAcc = 0;
function updateWeather(dt, t) {
  if (!weatherFalling() || hardSave() || (duck.state === 'sleep' && energy >= 2)) return;
  dropAcc += dt * (energy >= 2 ? 6 : snowFalls() ? 10 : 22);
  while (dropAcc >= 1) {
    dropAcc--;
    const x = duck.x + rand(-DW * 0.8, DW * 1.8);
    particles.push(snowFalls()
      ? { type: 'snow', x, y: duck.y - rand(30, 70) * Math.max(0.6, SIZE), vx: rand(-12, 12), vy: rand(25, 45), life: 1 }
      : { type: 'rain', x, y: duck.y - rand(30, 70) * Math.max(0.6, SIZE), vx: -20, vy: rand(260, 340), life: 1 });
  }
  // Gewitter: ab und zu erschrecken
  if ((measured() ? weather.storm : wCode() >= 95) && duck.state !== 'sleep' && Math.random() < dt / 45) react('startle', t);
  // Frost: ab und zu schütteln
  if (weather && extras.wetter && weather.temp <= 0 && duck.state === 'idle' && !acting(t) && Math.random() < dt / 20) startAction('shake', t);
}

// kleine Pixel-Temperatur links neben der Figur
const DIGITS = {
  0: ['111', '101', '101', '101', '111'], 1: ['010', '110', '010', '010', '111'],
  2: ['111', '001', '111', '100', '111'], 3: ['111', '001', '111', '001', '111'],
  4: ['101', '101', '111', '001', '001'], 5: ['111', '100', '111', '001', '111'],
  6: ['111', '100', '111', '101', '111'], 7: ['111', '001', '010', '010', '010'],
  8: ['111', '101', '111', '101', '111'], 9: ['111', '101', '111', '001', '111'],
  '-': ['000', '000', '111', '000', '000'], '°': ['11', '11', '00', '00', '00'],
  '%': ['101', '001', '010', '100', '101'], ' ': ['0', '0', '0', '0', '0'],
};
function weatherIcon(code) {
  if (measured()) {
    if (weather.storm) return 'storm';
    if (weather.snowNow) return 'snow';
    if (weather.rainNow) return 'rain';
    return (weather.cloud ?? 0) >= 40 ? 'cloud' : 'sun';
  }
  if (code >= 95) return 'storm';
  if ((code >= 71 && code <= 77) || code === 85 || code === 86) return 'snow';
  if (code >= 51) return 'rain';
  if (code >= 2) return 'cloud';
  return 'sun';
}
function drawTemperature() {
  if (!weather || !extras.wetter || !extras.temperatur) return;
  // mit Regenrisiko, sobald es nennenswert ist (z. B. „12° 40%“)
  const prob = typeof weather.prob === 'number' && weather.prob >= 10 ? ` ${Math.round(weather.prob)}%` : '';
  const text = `${Math.round(weather.temp)}°${prob}`;
  const px = Math.max(2, Math.round(2 * Math.min(1.5, SIZE + 0.25)));
  const icon = DuckSprites.WEATHER_ICONS[weatherIcon(weather.code)];
  const glyphs = [...text].map((ch) => DIGITS[ch]).filter(Boolean);
  const textW = glyphs.reduce((sum, g) => sum + (g[0].length + 1) * px, -px);
  const iconW = 7 * Math.max(1, px - 1);
  const pad = px * 2;
  const w = pad + iconW + px * 2 + textW + pad;
  const h = Math.max(7 * Math.max(1, px - 1), 5 * px) + pad * 2;
  // links neben der Figur, auf halber Höhe (rechts, wenn links kein Platz ist)
  let x = duck.x - w - px * 3;
  if (x < view.x + 2) x = duck.x + DW + px * 3;
  x = Math.round(x);
  const y = Math.round(duck.y + DH * 0.45 - h / 2);
  ctx.fillStyle = 'rgba(24, 20, 26, .72)';
  ctx.fillRect(x + px, y, w - px * 2, h);
  ctx.fillRect(x, y + px, w, h - px * 2);
  drawSmall(icon, x + pad, y + (h - 7 * Math.max(1, px - 1)) / 2, Math.max(1, px - 1));
  let cx = x + pad + iconW + px * 2;
  const ty = y + (h - 5 * px) / 2;
  for (const g of glyphs) {
    g.forEach((line, r) => [...line].forEach((bit, c) => {
      if (bit !== '1') return;
      ctx.fillStyle = '#fffaf0';
      ctx.fillRect(Math.round(cx + c * px), Math.round(ty + r * px), px, px);
    }));
    cx += (g[0].length + 1) * px;
  }
}

// ---------- Mikrofon → Mund ----------
let micSeq = 0;
async function setMic(on) {
  if (on === mic.on) return;
  mic.on = on;
  const seq = ++micSeq;
  if (!on) {
    if (mic.stream) mic.stream.getTracks().forEach((tr) => tr.stop());
    if (mic.ac) mic.ac.close().catch(() => {});
    mic.stream = mic.analyser = mic.ac = null;
    mic.level = 0;
    return;
  }
  try {
    const stream = await navigator.mediaDevices.getUserMedia({
      audio: { echoCancellation: true, noiseSuppression: true, autoGainControl: true },
    });
    // inzwischen wieder aus- oder neu eingeschaltet: dieses Ergebnis verwerfen
    if (!mic.on || seq !== micSeq) return stream.getTracks().forEach((tr) => tr.stop());
    const ac = new AudioContext();
    mic.ac = ac;
    const analyser = ac.createAnalyser();
    analyser.fftSize = 1024;
    ac.createMediaStreamSource(stream).connect(analyser); // nur messen, nicht abspielen
    Object.assign(mic, { stream, analyser, data: new Float32Array(analyser.fftSize) });
  } catch (err) {
    mic.on = false;
    console.warn('Kein Mikrofon:', err.message);
  }
}

function updateMic() {
  if (!mic.analyser) return;
  mic.analyser.getFloatTimeDomainData(mic.data);
  let sum = 0;
  for (const v of mic.data) sum += v * v;
  const rms = Math.sqrt(sum / mic.data.length);
  mic.level = Math.max(rms, mic.level * 0.85); // schnell auf, langsam zu
}

// 0 = zu, 1 = halb offen, 2 = weit offen
function micMouth() {
  if (duck.dragging || !duck.onGround || duck.state === 'sleep' || dnd()) return 0;
  if (mic.level > 0.06) return 2;
  if (mic.level > 0.02) return 1;
  return 0;
}

// ---------- Reagiert auf Programme und Zeit am PC ----------
// appCat kommt aus main.js (Fenstertitel → code, video, musik, spiel, chat, meeting, office, browser, claude)
let lively = 'ruhig'; // ruhig | normal | lebhaft
const CALM_ACTIONS = new Set(['look', 'wink', 'yawn', 'stretch', 'coffee', 'wave', 'blink', 'water']); // im ruhigen Modus nur diese
let appCat = null, appSince = 0, appReact = true, pcReact = true, mouseReact = true;
const appSwitches = [];
const appState = { commitAt: 0, stretched: false, yawnAt: 0, pauseAt: 0, bedAt: 0, beat: -1, scratchAt: 0, lookAt: 0 };
const lateNight = () => hour() < 5; // nach Mitternacht
let appFull = false, autoRuhe = true;
let focus = null;   // Fokus-Timer: { phase: 'arbeit' | 'pause', until (Date.now), total, runde }
let drinkOn = true; // Trinken-Erinnerung: hebt alle 1–2 Stunden still ein Glas Wasser
const water = { nextAt: 0 };
const autoQuiet = () => autoRuhe && (appCat === 'meeting' || appFull); // Meeting oder Vollbild: still sitzen
const focusWork = () => Boolean(focus && focus.phase === 'arbeit' && focus.until > Date.now());
const calmNow = () => autoQuiet() || focusWork(); // keine Aktionen, kein Herumlaufen, keine Sprechblasen
const quietNow = () => (appReact && appCat === 'meeting') || calmNow(); // in Meetings keine Sprechblasen
function setApp(cat, full) {
  const t = now(), prev = appCat;
  appCat = cat;
  appFull = Boolean(full);
  if (calmNow()) duck.until = Math.min(duck.until, t + 500); // gleich ruhig hinsetzen
  if (appReact && duck.state !== 'sleep' && !dnd()) {
    if (prev === 'spiel' && cat !== 'spiel' && t - appSince > 5 * 60 * 1000) { react('cheer', t); say('Gewonnen? 🏆', 2600); }
    else if ((cat === 'meeting' || cat === 'claude') && prev !== cat) {
      startAction(CHAR.front ? 'wave' : 'hop', t); // winkt (in Meetings nur das, ganz leise)
      if (cat === 'claude') spawn('heart', duck.x + DW * 0.5, duck.y + DH * 0.1);
    }
  }
  appSince = t;
  kick();
}
function onAppSwitch() {
  const t = now();
  appSwitches.push(t);
  while (appSwitches.length && t - appSwitches[0] > 60 * 1000) appSwitches.shift();
  // sehr oft hin und her gewechselt: kratzt sich am Kopf
  if (appReact && appSwitches.length >= 10 && t > appState.scratchAt && duck.state !== 'sleep' && !dnd()) {
    appState.scratchAt = t + 10 * 60 * 1000;
    startAction('look', t);
    say('Wo warst du gerade? 🤔', 2400);
  }
}
function updateAppLife(dt, t) {
  if (dnd() || duck.state === 'sleep' || duck.dragging) return;
  // Zeiger ruht kurz auf der Figur: freut sich mit einem Herz
  if (mouseReact && hoverSince && t - hoverSince > 2000 && t > mouseFx.heartAt) {
    mouseFx.heartAt = t + 30 * 1000;
    duck.happyUntil = t + 1500;
    spawn('heart', duck.x + DW * 0.5, duck.y + DH * 0.1);
  }
  const busy = duck.action && acting(t);
  if (appReact) {
    if (appCat === 'code' && t - appSince > 45 * 60 * 1000 && t > appState.commitAt) { appState.commitAt = t + 40 * 60 * 1000; say('Commit nicht vergessen! 💾', 3000); }
    if (appCat === 'musik') {
      const beat = Math.floor(t / 520); // wippt im Takt
      if (beat !== appState.beat) { appState.beat = beat; if (!busy && duck.onGround && (lively !== 'ruhig' || beat % 2 === 0)) squash(lively === 'ruhig' ? 1.025 : 1.05, lively === 'ruhig' ? 0.975 : 0.95, 170); }
    }
    if ((appCat === 'browser' || appCat === 'video') && !busy && t > appState.lookAt) { appState.lookAt = t + (lively === 'ruhig' ? rand(150000, 300000) : rand(40000, 90000)); startAction('look', t); }
  }
  if (pcReact && work.start) {
    const on = t - work.start; // so lange wird schon am Stück gearbeitet (neue Phase nach 5 min ohne Tippen)
    if (on < 60 * 1000) appState.stretched = false;
    if (on > 60 * 60 * 1000 && !appState.stretched && !busy) { appState.stretched = true; startAction('stretch', t); }
    if (on > 2 * 3600 * 1000 && t > appState.yawnAt && !busy) { appState.yawnAt = t + 12 * 60 * 1000; startAction('yawn', t); }
    if (on > 3 * 3600 * 1000 && t > appState.pauseAt) { appState.pauseAt = t + 15 * 60 * 1000; say('Pause? ☕', 4000); }
  }
  if (pcReact && lateNight() && t > appState.bedAt && t - duck.lastKeyAt < 60 * 1000) { appState.bedAt = t + 30 * 60 * 1000; if (!busy) startAction('yawn', t); say('Ab ins Bett! 🌙', 3500); }
}
// Brille über den Augen (dunkel beim Coden, goldene Lesebrille im Büro)
function drawSpecs(flip, eyeDy, rim) {
  const ew = EYE.pattern[0].length, eh = EYE.pattern.length;
  const xs = EYE.positions.map(([x]) => x), y0 = EYE.positions[0][1] + eyeDy - 1;
  const put = (x, y, c) => { sctx.fillStyle = c; sctx.fillRect(PAD + (flip ? WIDTH - 1 - x : x), PAD + y, 1, 1); };
  const th = Math.max(1, Math.round(PM / 2)), gap = Math.max(1, Math.round(PM / 2)); // Rahmen mit Abstand zum Auge, damit man ihn sieht
  const top = y0 + 1 - gap - th, bot = y0 + eh + gap; // oberste / unterste Rahmenzeile
  for (const ex of xs) {
    const l = ex - gap - th, r = ex + ew + gap; // linke / rechte Rahmenspalte
    for (let y = top + th; y < bot + 1; y++) for (let x = l + th; x < r; x++) put(x, y, 'rgba(200, 230, 255, 0.22)'); // Glas
    for (let x = l; x < r + th; x++) for (let k = 0; k < th; k++) { put(x, top + k, rim); put(x, bot + k, rim); }
    for (let y = top; y < bot + th; y++) for (let k = 0; k < th; k++) { put(l + k, y, rim); put(r + k, y, rim); }
    put(l + th, top + th, 'rgba(255, 255, 255, 0.8)'); // Glanz
  }
  const a = Math.min(...xs) + ew + gap + th, b = Math.max(...xs) - gap - th - 1;
  for (let x = a; x <= b; x++) for (let k = 0; k < th; k++) put(x, top + Math.round((bot - top) / 2) + k, rim); // Steg
}
function drawAppProps(t, flip, frame) {
  if (!appReact || duck.state === 'sleep' || hardSave()) return;
  const offY = frame.eyeDy || 0;
  if ((appCat === 'code' || appCat === 'office') && accessory !== 'SPIEGELBRILLE' && !sunny()) drawSpecs(flip, offY, appCat === 'code' ? '#22242c' : '#b8862a');
  const mug = ANCHORS.mug || [-9, Math.round(HEIGHT * 0.45)];
  if (!handItem && !(duck.action && acting(t))) {
    if (appCat === 'video' && CHAR.props.POPCORN) paint(CHAR.props.POPCORN, mug[0] + PM, mug[1] + 2 * PM, flip);
    if (appCat === 'spiel' && CHAR.props.CONTROLLER) paint(CHAR.props.CONTROLLER, mug[0], mug[1] + 3 * PM, flip);
    if (appCat === 'office') paint(upscale(lit(['....b', '...j.', '..j..', '.j...', 'k....'])), mug[0] + 3 * PM, mug[1] + PM, flip);
  }
  if (appCat === 'musik' && ANCHORS.idea) {
    // zwei Noten steigen auf
    for (let i = 0; i < 2; i++) {
      const k = ((t / 2200) + i * 0.5) % 1;
      paint(upscale(lit(['..kk', '..k.', '..k.', 'kkk.', 'kk..'])), ANCHORS.idea[0] + (i ? 7 : -5) * PM + Math.round(Math.sin(k * 6) * PM), ANCHORS.idea[1] + Math.round((1 - k) * 6 * PM), flip);
    }
  }
  if (appCat === 'chat' && isTyping(t) && ANCHORS.idea) paint(upscale(lit(['.aaaaaaa.', 'aakakakaa', '.aaaaaaa.', '..aa.....'])), ANCHORS.idea[0] - 2 * PM, ANCHORS.idea[1] + 2 * PM, flip);
}
// ---------- Tageszeit-Licht ----------
// morgens leicht golden, abends warm, nachts kühl und etwas dunkler (sanfte Übergänge, tagsüber nichts)
function daylightTint() {
  const forced = window.duckConfig && window.duckConfig.hour;
  const d = new Date();
  const h = typeof forced === 'number' ? forced : d.getHours() + d.getMinutes() / 60;
  const ramp = (a, b) => Math.max(0, Math.min(1, (h - a) / (b - a)));
  const morning = h >= 5.5 && h < 9.5 ? Math.min(ramp(5.5, 7), 1 - ramp(8, 9.5)) : 0;
  const evening = h >= 16.5 && h < 22 ? Math.min(ramp(16.5, 19), 1 - ramp(20.5, 22)) : 0;
  const night = h >= 20.5 || h < 6 ? (h >= 20.5 ? ramp(20.5, 22.5) : 1 - ramp(5, 6)) : 0;
  if (night > 0.01) return { color: `rgba(28, 44, 110, ${0.2 * night})`, night };
  if (evening > 0.01) return { color: `rgba(255, 128, 48, ${0.13 * evening})`, night: 0 };
  if (morning > 0.01) return { color: `rgba(255, 214, 140, ${0.09 * morning})`, night: 0 };
  return null;
}
function daylight(t, flip) {
  if (hardSave()) return;
  const tint = daylightTint();
  const martin = seasonOn('martin');
  const lantern = buddyItem !== 'BED' && lanternOn();
  if (!tint && !lantern) return;
  // nachts neben dem Bett: kleine Nachttischlampe
  const lamp = tint && tint.night > 0.5 && buddyItem === 'BED';
  const lampCol = -7 * PM;
  if (lamp) paint(upscale(lit(['.iii.', 'iIIIi', 'iiiii', '..u..', '..u..', '.uuu.'])), lampCol, HEIGHT - 6 * PM + 1, flip);
  // abends: Laterne neben der Figur (im November die bunte Martinslaterne), flackert leicht
  const lrows = martin ? MARTIN : LANTERN;
  const lanCol = -(lrows[0].length + 3) * PM;
  if (lantern) paint(upscale(lit(lrows)), lanCol, HEIGHT - lrows.length * PM + 1, flip, Math.floor(t / 700) % 5 === 0 ? { I: 'i' } : null);
  // Tönung nur auf die schon gemalten Bildpunkte (Figur und Zubehör), nicht auf den Hintergrund
  if (tint) {
    sctx.save();
    sctx.globalCompositeOperation = 'source-atop';
    sctx.fillStyle = lantern && tint.night ? `rgba(40, 44, 100, ${0.11 * tint.night})` : tint.color; // mit Laterne weniger kalt
    sctx.fillRect(0, 0, sprite.width, sprite.height);
    sctx.restore();
  }
  const glow = (col, rows, R, a, atop) => {
    const cx = PAD + (flip ? WIDTH - 1 - (col + rows * PM / 2) : col + rows * PM / 2), cy = PAD + HEIGHT - (atop || 4) * PM;
    const g = sctx.createRadialGradient(cx, cy, 0, cx, cy, R);
    g.addColorStop(0, `rgba(255, 196, 110, ${a + 0.05 * Math.sin(t / 700)})`);
    g.addColorStop(1, 'rgba(255, 196, 110, 0)');
    sctx.save(); sctx.globalCompositeOperation = 'lighter'; sctx.fillStyle = g;
    sctx.beginPath(); sctx.arc(cx, cy, R, 0, Math.PI * 2); sctx.fill(); sctx.restore();
  };
  if (lamp) glow(lampCol, 5, 8 * PM, 0.35); // bleibt im Bildrand (PAD = 16 × PM)
  if (lantern) {
    glow(lanCol, lrows[0].length, Math.min(10 * PM, PAD + lanCol + (lrows[0].length / 2 - 1) * PM), 0.3, 5);
    // warmer Schimmer auf der Seite der Figur, die zur Laterne zeigt
    sctx.save();
    sctx.globalCompositeOperation = 'source-atop';
    const x0 = PAD + (flip ? WIDTH : 0), x1 = PAD + (flip ? WIDTH * 0.4 : WIDTH * 0.6);
    const g = sctx.createLinearGradient(x0, 0, x1, 0);
    g.addColorStop(0, 'rgba(255, 170, 80, 0.22)');
    g.addColorStop(1, 'rgba(255, 170, 80, 0)');
    sctx.fillStyle = g;
    sctx.fillRect(0, 0, sprite.width, sprite.height);
    sctx.restore();
  }
}
// ---------- Reaktionen aufs Arbeiten ----------
// sehr schnelles Tippen: Schweißtropfen; nach langer Pause zurück: freut sich
const sweatKeys = [];
let sweatUntil = 0, sweatCooldown = 0;
function workReactions(t, pauseMs) {
  sweatKeys.push(t);
  while (sweatKeys.length && t - sweatKeys[0] > 3000) sweatKeys.shift();
  if (sweatKeys.length >= 24 && t > sweatCooldown) { sweatUntil = t + 2200; sweatCooldown = t + 90 * 1000; } // über 8 Tasten/s
  if (pauseMs > 20 * 60 * 1000 && pauseMs < 12 * 3600 * 1000 && duck.state !== 'sleep') {
    react('cheer', t);
    say('Da bist du ja wieder!', 2200);
  }
}
function drawSweat(t, flip) {
  if (sweatUntil <= t || !ANCHORS.hat) return;
  const k = 1 - (sweatUntil - t) / 2200;
  paint(upscale(lit(['.b.', 'bab', 'bbb', '.b.'])), ANCHORS.hat[0] + 6 * PM, ANCHORS.hat[1] + Math.round(k * 4 * PM), flip);
}
// ---------- Tastatur → Figur tippt mit ----------
function onKey() {
  if (dnd()) return;
  const t = now();
  const wasTyping = isTyping(t);
  if (!work.start || t - duck.lastKeyAt > 5 * 60 * 1000) { work.start = t; work.nextAt = t + 60 * 60 * 1000; } // neue Arbeitsphase
  workReactions(t, Number.isFinite(duck.lastKeyAt) ? t - duck.lastKeyAt : 0);
  duck.lastKeyAt = t;
  countStackKey();
  duck.wingDown = !duck.wingDown;
  duck.pressedKey = KEY_CELLS[Math.floor(Math.random() * KEY_CELLS.length)];
  duck.pressedUntil = t + 110;
  kick();
  if (!wasTyping && !(duck.action && ACTIONS[duck.action].priority)) duck.action = null;
  wake();
  // sehr schnelles Tippen erschreckt die Figur
  keyTimes.push(t);
  while (keyTimes.length && keyTimes[0] < t - 1000) keyTimes.shift();
  if (keyTimes.length >= 8 && t > startleCooldown) {
    startleCooldown = t + 20000;
    react('startle', t);
  }
  const [tc, tr] = ANCHORS.tap;
  const kx = duck.x + (isFlipped() ? WIDTH - 1 - tc : tc) * SCALE;
  if (Math.random() < 0.5) spawn('tap', kx, duck.y + tr * SCALE);
}

// ---------- Verhalten (die Figur bleibt an ihrem Platz) ----------
function startAction(name, t) {
  duck.action = name;
  duck.actionUntil = t + ACTIONS[name].ms;
  if (name === 'look' && !CHAR.front) duck.lookUntil = t + ACTIONS.look.ms;
  if (name === 'hop') { duck.onGround = false; duck.vy = -320; squash(0.9, 1.12, 160); }
  if (name === 'bounce') { duck.bounces = 2; duck.onGround = false; duck.vy = -240; squash(0.9, 1.1, 140); }
  if (name === 'melt') squash(1.45, 0.5, ACTIONS.melt.ms);
  if (name === 'spin') duck.rollStart = t;
  if (name === 'roll') { duck.rollStart = t; duck.rollDir = Math.random() < 0.5 ? -1 : 1; }
  if (name === 'breakdance') setTimeout(() => { if (duck.action === 'breakdance') duck.rollStart = now(); }, 1000);
  if (name === 'handstand') duck.flipUntil = t + ACTIONS.handstand.ms;
  if (name === 'moonwalk') duck.moonDir = isFlipped() ? 1 : -1; // rückwärts gleiten
  if (name === 'pushups') {
    for (let i = 1; i <= 4; i++) setTimeout(() => { if (duck.action !== 'pushups') return; squash(1.08, 0.9, 160); if (i === 4) { const m = gridPoint(WIDTH * 0.75, 2); particles.push({ type: 'rain', x: m.x, y: m.y, vx: 20, vy: -20, life: 0.6 }); } }, i * 760);
  }
  if (name === 'boxing') {
    for (let i = 0; i < 8; i++) setTimeout(() => { if (duck.action !== 'boxing') return; const side = i % 2 ? 1.1 : -0.1; particles.push({ type: 'dust', x: duck.x + DW * side, y: duck.y + DH * 0.35, vx: (side > 0.5 ? 1 : -1) * 40, vy: -10, life: 0.5 }); }, 140 + i * 280);
  }
  if (name === 'selfie') setTimeout(() => { if (duck.action === 'selfie') { flashUntil = now() + 260; kick(); } }, 900);
  if (name === 'fart') {
    setTimeout(() => {
      if (duck.action !== 'fart') return;
      // grüne Wolke hinten unten, er guckt unschuldig zur Seite
      const back = isFlipped() ? duck.x + DW * 0.9 : duck.x + DW * 0.1;
      for (let i = 0; i < 7; i++) particles.push({ type: 'cloud', x: back + rand(-4, 4), y: duck.y + DH * 0.85, vx: (isFlipped() ? 1 : -1) * rand(10, 30), vy: rand(-18, -4), life: 1, r: rand(2, 4) * Math.max(0.6, SIZE), grow: rand(6, 12), tint: '150, 205, 90' });
      squash(1.06, 0.95, 120);
      duck.lookTarget = { x: duck.x + DW * 3, y: duck.y - 40, until: now() + 900 };
      kick();
    }, 350);
  }
  if (name === 'burp') {
    const m = mouthPoint();
    for (let i = 0; i < 3; i++) particles.push({ type: 'cloud', x: m.x, y: m.y, vx: rand(-20, 20), vy: rand(-20, -8), life: 0.7, r: 2, grow: 6 });
    squash(1.1, 0.9, 140);
  }
  if (name === 'sneeze') {
    setTimeout(() => {
      if (duck.action !== 'sneeze') return;
      const m = mouthPoint();
      for (let i = 0; i < 7; i++) particles.push({ type: 'dust', x: m.x, y: m.y, vx: rand(-90, 90), vy: rand(-60, 10), life: 1 });
      if (duck.onGround && !hanging()) { duck.onGround = false; duck.vy = -180; }
      squash(1.2, 0.85, 160);
      kick();
    }, 700);
  }
  if (name === 'alarm') { duck.state = 'idle'; duck.until = t + ACTIONS.alarm.ms; }
}

// Reaktion mit Effekten starten
function react(name, t) {
  startAction(name, t);
  if (name === 'cheer') { buddyHop.start = t; buddyHop.until = t + 650; } // Begleiter hüpft mit
  if (name === 'startle' || name === 'cheer' || name === 'tickle') popTab(t);
  const headX = duck.x + DW * (CHAR.front ? 0.5 : 0.62);
  if (name === 'startle') {
    duck.onGround = false;
    duck.vy = -300;
    squash(0.88, 1.15, 180);
    spawn('bang', headX, duck.y - 4);
  }
  if (name === 'cheer') {
    duck.onGround = false;
    duck.vy = -380;
    squash(0.88, 1.15, 180);
    for (let i = 0; i < 8; i++) spawn('star', duck.x + rand(0, DW), duck.y + rand(0, DH * 0.4));
  }
}

// Bewegung bei Moonwalk und Purzelbaum, Fangen spielen, Begrüßung und Feierabend
function updateFun(dt, t) {
  const k = Math.max(0.6, SIZE);
  if (duck.action === 'moonwalk' && acting(t) && duck.onGround) duck.x = Math.min(Math.max(duck.x + duck.moonDir * 34 * k * dt, EDGE()), W - DW - EDGE());
  if (duck.action === 'roll' && acting(t) && duck.onGround) duck.x = Math.min(Math.max(duck.x + duck.rollDir * 110 * k * dt, EDGE()), W - DW - EDGE());
  updateCatch(dt, t);
  updateDayMoments(t);
}
let catchCool = 0;
function updateCatch(dt, t) {
  if (!catchGame || hardSave() || dnd() || calmNow() || duck.state !== 'idle' || !duck.onGround || perch || ball.on || duck.dragging || cursor.x < 0) return;
  if (acting(t) && duck.action !== 'catch') return;
  const near = cursor.y > duck.y - 160 && cursor.y < duck.y + DH + 40;
  const moving = t - lastCursorMove < 400;
  if (overDuck(cursor.x, cursor.y) && t > catchCool && (duck.walkTo !== null && duck.walkTo !== undefined)) {
    // erwischt!
    stopWalk();
    catchCool = t + 3000;
    react('cheer', t);
    moodPing('catch', 4, 15000);
    return;
  }
  if (near && moving && t > catchCool && Math.abs(cursor.x - (duck.x + DW / 2)) > DW * 0.4) walkTo(cursor.x - DW / 2, 'run');
}
const dayDone = {};
function updateDayMoments(t) {
  if (calmNow()) return;
  if (SECOND || hardSave() || dnd() || duck.state !== 'idle' || acting(t) || !duck.onGround) return;
  const h = hour();
  const day = new Date().toDateString();
  // Feierabend: abends einmal strecken, gähnen und winken
  if (h >= 17 && h < 20 && dayDone.evening !== day && t - duck.lastKeyAt > 60000) {
    dayDone.evening = day;
    startAction('stretch', t);
    setTimeout(() => { if (!acting(now())) startAction('yawn', now()); }, ACTIONS.stretch.ms + 100);
    setTimeout(() => { if (!acting(now())) { startAction('greet', now()); nameUntil = now() + 2500; } }, ACTIONS.stretch.ms + ACTIONS.yawn.ms + 300);
  }
}
function greet() {
  if (SECOND || dnd() || duck.state === 'sleep') return;
  const t = now();
  startAction('greet', t);
  nameUntil = t + 2500;
  for (let i = 0; i < 3; i++) setTimeout(() => spawn('heart', duck.x + DW * rand(0.2, 0.8), duck.y), i * 200);
  kick();
}
// ---------- Claude-Code-Begleiter ----------
// Hauptprogramm meldet: arbeitet (tippt mit, guckt zwischendurch gespannt), wartet auf dich (winkt, „?“), fertig (jubelt)
const cc = { state: 'idle', phaseUntil: 0, typing: false, keyAt: 0, nextTap: 0 };
const ccTyping = (t) => cc.state === 'working' && cc.typing && duck.state !== 'sleep' && !dnd();
function onClaudeCode(cmd) {
  const t = now();
  if (cmd.event === 'done') {
    if (dnd() || duck.dragging) return;
    cc.state = 'idle';
    if (duck.state === 'sleep') { duck.state = 'idle'; duck.until = t + 4000; }
    const big = cmd.ms >= 5 * 60 * 1000;
    if (calmNow()) { duck.happyUntil = t + 1500; kick(); return; } // in Meetings und beim Fokus nur still freuen
    react('cheer', t);
    if (big) setTimeout(() => { sparkle(10); kick(); }, 600);
    say(big ? 'Claude ist fertig! 🎉' : 'Claude ist fertig ✅', 2600);
    kick();
    return;
  }
  const was = cc.state;
  cc.state = ['working', 'question'].includes(cmd.state) ? cmd.state : 'idle';
  if (cc.state === 'working' && was !== 'working') { cc.phaseUntil = 0; if (duck.action === 'nap') duck.action = null; }
  if (cc.state === 'question' && was !== 'question') cc.nextTap = t + 400;
  kick();
}
function updateClaudeCode(dt, t) {
  if (cc.state === 'working') {
    lastActivity = Math.max(lastActivity, t - 3 * 60 * 1000); // bleibt wach, solange Claude arbeitet
    if (t > cc.phaseUntil) {
      // abwechselnd ein paar Sekunden mittippen und gespannt schauen
      cc.typing = !cc.typing;
      cc.phaseUntil = t + (cc.typing ? rand(3000, 7000) : rand(1500, 3500));
      if (!cc.typing && duck.state === 'idle' && !acting(t) && Math.random() < 0.35 && !calmNow()) startAction(CHAR.thinks ? 'idea' : 'look', t);
    }
    if (ccTyping(t) && t > cc.keyAt) {
      cc.keyAt = t + rand(90, 220);
      duck.wingDown = !duck.wingDown;
      duck.pressedKey = KEY_CELLS[Math.floor(Math.random() * KEY_CELLS.length)];
      duck.pressedUntil = t + 100;
    }
  } else cc.typing = false;
  // Claude wartet auf dich: winken und ein „?“, alle 30 s wieder
  if (cc.state === 'question' && t > cc.nextTap && !dnd() && !duck.dragging) {
    cc.nextTap = t + 30000;
    if (duck.state === 'sleep') { duck.state = 'idle'; duck.until = t + 4000; }
    if (!calmNow()) {
      startAction(CHAR.front ? 'wave' : 'hop', t);
      spawn('bang', duck.x + DW * (CHAR.front ? 0.5 : 0.62), duck.y - 4);
    }
    say('Claude wartet auf dich ❓', 3000, true);
  }
}
// Wiedersehensfreude: nach dem Entsperren oder Aufwachen des PCs. Je länger du weg warst, desto größer die Freude:
// ab 10 Min. winken, ab 1 Std. entgegenlaufen und jubeln, ab 4 Std. dazu eine Drehung und ein Herzregen
let welcomeTimer = null;
function onWelcome(away) {
  const min = (Number(away) || 0) / 60000;
  if (min < 10) { greet(); return; }
  const t = now();
  lastActivity = t;
  if (dnd()) return;
  if (duck.action === 'nap') duck.action = null;
  if (duck.state === 'sleep') { duck.state = 'idle'; duck.until = t + 6000; }
  const level = min >= 240 ? 3 : min >= 60 ? 2 : 1;
  const celebrate = () => {
    const t2 = now();
    duck.lookTarget = { x: W / 2, y: duck.y - 200, until: t2 + 2500 };
    if (level === 1) startAction(CHAR.front ? 'wave' : 'hop', t2);
    else react('cheer', t2);
    if (level === 3) setTimeout(() => { startAction('spin', now()); sparkle(8); kick(); }, 1500);
    const hearts = [2, 4, 9][level - 1];
    for (let i = 0; i < hearts; i++) setTimeout(() => { spawn('heart', duck.x + DW * rand(0.1, 0.9), duck.y + rand(0, DH * 0.3)); kick(); }, i * 180);
    say(level === 3 ? 'Endlich wieder da! 🥳' : 'Da bist du ja wieder! 👋', 2600);
    nameUntil = t2 + 2500;
    kick();
  };
  clearInterval(welcomeTimer);
  // ab einer Stunde: ein Stück in Richtung Bildschirmmitte laufen, dann freuen, später wieder heim
  if (level >= 2 && duck.onGround && !perch && !ball.on && !duck.dragging && !hardSave()) {
    const center = W / 2 - DW / 2, dist = Math.min(Math.abs(center - duck.x), 360 * Math.max(0.6, SIZE));
    if (dist > 30) {
      walkTo(duck.x + Math.sign(center - duck.x) * dist, 'run');
      const until = t + 8000;
      welcomeTimer = setInterval(() => {
        if (duck.walkTo !== null && duck.walkTo !== undefined && now() < until) return;
        clearInterval(welcomeTimer);
        celebrate();
        duck.returnHomeAt = now() + 25000;
      }, 100);
      kick();
      return;
    }
  }
  celebrate();
}
// Kitzeln: Zeiger schnell über der Figur hin und her
const tickle = { dir: 0, flips: [], lastX: -1 };
function checkTickle(x, y) {
  if (duck.dragging || dnd() || !overDuck(x, y)) { tickle.flips.length = 0; tickle.lastX = x; return; }
  const dx = x - tickle.lastX;
  tickle.lastX = x;
  if (Math.abs(dx) < 3) return;
  const dir = Math.sign(dx);
  const t = now();
  if (dir !== tickle.dir) { tickle.dir = dir; tickle.flips.push(t); }
  while (tickle.flips.length && tickle.flips[0] < t - 900) tickle.flips.shift();
  if (tickle.flips.length >= 6 && !(duck.action === 'tickle' && acting(t))) {
    tickle.flips.length = 0;
    react('tickle', t);
    for (let i = 0; i < 5; i++) setTimeout(() => { squash(i % 2 ? 1.1 : 0.92, i % 2 ? 0.92 : 1.1, 100); spawn(i % 2 ? 'heart' : 'star', duck.x + DW * rand(0.1, 0.9), duck.y + DH * rand(0, 0.4)); }, i * 180);
    if (Math.random() < 0.4) setTimeout(() => { duck.rollStart = now(); }, 600); // kugelt sich vor Lachen
    moodPing('tickle', 5, 20000);
    stat('gestreichelt');
  }
}

// Schere, Stein, Papier: „Schnick, Schnack, Schnuck“, dann zeigt sie ihre Wahl in einer Blase
let rps = null; // { you, pet, result, start }
function playRps(cmd) {
  if (duck.state === 'sleep') { duck.state = 'idle'; duck.until = now() + 6000; }
  stopWalk();
  rps = { you: cmd.you, pet: cmd.pet, result: cmd.result, start: now() };
  ACTIONS.rps = ACTIONS.rps || { frames: ['shake1', 'shake2'], step: 220, ms: 1400 };
  startAction('rps', now());
  setTimeout(() => {
    if (!rps) return;
    const t = now();
    if (rps.result === 'pet') { react('cheer', t); }
    else if (rps.result === 'you') { startAction('sad', t); duck.actionUntil = t + 1800; }
    else { startAction('wink', t); }
    kick();
  }, 1450);
  setTimeout(() => { rps = null; kick(); }, 4200);
  kick();
}
function drawRps(t) {
  if (!rps) return;
  const since = t - rps.start;
  const px = fxPx() * 1.5;
  const cx = duck.x + DW / 2;
  const top = duck.y - 14 * px;
  // Blase
  ctx.fillStyle = 'rgba(255,255,255,0.95)';
  ctx.strokeStyle = '#2a2c33';
  ctx.lineWidth = Math.max(1, px / 2);
  const bw = 34 * px, bh = 12 * px;
  ctx.beginPath();
  ctx.roundRect ? ctx.roundRect(cx - bw / 2, top, bw, bh, 4 * px) : ctx.rect(cx - bw / 2, top, bw, bh);
  ctx.fill(); ctx.stroke();
  const sign = { stein: 'RPS_STEIN', papier: 'RPS_PAPIER', schere: 'RPS_SCHERE' };
  if (since < 1400) {
    // Schnick, Schnack, Schnuck: Faust wippt
    const bob = Math.floor(since / 220) % 2 ? 0 : px * 2;
    drawSmall(CHAR.props.RPS_STEIN, cx - 3.5 * px, top + 2.5 * px - bob, px);
    ctx.fillStyle = '#2a2c33';
    ctx.font = `bold ${Math.round(4 * px)}px "Segoe UI", system-ui, sans-serif`;
    ctx.textAlign = 'center';
    ctx.fillText(['Schnick', 'Schnack', 'Schnuck'][Math.min(2, Math.floor(since / 470))], cx, top - 2 * px);
    ctx.textAlign = 'start';
    return;
  }
  // Du (links) gegen Figur (rechts)
  drawSmall(CHAR.props[sign[rps.you]], cx - 15 * px, top + 2.5 * px, px);
  drawSmall(CHAR.props[sign[rps.pet]], cx + 8 * px, top + 2.5 * px, px);
  ctx.fillStyle = '#2a2c33';
  ctx.font = `bold ${Math.round(4 * px)}px "Segoe UI", system-ui, sans-serif`;
  ctx.textAlign = 'center';
  ctx.fillText('vs', cx, top + 7.5 * px);
  ctx.fillText(rps.result === 'you' ? 'Du gewinnst!' : rps.result === 'pet' ? 'Ich gewinne!' : 'Unentschieden', cx, top - 2 * px);
  ctx.textAlign = 'start';
}

// Persönlichkeit: je ausgeprägter, desto öfter passende Leerlauf-Animationen und ab und zu ein Spruch
const TRAIT_ACTIONS = {
  spiel: ['hop', 'bounce', 'spin', 'dance', 'roll', 'moonwalk', 'breakdance'],
  kuschel: ['yawn', 'stretch', 'preen', 'wink', 'nap'],
  fleiss: ['look', 'idea', 'newspaper', 'pushups', 'phone'],
};
const TRAIT_LINES = {
  spiel: ['Spielen wir was? ⚽', 'Fang mich! 🤸', 'Mir ist langweilig… 🎲'],
  kuschel: ['Kuscheln? 🤗', 'Gemütlich hier ☕', 'Noch fünf Minuten… 😴'],
  fleiss: ['Weiter geht’s! 💪', 'Schon was geschafft? 📈', 'Läuft bei uns 🚀'],
};
let nextTraitLine = performance.now() + rand(20, 40) * 60 * 1000;
function personality(t, list) {
  const k = trait.top;
  if (!k || !TRAIT_ACTIONS[k] || hardSave()) return false;
  if (t > nextTraitLine && !quietNow()) {
    nextTraitLine = t + rand(25, 50) * 60 * 1000;
    const lines = TRAIT_LINES[k];
    say(lines[Math.floor(Math.random() * lines.length)], 2600);
  }
  if (Math.random() > (trait[k] || 0) * (trait.strength || 0) * 0.55) return false;
  // nur, was die Figur kann: aus ihrer eigenen Liste oder überall vorhandene Bewegungen
  const safe = new Set(['hop', 'spin', 'bounce', 'yawn', 'stretch', 'look', 'idea', 'wink', 'nap', 'newspaper', 'phone']);
  let pool = TRAIT_ACTIONS[k].filter((a) => ACTIONS[a] && (list.includes(a) || safe.has(a)));
  if (lively === 'ruhig') pool = pool.filter((a) => CALM_ACTIONS.has(a) || k !== 'spiel' || a === 'hop');
  if (!pool.length) return false;
  startAction(pool[Math.floor(Math.random() * pool.length)], t);
  return true;
}
function pickState(t) {
  const m = mood();
  if (m === 'sleep') {
    duck.state = 'sleep';
    if (!(duck.action && ACTIONS[duck.action].priority)) duck.action = null; // Bambus & Co. weglegen
    duck.until = t + rand(20000, 40000);
    return;
  }
  duck.state = 'idle';
  duck.until = t + (lively === 'ruhig' ? rand(9000, 18000) : lively === 'lebhaft' ? rand(2500, 5500) : rand(4000, 8000));
  if (hanging() || calmNow()) return; // Meeting, Vollbild, Fokus: nur ruhig dasitzen // hält sich fest: keine Hüpfer oder Tänze
  const list = CHAR.idleActions || DUCK_ACTIONS;
  if (personality(t, list)) return;
  const r = Math.random();
  // Mini-Claude denkt mit, wenn Claude offen ist
  if (claudeActive && CHAR.thinks && lively !== 'ruhig' && r < (lively === 'lebhaft' ? 0.25 : 0.1)) startAction(lively === 'lebhaft' && Math.random() < 0.5 ? 'idea' : 'look', t);
  // lange nicht beachtet: wird traurig
  else if (m === 'awake' && t - lastAttention > 45 * 60 * 1000 && r < 0.35) startAction('sad', t);
  else if (m === 'tired' && r < 0.45) startAction('yawn', t);
  // Kaffee: morgens und in Tipp-Pausen öfter
  else if (CHAR.laptop && ((hour() >= 6 && hour() < 11 && r < 0.2) || (t - duck.lastKeyAt > 20000 && t - duck.lastKeyAt < 180000 && r < 0.15))) startAction('coffee', t);
  // mittags ab und zu ein Nickerchen, wenn gerade nicht getippt wird
  else if (hour() >= 12 && hour() < 14 && t - duck.lastKeyAt > 3 * 60 * 1000 && r < 0.12) startAction('nap', t);
  // abends öfter gähnen
  else if (hour() >= 18 && hour() < 21 && r < 0.18) startAction('yawn', t);
  else if (moodOn && moodValue < 30 && r < 0.3) startAction('sad', t);
  else if (moodOn && moodValue > 80 && lively !== 'ruhig' && r < 0.12) startAction(CHAR.front ? 'dance' : 'bounce', t);
  else if (twoPets && r < 0.62 && r > 0.5 && greetFriend(t)) { /* winkt der anderen Figur */ }
  else if (!hardSave() && maybeJumpToWindow(t, r)) { /* springt aufs Fenster */ }
  else if (!hardSave() && maybeWalk(t, r)) { /* läuft los */ }
  // (früher: versteckt sich kurz unter dem Bildschirmrand – entfernt, das Abtauchen hat gestört)
  else if (handItem === 'WALLET' && r > 0.9 && !hardSave()) { startAction('wallet', t); setTimeout(() => sparkle(3), 500); }
  else if (handItem === 'DRINK' && r > 0.88 && !hardSave()) {
    startAction('drink', t);
    // Eis klirrt: kleines Funkeln am Glas
    setTimeout(() => { const m = gridPoint((ANCHORS.mug || [-9, 10])[0] + 5, (ANCHORS.mug || [-9, 10])[1]); for (let i = 0; i < 3; i++) particles.push({ type: 'glint', x: m.x + rand(-6, 6), y: m.y + rand(-4, 4), vx: 0, vy: 0, life: 1, color: '#e8f8ff' }); }, 900);
  }
  else if (r < (lively === 'ruhig' ? 0.3 : lively === 'lebhaft' ? 0.65 : 0.45) && !hardSave()) {
    // ruhig: nur kleine Sachen (umschauen, zwinkern, gähnen …), keine Tänze, Sprünge oder Glühbirne
    const pool = lively === 'ruhig' ? list.filter((a) => CALM_ACTIONS.has(a)) : lively === 'normal' ? list.filter((a) => a !== 'idea') : list;
    if (pool.length) startAction(pool[Math.floor(Math.random() * pool.length)], t);
  }
}

function faceCursor(t) {
  if (cursor.x < 0) return;
  // beim Umschauen kurz in die andere Richtung drehen
  if (duck.lookUntil > t) {
    turnTo(Math.floor((duck.lookUntil - t) / 600) % 2 ? 1 : -1);
    return;
  }
  const d = cursor.x - (duck.x + DW / 2);
  if (Math.abs(d) > 30) turnTo(d > 0 ? 1 : -1);
}

// beim Umdrehen kurz schmal werden, das wirkt wie eine Drehung
function turnTo(dir) {
  if (dir === duck.dir) return;
  duck.dir = dir;
  if (!CHAR.front) squash(0.7, 1.03, 110);
}

function update(dt, t) {
  duck.frameT += dt;
  updateMic();
  updateParticles(dt);
  pet.amount = Math.max(0, pet.amount - 500 * dt);
  if (t > duck.nextBlink) {
    duck.blinkUntil = t + (mood() === 'tired' ? rand(320, 420) : rand(110, 170));
    // natürlich: meist alle 3–7 s, ab und zu zweimal kurz hintereinander
    duck.nextBlink = Math.random() < 0.15 ? t + rand(260, 360) : t + rand(3000, 7000);
  }

  updateBall(dt, t); // Ball fliegt auch weiter, während man die Figur hält
  updateAccessoryFx(dt, t); // Regenbogen-Spur auch im Flug und beim Tragen
  updateExhale(dt, t);
  sendState(t);
  if (duck.dragging) return;

  checkPerchEdge();
  updatePounce(dt, t);
  updateReturnHome(t);
  updatePause(t);
  updateAppLife(dt, t);
  updateWater(t);
  updateClaudeCode(dt, t);
  updateTrip(t);
  updateParkour(t);
  duoTick(t);
  updateWalk(dt, t);
  updateFun(dt, t);
  if (duck.sliding) { updateSlide(dt, t); return; }

  if (!duck.onGround) {
    duck.vy += GRAVITY * dt;
    const prevY = duck.y;
    duck.y += duck.vy * dt * Math.max(0.4, SIZE);
    if (landOnPlatform(t, prevY)) return;
    // Sprung aufs Fenster: auf der Oberkante landen, sobald es abwärts geht
    if (jumpTarget && duck.vy > 0 && duck.y >= jumpTarget.top - DH) {
      perch = { ...jumpTarget, side: 'top', dy: 0 };
      jumpTarget = null;
      duck.y = groundY();
      duck.vy = 0;
      duck.vx = 0;
      duck.onGround = true;
      squash(1.18, 0.86, 150);
      return;
    }
    // geworfen: seitlich weiterfliegen, an den Bildschirmrändern abprallen
    if (duck.vx) {
      duck.x += duck.vx * dt;
      if (duck.x < EDGE() || duck.x > W - DW - EDGE()) {
        duck.x = Math.min(Math.max(duck.x, EDGE()), W - DW - EDGE());
        duck.vx *= -0.55;
        squash(0.8, 1.1, 120);
      }
      if (duck.y < 0) { duck.y = 0; duck.vy = Math.abs(duck.vy) * 0.3; }
    }
    if (duck.y >= groundY()) {
      duck.parkourFall = false;
      // aus großer Höhe gefallen: kurz schwindelig
      const fell = fallStartY !== null ? groundY() - fallStartY : 0;
      fallStartY = null;
      duck.y = groundY();
      if (fell > Math.max(110, DH * 1.5) && !dnd()) {
        duck.vy = 0; duck.vx = 0; duck.onGround = true; settle(); react('dizzy', t);
        calmDown(ACTIONS.dizzy.ms + 300);
        return;
      }
      if (fell > 40) calmDown(650); // runtergefallen: erst mal einen Zug nehmen
      // Landung: je schneller, desto stärker plattgedrückt
      const hit = Math.min(1, duck.vy / 1400);
      const soft = 1;
      if (duck.vy > 150) {
        const ms = (140 + 140 * hit) * soft;
        squash(1 + 0.2 * hit * soft, 1 - 0.18 * hit * soft, ms);
        // weich: nach dem Plattdrücken kurz nachfedern
        setTimeout(() => squash(1 - 0.05 * hit, 1 + 0.06 * hit, 180), ms * 0.7);
      }
      if (duck.vy > 300 && !hardSave()) {
        for (let i = 0; i < 6; i++) {
          const side = i % 2 ? 1 : -1;
          particles.push({ type: 'dust', x: duck.x + DW / 2, y: groundY() + DH - 4,
            vx: side * rand(30, 90) * Math.max(0.4, SIZE), vy: rand(-25, -5), life: 1 });
        }
      }
      duck.vy = 0;
      duck.onGround = true;
      duck.vx = 0;
      // Freudenhüpfer: noch einmal
      if (duck.bounces > 0) { duck.bounces--; duck.onGround = false; duck.vy = -200; squash(0.9, 1.1, 120); }
      else { duck.bounces = 0; settle(); }
    }
    return;
  }
  duck.y = groundY();

  // 10 Minuten konzentriert getippt: Jubel
  if (isTyping(t)) focusMs += dt * 1000;
  else if (t - duck.lastKeyAt > 2 * 60 * 1000) focusMs = 0;
  if (focusMs >= 10 * 60 * 1000) { focusMs = 0; react('cheer', t); }
  // Mini-Claude tanzt kurz, wenn du 3 Minuten am Stück tippst
  if (CHAR.front && focusMs >= 3 * 60 * 1000 && !duck.danced) { duck.danced = true; startAction('dance', t); }
  if (focusMs === 0) duck.danced = false;

  updateWeather(dt, t);
  updateExtras(t, dt);
  updateSnow(dt, t);
  updateMeal(t);
  updateMouth(dt, t);
  if (giftReady && duck.onGround && !perch && !duck.walkTo) placeGift();

  if (isTyping(t) || micMouth() > 0) return; // beim Tippen / Reden keine Extras

  // im Schlaf dreht sich die Ente ab und zu um
  if (duck.state === 'sleep' && !CHAR.front && Math.random() < dt / 25) turnTo(-duck.dir);

  // lange Pause oder „Nicht stören“: einschlafen
  if (duck.state === 'idle' && mood() === 'sleep') duck.until = 0;
  if (t > duck.until) pickState(t);
  if (duck.state === 'idle' && !dnd() && (duck.walkTo === null || duck.walkTo === undefined)) faceCursor(t);
}

// ---------- Herumlaufen ----------
const walkSpeed = () => 42 * Math.max(0.5, SIZE) * (duck.walkRun ? 2.6 : duck.walkSlow ? 0.55 : 1) * (trait.top === 'spiel' ? 1.15 : trait.top === 'kuschel' ? 0.85 : 1);
// Bereich, in dem gelaufen wird: auf einem Fenster dessen Oberkante, sonst der ganze Bildschirm
function walkBounds() {
  if (perch) return [Math.max(0, perch.left - DW * 0.4), Math.min(W - DW, perch.left + perch.width - DW * 0.6)];
  return [EDGE(), W - DW - EDGE()];
}
function maybeWalk(t, r) {
  if (!walking || hanging() || duck.state !== 'idle' || !duck.onGround || mood() !== 'awake') return false;
  const [lo, hi] = walkBounds();
  if (hi - lo < 10) return false;
  let to;
  // weg vom Stammplatz: meistens zurücklaufen
  if (!perch && homeX !== null && Math.abs(duck.x - homeX) > 12 && r < 0.7) to = homeX;
  else if (r < 0.32) to = duck.x + (Math.random() < 0.5 ? -1 : 1) * rand(60, 220) * Math.max(0.6, SIZE);
  else return false;
  duck.walkTo = Math.min(Math.max(to, lo), hi);
  duck.action = null;
  return true;
}
function updateWalk(dt, t) {
  if (duck.walkTo === null || duck.walkTo === undefined) return;
  if ((!walking && !duck.walkForced) || duck.state === 'sleep' || duck.dragging || !duck.onGround) { stopWalk(); return; }
  if (isTyping(t) || micMouth() > 0 || (acting(t) && ACTIONS[duck.action].priority)) return; // kurz stehen bleiben
  const d = duck.walkTo - duck.x;
  turnTo(d > 0 ? 1 : -1);
  const step = walkSpeed() * dt;
  if (Math.abs(d) <= step) {
    duck.x = duck.walkTo;
    if (duck.exitSide) { const side = duck.exitSide; duck.walkTo = null; if (bridge && bridge.visit) bridge.visit(VISITING ? 'home' : side); return; } // ganz draußen
    stopWalk();
    duck.until = t + rand(3000, 8000); // erst mal umschauen, dann evtl. zurück
  } else duck.x += Math.sign(d) * step;
}

// zum Bildschirmrand hinauslaufen; draußen lädt das Hauptprogramm die Figur auf dem anderen Bildschirm neu
function walkOut(side) {
  duck.exitSide = side;
  duck.walkTo = side === 'left' ? -DW * 1.3 : W + DW * 0.3;
  duck.walkForced = true;
  duck.action = null;
}
function updateTrip(t) {
  if (typeof trip.enterTo === 'number' && duck.onGround && !duck.dragging) { walkTo(trip.enterTo); trip.enterTo = null; }
  if (SECOND || !bridge || !bridge.visit || duck.exitSide) return;
  const free = duck.state === 'idle' && duck.onGround && !perch && !ball.on && !acting(t) && !dnd() && !calmNow() && cc.state === 'idle'
    && duck.walkTo === null && (gravity || restBottom === null) && !hardSave() && mood() === 'awake';
  if (!free) return;
  if (VISITING) { if (t > trip.until) walkOut(CONFIG.enter === 'right' ? 'right' : 'left'); return; }
  if (!NEIGHBORS.length || t < trip.nextAt) return;
  trip.nextAt = t + rand(90, 180) * 60 * 1000; // höchstens alle anderthalb bis drei Stunden
  walkOut(NEIGHBORS[Math.floor(Math.random() * NEIGHBORS.length)]);
}
function stopWalk() {
  duck.exitSide = null;
  duck.walkTo = null;
  duck.walkForced = duck.walkRun = duck.walkSlow = false;
}
// erzwungen laufen (auch wenn „Läuft herum“ aus ist): Heimweg, Anschleichen, Ball
function walkTo(x, how = '') {
  duck.walkTo = Math.min(Math.max(x, EDGE()), W - DW - EDGE());
  duck.walkForced = true;
  duck.walkRun = how === 'run';
  duck.walkSlow = how === 'slow';
}
// nach Ausflügen (Anschleichen, Sprung vom Fenster, Ball) wieder an den Stammplatz
function updateReturnHome(t) {
  if (!duck.returnHomeAt || t < duck.returnHomeAt) return;
  if (!duck.onGround || perch || ball.on || duck.dragging || duck.state === 'sleep' || duck.walkTo !== null && duck.walkTo !== undefined) return;
  duck.returnHomeAt = 0;
  if (homeX !== null && Math.abs(duck.x - homeX) > 10) walkTo(homeX);
}

// ---------- Anschleichen: Zeiger ruht in der Nähe am Boden → anschleichen und draufspringen ----------
let sneak = false;
let pounceCooldown = performance.now() + 20000;
function updatePounce(dt, t) {
  if (hardSave() || dnd() || duck.state !== 'idle' || !duck.onGround || perch || ball.on || duck.dragging || cursor.x < 0) {
    if (sneak) { sneak = false; stopWalk(); }
    return;
  }
  const cx = duck.x + DW / 2;
  const near = cursor.y > duck.y - 40 && cursor.y < duck.y + DH + 30;
  const still = t - lastCursorMove > 1500;
  const d = cursor.x - cx;
  if (!sneak) {
    if (t > pounceCooldown && still && near && Math.abs(d) > DW * 1.2 && Math.abs(d) < 380 && !acting(t) && Math.random() < dt * 0.5) {
      sneak = true;
      walkTo(cursor.x - DW / 2 - Math.sign(d) * DW * 1.1, 'slow');
    }
    return;
  }
  if (!still || !near) {
    // ertappt: stehen bleiben, später zurück
    sneak = false;
    stopWalk();
    duck.returnHomeAt = t + 2500;
    pounceCooldown = t + 20000;
    return;
  }
  if (Math.abs(d) < DW * 1.35) {
    sneak = false;
    stopWalk();
    launchTo(Math.min(Math.max(cursor.x - DW / 2, EDGE()), W - DW - EDGE()), groundY());
    duck.happyUntil = t + 1400;
    pounceCooldown = t + 45000;
    duck.returnHomeAt = t + 4500;
    moodPing('pounce', 2, 60000);
  }
}

// ---------- Ball zum Spielen ----------
const ball = { on: false, x: 0, y: 0, vx: 0, vy: 0, carried: false, held: false, lastTouch: 0, kickCool: 0, juggles: 0, lastBy: 'user' };
// Korbwerfen: Korb am Rand, Spielstand Du : Figur
const hoop = { on: false, side: 1, you: 0, pet: 0, flashUntil: 0, flashText: '' };
function hoopPos() {
  const k = Math.max(0.6, SIZE);
  const x = hoop.side > 0 ? W - 90 * k : 90 * k;
  const y = Math.max(ballCeil() + 70 * k, ballFloor() - 230 * k);
  return { x, y, half: 26 * k, k };
}
function startHoop() {
  if (!ball.on) toggleBall();
  hoop.on = true;
  hoop.you = 0; hoop.pet = 0;
  hoop.side = duck.x + DW / 2 < W / 2 ? 1 : -1; // Korb auf der freien Seite
  ball.lastTouch = now();
  kick();
}
const ballR = () => Math.max(7, Math.round(11 * Math.max(0.6, SIZE)));
// sichtbarer Bereich: der Ball bleibt im Fenster-Streifen
const ballCeil = () => (FOLLOW ? view.y : 0) + ballR();
const ballFloor = () => bottomY() + DH - ballR();
function toggleBall() {
  if (ball.on) { stopBall(); return; }
  if (perch) { perch = null; if (bridge) bridge.releasePerch(); duck.onGround = false; }
  ball.on = true;
  ball.held = false;
  ball.juggles = 0;
  if (bridge && bridge.setWide) bridge.setWide(true);
  if (bridge && bridge.ballState) bridge.ballState(true);
  const side = duck.x + DW / 2 < W / 2 ? 1 : -1;
  Object.assign(ball, { x: duck.x + DW / 2 + side * 160 * Math.max(0.6, SIZE), y: duck.y - 60, vx: -side * 60, vy: 0, carried: false, lastTouch: now(), kickCool: 0 });
  wake();
  kick();
}
function stopBall() {
  ball.on = false;
  hoop.on = false;
  ball.carried = false;
  ball.held = false;
  if (bridge && bridge.setWide) bridge.setWide(false);
  if (bridge && bridge.ballState) bridge.ballState(false);
  stopWalk();
  duck.returnHomeAt = now() + 1500;
}
function overBall(x, y) {
  return ball.on && !ball.carried && Math.hypot(x - ball.x, y - ball.y) < ballR() + 8;
}
// Klick auf den Ball: hochspielen (in der Luft weiter hochhalten zählt mit)
function bounceBallFrom(x) {
  stat('ball');
  ball.lastBy = 'user';
  const inAir = ball.y < ballFloor() - 3;
  ball.juggles = inAir ? ball.juggles + 1 : 1;
  ball.vx = (ball.x - x) * 6 + rand(-60, 60);
  ball.vy = -rand(620, 760);
  ball.lastTouch = now();
  moodPing('ball-user', 3, 10000);
  if (ball.juggles > 1) spawn('star', ball.x, ball.y);
  // fünfmal in der Luft gehalten: die Figur jubelt
  if (ball.juggles % 5 === 0) {
    react('cheer', now());
    for (let i = 0; i < 10; i++) spawn('confetti', ball.x + rand(-30, 30), ball.y - rand(0, 30));
  }
  kick();
}
// Ball festhalten, mitziehen und werfen
const ballTrail = [];
function grabBall(x, y) {
  ball.held = true;
  ball.carried = false;
  ball.grab = { x, y, moved: false };
  ballTrail.length = 0;
  ballTrail.push({ x, y, t: now() });
  stopWalk();
  kick();
}
function moveHeldBall(x, y) {
  ball.x = Math.min(Math.max(x, ballR()), W - ballR());
  ball.y = Math.min(Math.max(y, ballCeil()), ballFloor());
  ballTrail.push({ x, y, t: now() });
  while (ballTrail.length > 6) ballTrail.shift();
  if (Math.abs(x - ball.grab.x) + Math.abs(y - ball.grab.y) > 6) ball.grab.moved = true;
  ball.lastTouch = now();
}
function releaseBall(x) {
  ball.held = false;
  ball.lastBy = 'user';
  hoverSince = 0;
  if (!ball.grab.moved) { bounceBallFrom(x); return; }
  const first = ballTrail[0];
  const last = ballTrail[ballTrail.length - 1];
  const span = (last.t - first.t) / 1000;
  if (span > 0.01 && now() - last.t < 90) {
    ball.vx = Math.max(-1600, Math.min(1600, (last.x - first.x) / span));
    ball.vy = Math.max(-1500, Math.min(1500, (last.y - first.y) / span));
  } else { ball.vx = 0; ball.vy = 0; }
  ball.juggles = 0;
  moodPing('ball-user', 3, 10000);
  kick();
}
function updateBall(dt, t) {
  if (!ball.on) return;
  const r = ballR();
  if (ball.carried) {
    // trägt den Ball nach Hause und lässt ihn dort fallen
    ball.x = duck.x + DW / 2;
    ball.y = duck.y - r - 2;
    if (duck.walkTo === null || duck.walkTo === undefined) {
      ball.carried = false;
      ball.vy = -320;
      ball.vx = rand(-160, 160);
      duck.happyUntil = t + 1200;
      sparkle(2);
    }
    return;
  }
  const floor = ballFloor();
  if (ball.held) {
    // festgehalten: die Figur schaut zu und reckt sich, wenn der Ball nah über ihr ist
    duck.lookTarget = { x: ball.x, y: ball.y, until: t + 300 };
    if (Math.abs(ball.x - (duck.x + DW / 2)) < DW && ball.y < duck.y && duck.y - ball.y < DH * 2) hoverSince = hoverSince || t - 900;
    return;
  }
  ball.vy += 1500 * dt;
  const prevY = ball.y;
  ball.x += ball.vx * dt;
  ball.y += ball.vy * dt;
  if (hoop.on) checkHoop(prevY, r, t);
  if (ball.y > floor) {
    ball.y = floor;
    ball.vy = ball.vy > 140 ? -ball.vy * 0.55 : 0;
    ball.vx *= Math.exp(-1.6 * dt);
    ball.juggles = 0;
  }
  if (ball.x < r) { ball.x = r; ball.vx = Math.abs(ball.vx) * 0.7; }
  if (ball.x > W - r) { ball.x = W - r; ball.vx = -Math.abs(ball.vx) * 0.7; }
  if (ball.y < ballCeil()) { ball.y = ballCeil(); ball.vy = Math.abs(ball.vy) * 0.5; }
  // Kopfball: fällt der Ball auf ihren Kopf, köpft sie ihn wieder hoch
  const headY = duck.y + DH * 0.15;
  if (!ball.carried && ball.vy > 0 && duck.onGround && t > ball.kickCool && Math.abs(ball.x - (duck.x + DW / 2)) < DW * 0.5
    && ball.y + r > headY - 4 && ball.y < headY + DH * 0.3) {
    ball.kickCool = t + 350;
    ball.y = headY - r - 4;
    ball.vy = -rand(480, 640);
    ball.vx += rand(-120, 120);
    squash(0.85, 1.15, 140);
    duck.happyUntil = t + 600;
    spawn('star', ball.x, ball.y);
    moodPing('ball', 2, 15000);
    return;
  }
  if (t - ball.lastTouch > (hoop.on ? 180000 : 60000)) { stopBall(); return; } // keiner spielt mehr
  // die Figur jagt den Ball
  if (duck.dragging || duck.state === 'sleep' || dnd() || !duck.onGround || (acting(t) && ACTIONS[duck.action].priority)) return;
  const d = ball.x - (duck.x + DW / 2);
  const low = ball.y > floor - DH * 0.8;
  if (Math.abs(d) < DW * 0.55 && low && t > ball.kickCool) {
    ball.kickCool = t + 700;
    stopWalk();
    if (Math.random() < 0.25 && homeX !== null && Math.abs(duck.x - homeX) > 150) {
      ball.carried = true; // zurückbringen
      walkTo(homeX);
    } else if (hoop.on && Math.random() < 0.55) {
      // auf den Korb werfen: Wurfbahn ausrechnen, mit etwas Ungenauigkeit
      const h = hoopPos();
      const T = rand(0.85, 1.1);
      const tx = h.x + rand(-1, 1) * h.half * 0.9;
      const ty = h.y - ballR() * 1.5;
      ball.vx = (tx - ball.x) / T;
      ball.vy = (ty - ball.y - 0.5 * 1500 * T * T) / T;
      ball.lastBy = 'pet';
      squash(0.88, 1.14, 140);
      stat('ball');
    } else {
      ball.lastBy = 'pet';
      ball.vx = Math.sign(d || (Math.random() - 0.5)) * rand(260, 520) * Math.max(0.7, SIZE);
      ball.vy = -rand(250, 520);
      squash(0.9, 1.1, 120);
      duck.happyUntil = t + 500;
      moodPing('ball', 2, 15000);
      stat('ball');
    }
    return;
  }
  if (Math.abs(d) > DW * 0.4 && Math.abs(ball.vx) < 900) walkTo(ball.x - DW / 2, 'run');
}
function checkHoop(prevY, r, t) {
  const h = hoopPos();
  // Treffer: von oben durch den Ring
  if (ball.vy > 0 && prevY < h.y && ball.y >= h.y && Math.abs(ball.x - h.x) < h.half - r * 0.5) {
    const by = ball.lastBy;
    if (by === 'pet') hoop.pet++; else { hoop.you++; stat('koerbe'); }
    hoop.flashUntil = t + 1400;
    hoop.flashText = by === 'pet' ? 'Korb für Buddy!' : 'Korb!';
    ball.vx *= 0.3;
    for (let i = 0; i < 18; i++) spawn('confetti', h.x + rand(-20, 20), h.y - rand(0, 20));
    if (by === 'pet') { react('cheer', t); } else { duck.happyUntil = t + 1500; sparkle(4); moodPing('korb', 4, 8000); }
    ball.lastTouch = t;
    return;
  }
  // Ring-Enden: abprallen
  for (const ex of [h.x - h.half, h.x + h.half]) {
    const dx = ball.x - ex, dy = ball.y - h.y;
    const d = Math.hypot(dx, dy);
    if (d < r && d > 0) {
      ball.x = ex + (dx / d) * r;
      ball.y = h.y + (dy / d) * r;
      const dot = ball.vx * (dx / d) + ball.vy * (dy / d);
      if (dot < 0) { ball.vx -= 1.6 * dot * (dx / d); ball.vy -= 1.6 * dot * (dy / d); }
    }
  }
  // Brett hinter dem Korb
  const bx = h.x + hoop.side * (h.half + 4 * h.k);
  if (ball.y > h.y - 60 * h.k && ball.y < h.y + 6 * h.k && Math.abs(ball.x - bx) < r && Math.sign(ball.vx) === hoop.side) {
    ball.vx = -ball.vx * 0.6;
    ball.x = bx - hoop.side * r;
  }
}
function drawHoop(t) {
  if (!hoop.on || !ball.on) return;
  const h = hoopPos();
  const k = h.k;
  // Brett
  const bx = h.x + hoop.side * (h.half + 4 * k);
  ctx.fillStyle = 'rgba(255,255,255,0.92)';
  ctx.fillRect(Math.round(bx - (hoop.side > 0 ? 0 : 5 * k)), Math.round(h.y - 62 * k), Math.round(5 * k), Math.round(70 * k));
  ctx.strokeStyle = '#2a2c33';
  ctx.lineWidth = Math.max(1, k);
  ctx.strokeRect(Math.round(bx - (hoop.side > 0 ? 0 : 5 * k)), Math.round(h.y - 62 * k), Math.round(5 * k), Math.round(70 * k));
  // Netz
  ctx.strokeStyle = 'rgba(255,255,255,0.85)';
  ctx.lineWidth = Math.max(1, k * 0.8);
  for (let i = 0; i <= 4; i++) {
    const x0 = h.x - h.half + (i * h.half * 2) / 4;
    const x1 = h.x - h.half * 0.6 + (i * h.half * 1.2) / 4;
    ctx.beginPath(); ctx.moveTo(x0, h.y); ctx.lineTo(x1, h.y + 26 * k); ctx.stroke();
  }
  ctx.beginPath(); ctx.moveTo(h.x - h.half * 0.8, h.y + 13 * k); ctx.lineTo(h.x + h.half * 0.8, h.y + 13 * k); ctx.stroke();
  // Ring
  ctx.strokeStyle = '#f06a1a';
  ctx.lineWidth = Math.max(2, 3 * k);
  ctx.beginPath(); ctx.moveTo(h.x - h.half, h.y); ctx.lineTo(h.x + h.half, h.y); ctx.stroke();
  // Spielstand
  ctx.font = `bold ${Math.round(13 * k)}px "Segoe UI", system-ui, sans-serif`;
  ctx.textAlign = 'center';
  const label = `Du ${hoop.you} : ${hoop.pet} ${petName || 'Buddy'}`;
  ctx.fillStyle = 'rgba(20,20,26,0.75)';
  const tw = ctx.measureText(label).width + 14 * k;
  ctx.fillRect(Math.round(h.x - tw / 2), Math.round(h.y - 88 * k), Math.round(tw), Math.round(20 * k));
  ctx.fillStyle = '#ffffff';
  ctx.fillText(label, h.x, h.y - 73 * k);
  if (hoop.flashUntil > t) {
    ctx.fillStyle = '#ffd04a';
    ctx.font = `bold ${Math.round(16 * k)}px "Segoe UI", system-ui, sans-serif`;
    ctx.fillText(hoop.flashText, h.x, h.y - 100 * k - (1 - (hoop.flashUntil - t) / 1400) * 14 * k);
  }
  ctx.textAlign = 'start';
}
function drawBall() {
  if (!ball.on) return;
  const r = ballR();
  // Schatten am Boden
  ctx.fillStyle = 'rgba(20, 10, 15, .2)';
  ctx.beginPath();
  ctx.ellipse(ball.x, ballFloor() + r - 1, r * 0.9, Math.max(1, r * 0.25), 0, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillStyle = '#e8463c';
  ctx.beginPath();
  ctx.arc(Math.round(ball.x), Math.round(ball.y), r, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillStyle = '#ffffff';
  ctx.fillRect(Math.round(ball.x - r), Math.round(ball.y - r * 0.2), r * 2, Math.max(1, Math.round(r * 0.4)));
  ctx.fillStyle = 'rgba(255,255,255,.7)';
  ctx.fillRect(Math.round(ball.x - r * 0.5), Math.round(ball.y - r * 0.7), Math.max(1, Math.round(r * 0.4)), Math.max(1, Math.round(r * 0.4)));
  ctx.strokeStyle = '#5a1a16';
  ctx.lineWidth = Math.max(1, r * 0.18);
  ctx.beginPath();
  ctx.arc(Math.round(ball.x), Math.round(ball.y), r, 0, Math.PI * 2);
  ctx.stroke();
}

// ---------- Zwei Figuren: die andere sehen, zurückwinken ----------
let friend = null; // { x, y, w, h, sleep, action, at }
let lastStateSent = 0;
let waveBackAt = 0;
const friendNear = (t) => Boolean(friend && t - friend.at < 3000);
function sendState(t) {
  if (!twoPets || !bridge || !bridge.sendState || t - lastStateSent < 250) return;
  lastStateSent = t;
  bridge.sendState({ x: duck.x, y: duck.y, w: DW, h: DH, sleep: duck.state === 'sleep', action: acting(t) ? duck.action : null, free: duoFree(t), bottom: Math.abs(duck.y - bottomY()) < 4 && !perch });
}
function onFriend(state) {
  const t = now();
  const was = friend && friend.action;
  friend = { ...state, at: t };
  if (dnd() || duck.state === 'sleep' || duck.dragging) return;
  const center = { x: state.x + state.w / 2, y: state.y + state.h / 2 };
  // die andere winkt: zurückwinken
  if (state.action === 'wave' && was !== 'wave' && t > waveBackAt && !acting(t)) {
    waveBackAt = t + 8000;
    setTimeout(() => {
      duck.lookTarget = { ...center, until: now() + 2500 };
      startAction(CHAR.front ? 'wave' : 'hop', now());
      kick();
    }, 600);
  }
  // die andere springt oder jubelt: hinschauen
  if (['cheer', 'spin', 'bounce', 'alarm'].includes(state.action) && was !== state.action) {
    duck.lookTarget = { ...center, until: t + 1800 };
    kick();
  }
}
// ---------- Zwei Figuren spielen miteinander ----------
// Die erste Figur plant (High-Five, Fangen, Snack teilen, Streit um einen Keks) und schickt den Plan der zweiten.
// Beide spielen ihren Teil nach festen Zeiten ab; wird eine dabei hochgehoben, hört sie auf.
let playTogether = true;
const duo = { nextAt: performance.now() + rand(3, 6) * 60 * 1000, id: 0, cur: 0 };
const duoFree = (t) => duck.state === 'idle' && duck.onGround && !perch && !acting(t) && !duck.dragging && (duck.walkTo === null || duck.walkTo === undefined)
  && !ball.on && !dnd() && !calmNow() && mood() === 'awake' && !hardSave() && !VISITING && !meal;
function duoTick(t) {
  if (SECOND || !twoPets || !playTogether || !bridge || !bridge.sendEvent || t < duo.nextAt || !friendNear(t) || !friend.free || !friend.bottom) return;
  if (!duoFree(t) || Math.abs(duck.y - bottomY()) > 4) return;
  duo.nextAt = t + rand(5, 12) * 60 * 1000;
  const kinds = ['highfive', 'chase', 'snack', 'argue'];
  const lo = EDGE() + DW, hi = W - EDGE() - DW;
  const plan = { kind: kinds[Math.floor(Math.random() * kinds.length)], id: Date.now(), ax: duck.x, bx: friend.x,
    meet: clamp((duck.x + friend.x) / 2 + DW / 2, lo, hi), winner: Math.random() < 0.5 ? 'a' : 'b', dir: Math.random() < 0.5 ? -1 : 1 };
  playDuo(plan, 'a');
  bridge.sendEvent({ type: 'duo', plan, role: 'b' });
}
function onFriendEvent(ev) { if (ev && ev.type === 'duo' && ev.plan && (ev.role === 'a' || ev.role === 'b')) playDuo(ev.plan, ev.role); }
function playDuo(plan, role) {
  const t0 = now();
  if (!duoFree(t0)) return;
  duo.cur = plan.id;
  const k = Math.max(0.6, SIZE);
  const mine = role === 'a' ? plan.ax : plan.bx, other = role === 'a' ? plan.bx : plan.ax;
  const left = mine < other || (mine === other && role === 'a');
  const face = () => { if (!CHAR.front) turnTo(left ? 1 : -1); };
  const otherCenter = () => (friend ? friend.x + friend.w / 2 : other + DW / 2);
  const at = (ms, fn) => setTimeout(() => { if (duo.cur !== plan.id || duck.dragging || dnd()) return; fn(now()); kick(); }, ms);
  const end = (ms) => at(ms, () => { duo.cur = 0; duck.returnHomeAt = now() + 12000; });
  const hearts = (n) => { for (let i = 0; i < n; i++) setTimeout(() => spawn('heart', duck.x + DW * rand(0.2, 0.8), duck.y), i * 160); };
  duck.action = null;
  if (plan.kind === 'highfive' || plan.kind === 'argue') {
    // beide laufen aufeinander zu
    const gap = plan.kind === 'argue' ? DW * 0.25 : DW * 0.05;
    walkTo(left ? plan.meet - DW - gap / 2 + DW * 0.1 : plan.meet + gap / 2 - DW * 0.1, 'run');
    if (plan.kind === 'highfive') {
      at(2600, (t) => { face(); react('cheer', t); if (role === 'a') for (let i = 0; i < 5; i++) spawn('star', plan.meet + rand(-8, 8), duck.y + rand(0, DH * 0.3)); say('✋', 1500); });
      at(3600, () => hearts(1));
      end(4200);
    } else {
      const won = role === plan.winner;
      at(2600, (t) => { face(); spawn('bang', duck.x + DW / 2, duck.y - 4); squash(1.12, 0.88, 220); say('💢', 1800); });
      at(3400, (t) => { face(); startAction('shake', t); });
      at(4400, (t) => { if (won) { feed(); say('🍪', 1500); } else startAction('sad', t); });
      at(8200, (t) => { face(); if (!won) { duck.action = null; duck.happyUntil = t + 1500; } else hearts(2); say('🤝', 1600); });
      end(9000);
    }
  } else if (plan.kind === 'snack') {
    // a bringt b einen Snack
    if (role === 'a') {
      walkTo(left ? other - DW * 0.95 : other + DW * 0.95, 'run');
      at(2800, (t) => { face(); startAction(CHAR.front ? 'wave' : 'hop', t); });
      at(5200, () => hearts(1));
    } else {
      at(2900, (t) => { face(); feed(); say('🍪', 1500); });
      at(5600, () => hearts(2));
    }
    end(6500);
  } else if (plan.kind === 'chase') {
    // a fängt b: b rennt weg und schlägt einen Haken, a hinterher
    if (role === 'b') {
      walkTo(mine + (left ? -1 : 1) * 260 * k, 'run');
      at(2300, () => walkTo(mine + (left ? 1 : -1) * 120 * k, 'run'));
      at(4600, () => walkTo(duck.x + (left ? -1 : 1) * 140 * k, 'run'));
    } else {
      const iv = setInterval(() => {
        if (duo.cur !== plan.id || duck.dragging || now() - t0 > 6200) { clearInterval(iv); return; }
        const c = otherCenter();
        walkTo(c - DW / 2 + (duck.x + DW / 2 < c ? -1 : 1) * DW * 0.7, 'run');
      }, 300);
    }
    at(6400, (t) => { stopWalk(); face(); if (role === 'a') react('cheer', t); else { duck.happyUntil = t + 1500; hearts(2); } say('😆', 1500); });
    end(7200);
  }
  kick();
}
function greetFriend(t) {
  if (!friendNear(t) || friend.sleep) return false;
  duck.lookTarget = { x: friend.x + friend.w / 2, y: friend.y + friend.h / 2, until: t + 2500 };
  startAction(CHAR.front ? 'wave' : 'hop', t);
  // nah beieinander: ein Herz dazwischen
  if (Math.abs(friend.x - duck.x) < 220 * Math.max(0.6, SIZE)) spawn('heart', (friend.x + friend.w / 2 + duck.x + DW / 2) / 2, duck.y);
  return true;
}

// ---------- Laune: Hauptprogramm zählt mit ----------
const moodLast = {};
function moodPing(key, delta, cooldown = 0) {
  if (!moodOn || !bridge || !bridge.mood) return;
  const t = now();
  if (cooldown && moodLast[key] && t - moodLast[key] < cooldown) return;
  moodLast[key] = t;
  bridge.mood(delta);
}

// neue Datei auf dem Desktop: neugierig mit der Lupe gucken
function desktopFile() {
  const t = now();
  if (dnd() || duck.state === 'sleep' || duck.dragging) return;
  spawn('bang', duck.x + DW / 2, duck.y - 4);
  if (duck.onGround && !hanging()) { duck.onGround = false; duck.vy = -260; }
  setTimeout(() => { startAction('look', now()); duck.lookTarget = { x: 0, y: 0, until: now() + 2000 }; kick(); }, 450);
  kick();
}
function stat(key) { if (bridge && bridge.stat) bridge.stat(key); }

// ---------- Kaffeepause (Mini-Claude): Becher in der Hand, Dampf, Laptop daneben ----------
function drawCoffee(t, frame, flip) {
  const sip = frame === FRAMES.sip;
  const [mx, my] = ANCHORS.mug;
  const y = my - (sip ? 3 * PM : 0);
  paint(CHAR.props.MUG, mx, y, flip, CHAR.mug ? { '=': CHAR.mug[0], '#': CHAR.mug[1] } : null);
  // Dampf: kleine beige Quadrate, die aufsteigen und verschwinden
  for (let i = 0; i < 3; i++) {
    const k = ((t / 380 + i * 1.4) % 4.2);
    if (k > 3.6) continue;
    const sx = mx + (2 + Math.round(Math.sin(t / 500 + i * 2) * 1.2) + i * 2) * PM;
    paint(upscale(lit(['&'])), sx, y - (1 + Math.floor(k * 1.5)) * PM, flip);
  }
  if (CHAR.laptop && !SIDE_BUDDIES.has(buddyItem)) {
    const lap = CHAR.props.LAPTOP_MINI;
    paint(lap, WIDTH, HEIGHT - lap.length + 1, flip);
  }
}

// ---------- Begleiter neben ihr: Shisha, Bong, Energydose, Snus, Kippenschachtel, Sturmfeuerzeug ----------
const NEW_BUDDIES = new Set(['PENGUIN', 'FROG', 'FISHBOWL', 'RUBBERDUCK', 'OWL', 'SNAIL', 'MINISNOWMAN']); // stehen einfach neben der Figur
const SIDE_BUDDIES = new Set([...NEW_BUDDIES, 'CAPY', 'BLACKCAN', 'XMASTREE', 'ORANGECAN', 'LIMECAN', 'ASHTRAY', 'SHISHA', 'BONG', 'ENERGYCAN', 'SNUSCAN', 'CIGPACK', 'ZIPPO', 'BUBBLETEA', 'MINITEDDY', 'BUNNY', 'DUMBBELL', 'FIREPLACE', 'FRIDGE', 'GOLDBARS', 'RADIATOR', 'THERMOS']);
let zippoOpenUntil = 0;
let nextBuddyUse = 0;
const actionSince = (t) => t - (duck.actionUntil - ACTIONS[duck.action].ms);
// Schlauch (Shisha): durchgehend dunkel mit ruhiger Glanzlinie, hängt zwischen a und b durch
function drawHose([ax, ay], [bx, by], sag, flip) {
  const n = Math.ceil(Math.hypot(bx - ax, by - ay) * 1.3) || 1;
  const tube = upscale(lit(['k'])), shine = lit(['j']);
  const pts = [];
  for (let i = 0; i <= n; i++) {
    const k = i / n;
    pts.push([Math.round(ax + (bx - ax) * k), Math.round(ay + (by - ay) * k + Math.sin(k * Math.PI) * sag)]);
  }
  for (const [x, y] of pts) paint(tube, x, y, flip);
  if (PM > 1) for (const [x, y] of pts) paint(shine, x + (PM >> 1), y, flip);
}
// weicher Bodenschatten unter einem Begleiter (col = linke Kante, w = Breite in Bildpunkten)
function groundShadow(col, w, flip) {
  const cx = PAD + (flip ? WIDTH - col - w / 2 : col + w / 2), cy = PAD + HEIGHT + 0.5;
  sctx.save();
  sctx.fillStyle = 'rgba(20, 24, 40, 0.16)';
  sctx.beginPath(); sctx.ellipse(cx, cy, w * 0.5, Math.max(1.5, PM), 0, 0, Math.PI * 2); sctx.fill();
  sctx.restore();
}
// Begleiter machen mit: hüpfen, wenn die Figur jubelt (buddyHop.until), schlafen mit ein
const buddyHop = { start: 0, until: 0 };
const rotCache = new WeakMap();
// Bild um 90° drehen (umgefallener Teddy), Farben und Licht bleiben erhalten
function rotated(rows) {
  let r = rotCache.get(rows);
  if (!r) {
    const h = rows.length, w = rows[0].length;
    r = Array.from({ length: w }, (_, y) => Array.from({ length: h }, (_, x) => rows[h - 1 - x][y]).join(''));
    PROP_ROWS.add(r);
    rotCache.set(rows, r);
  }
  if (PROP_PAL_OF.has(rows)) PROP_PAL_OF.set(r, PROP_PAL_OF.get(rows)); // nach Figurwechsel neu verknüpfen
  return r;
}
// kleines „z“ über einem schlafenden Begleiter
function buddyZ(t, col, top, flip) {
  const k = (t % 1800) / 1800;
  paint(upscale(lit(['kkkk', '..k.', '.k..', 'kkkk'])), col + Math.round(k * 3 * PM), top - Math.round(k * 5 * PM) - 3 * PM, flip);
}
function drawSideBuddy(t, frame, flip) {
  const hop = buddyHop.until > t ? Math.round(Math.sin(((t - buddyHop.start) / (buddyHop.until - buddyHop.start)) * Math.PI) * 4 * PM) : 0;
  const at = (rows, map = null) => { groundShadow(WIDTH + 1, rows[0].length, flip); paint(rows, WIDTH + 1, HEIGHT - rows.length + 1 - hop, flip, map); };
  const asleep = duck.state === 'sleep';
  const doing = (a) => duck.action === a && acting(t);
  if (buddyItem === 'SHISHA') {
    const rows = CHAR.props.SHISHA;
    const top = HEIGHT - rows.length + 1;
    const pulling = doing('shisha') && actionSince(t) > 250 && actionSince(t) < 1600;
    groundShadow(WIDTH + 1, rows[0].length, flip);
    paint(rows, WIDTH + 1, top, flip, pulling || Math.floor(t / 800) % 4 === 0 ? { 7: '8' } : null);
    // Schlauch: vom Anschluss zum Mund (beim Ziehen) oder lose durchhängend
    const sx = WIDTH + 8 * PM;
    const sy = top + 6 * PM;
    const [ex, ey] = pulling ? ANCHORS.mouth : [WIDTH - 1, HEIGHT - 2];
    const sag = pulling ? 3 : 6;
    drawHose([sx, sy], [ex, ey], sag, flip);
  }
  if (buddyItem === 'BONG' && !doing('bong')) at(CHAR.props.BONG);
  if (buddyItem === 'BUBBLETEA' && !doing('boba')) at(CHAR.props.BUBBLETEA);
  if (buddyItem === 'XMASTREE') {
    // Lichterkette blinkt abwechselnd
    const ph = Math.floor(t / 500) % 3;
    at(CHAR.props.XMASTREE, ph === 0 ? { d: 'i', b: 'd' } : ph === 1 ? { b: 'i', d: 'b' } : null);
  }
  if ((buddyItem === 'ORANGECAN' || buddyItem === 'LIMECAN' || buddyItem === 'BLACKCAN') && !doing('energy')) at(CHAR.props[buddyItem]);
  if (buddyItem === 'CAPY') {
    // Capybara chillt; ab und zu mit Orange auf dem Kopf und etwas Dampf
    const rows = CHAR.props.CAPY;
    const fine = Boolean(hiresOf('CAPY'));
    const yawning = !asleep && t % 15000 < 1400; // gähnt ab und zu
    at(rows, fine && (asleep || yawning) ? { F: 'B', G: 'B' } : null); // Augen zu
    if (fine && yawning) paint(upscale(lit(['kk', 'kk'])), WIDTH + 1 + PM, HEIGHT - rows.length + 1 + 5 * PM, flip);
    if (asleep) buddyZ(t, WIDTH + 1 + 5 * PM, HEIGHT - rows.length + 1, flip);
    else if (Math.floor(t / 9000) % 3 === 0) {
      paint(upscale(lit(['.yy.', 'yQyy', '.yy.'])), WIDTH + 3 * PM, HEIGHT - rows.length - 1 * PM, flip);
      if (Math.floor(t / 600) % 2) paint(upscale(lit(['&'])), WIDTH + 8 * PM, HEIGHT - rows.length - (2 + Math.floor(t / 300) % 3) * PM, flip);
    }
  }
  if (buddyItem === 'THERMOS') at(CHAR.props.THERMOS);
  if (NEW_BUDDIES.has(buddyItem)) {
    const rows = CHAR.props[buddyItem];
    // Frosch hüpft ab und zu, Ente wippt, Pinguin watschelt leicht; beim Schlafen der Figur ruhen sie mit
    const k = (t % 6000) / 6000;
    const extra = asleep ? 0 : buddyItem === 'FROG' && k < 0.08 ? Math.round(Math.sin(k / 0.08 * Math.PI) * 3 * PM) : buddyItem === 'RUBBERDUCK' ? Math.round((Math.sin(t / 500) + 1) * 0.5 * PM) : 0;
    groundShadow(WIDTH + 1, rows[0].length, flip);
    paint(rows, WIDTH + 1 + (buddyItem === 'PENGUIN' && !asleep ? Math.round(Math.sin(t / 700) * PM) : buddyItem === 'SNAIL' && !asleep ? Math.round(Math.sin(t / 4000) * 2 * PM) : 0), HEIGHT - rows.length + 1 - hop - extra, flip);
    if (asleep) buddyZ(t, WIDTH + 1 + rows[0].length - 2 * PM, HEIGHT - rows.length + 1, flip);
  }
  if (buddyItem === 'MINITEDDY') at(asleep ? rotated(CHAR.props.MINITEDDY) : CHAR.props.MINITEDDY); // Teddy kippt um, wenn die Figur schläft
  if (buddyItem === 'BUNNY') at(CHAR.props.BUNNY);
  if (buddyItem === 'DUMBBELL' && !doing('lift')) at(CHAR.props.DUMBBELL);
  if (buddyItem === 'GOLDBARS') at(CHAR.props.GOLDBARS, Math.floor(t / 400) % 5 === 0 ? { i: 'I' } : null);
  if (buddyItem === 'RADIATOR') at(CHAR.props.RADIATOR);
  if (buddyItem === 'FRIDGE') at(CHAR.props[doing('fridge') ? 'FRIDGE_OPEN' : 'FRIDGE']);
  if (buddyItem === 'FIREPLACE') {
    const rows = CHAR.props.FIREPLACE;
    const top = HEIGHT - rows.length + 1;
    at(rows);
    // Flammen flackern im Kamin
    const f = Math.floor(t / 140) % 3;
    const flames = [['..8.8..', '.87878.', '7777777'], ['.8..8..', '.878788', '7777777'], ['..8..8.', '8787878', '7777777']][f];
    paint(upscale(lit(flames)), WIDTH + 1 + 3 * PM, top + 5 * PM, flip);
  }
  if (buddyItem === 'ENERGYCAN' && !doing('energy')) at(CHAR.props.ENERGYCAN);
  if (['DINO', 'CACTUS'].includes(buddyItem)) at(CHAR.props[buddyItem]);
  if (buddyItem === 'CAT') {
    // Katze rollt sich beim Schlafen der Figur ein (flacher), sonst sitzt sie
    const rows = CHAR.props.CAT;
    if (hiresOf('CAT')) {
      // fein gezeichnete Katze: schläft mit geschlossenen Augen mit
      at(rows, asleep ? { H: 'C', G: 'C', A: 'E' } : null);
      if (asleep) buddyZ(t, WIDTH + 1 + 8 * PM, HEIGHT - rows.length + 1, flip);
    } else at(asleep ? rows.slice(Math.round(rows.length * 0.25)) : rows);
  }
  if (buddyItem === 'PFANDKISTE') at(CHAR.props.PFANDKISTE);
  if (buddyItem === 'KUEHLBOX') {
    const rows = CHAR.props.KUEHLBOX;
    if (CHAR.fizzy && duck.state === 'sleep') {
      // Dose schläft in der Kühlbox: Vorderteil der Box vor die Dose
      const front = rows.slice(Math.round(rows.length * 0.3));
      paint(front, Math.round(WIDTH / 2 - rows[0].length / 2), HEIGHT - front.length + 1, flip, null, CHAR.propPals.KUEHLBOX);
    } else at(rows);
  }
  if (buddyItem === 'SNUSCAN') at(CHAR.props[doing('snus') ? 'SNUSCAN_OPEN' : 'SNUSCAN']);
  if (buddyItem === 'CIGPACK') at(CHAR.props[doing('relight') && actionSince(t) < 1400 ? 'CIGPACK_OPEN' : 'CIGPACK']);
  if (buddyItem === 'ZIPPO') {
    const open = zippoOpenUntil > t;
    at(CHAR.props[open ? 'ZIPPO_OPEN' : 'ZIPPO'], open && Math.floor(t / 90) % 2 ? { 8: '7', 7: '8' } : null);
  }
}
// Stuhl, Bett, Sitzsack, Hängematte und Schneekugel passen sich der Breite der Figur an
const sizedCache = new Map();
function sized(kind, w) {
  const k = kind + w + ':' + PM;
  if (sizedCache.has(k)) return sizedCache.get(k);
  const line = (ch, n) => ch.repeat(Math.max(0, n));
  let rows;
  if (kind === 'chairBack') rows = [line('u', w + 4), 'u' + line('U', w + 2) + 'u', ...Array(12).fill('u' + line('.', w + 2) + 'u')];
  if (kind === 'chairSeat') rows = [line('u', w + 6), line('U', w + 6), ...Array(4).fill('.u' + line('.', w + 2) + 'u.')];
  const p = PM;
  if (kind === 'bed') {
    // Holzbett: Pfosten links und rechts, Matratze mit Laken, Rahmen, Füße
    const W2 = w + 10 * p, post = 2 * p;
    const H2 = 7 * p;
    rows = Array.from({ length: H2 }, (_, y) => [...line('.', W2)].map((_, x) => {
      const isPost = x < post || x >= W2 - post;
      if (y < 5 * p && isPost) return x === 0 || x === W2 - post ? 'U' : 'u';
      if (y < p) return y === 0 ? 'a' : 'a';
      if (y < 2 * p) return 'n';
      if (y < 4 * p) return y === 4 * p - 1 ? 'T' : ((x + y) % (4 * p) < p ? 'T' : 'S');
      if (y < 5 * p) return y === 4 * p ? 'U' : 'u';
      return (x >= p && x < 3 * p) || (x >= W2 - 3 * p && x < W2 - p) ? 'u' : '.';
    }).join(''));
  }
  if (kind === 'pillow') {
    const W2 = 9 * p, H2 = 3 * p;
    rows = Array.from({ length: H2 }, (_, y) => [...line('.', W2)].map((_, x) => {
      const nx = (x + 0.5) / W2 * 2 - 1, ny = (y + 0.5) / H2 * 2 - 1;
      if (nx * nx * nx * nx + ny * ny > 1) return '.';
      return ny > 0.35 || nx > 0.6 ? 'n' : 'a';
    }).join(''));
  }
  if (kind === 'blanket') {
    // Decke mit umgeschlagenem Rand und Karomuster
    const W2 = w + 2 * p;
    const H2 = 6 * p, r = p + 1;
    rows = Array.from({ length: H2 }, (_, y) => [...line('.', W2)].map((_, x) => {
      // runde Ecken oben, gewellter Saum unten
      const dx = Math.max(0, r - x - 0.5, x + 0.5 - (W2 - r)), dy = Math.max(0, r - y - 0.5);
      if (dx * dx + dy * dy > r * r) return '.';
      if (y >= H2 - p && Math.floor(x / (2 * p)) % 2 && y >= H2 - Math.max(1, p >> 1)) return '.';
      if (y < p) return 'a';
      if (y < p + Math.max(1, p >> 1)) return 'n';
      if (y >= 6 * p - Math.max(1, p >> 1)) return 'T';
      return (Math.floor(x / (3 * p)) + Math.floor((y - p) / (2 * p))) % 2 ? 'T' : 'S';
    }).join(''));
  }
  if (kind === 'beanbag') rows = ['....' + line('b', w - 2) + '....', '..' + line('b', w + 2) + '..', '.' + line('b', w + 4) + '.', line('b', w + 6), 'z' + line('b', w + 4) + 'z', 'zz' + line('b', w + 2) + 'zz', '.' + line('z', w + 4) + '.'];
  if (kind === 'hammock') {
    const W2 = w + 8;
    rows = Array.from({ length: 8 }, (_, r) => [...line('.', W2)].map((c, x) => {
      if (x === 0 || x === W2 - 1) return 'u';
      const sag = Math.round(Math.sin((x / (W2 - 1)) * Math.PI) * 5);
      return r === 1 + sag ? 'b' : r === 2 + sag && x % 3 === 0 ? 'z' : '.';
    }).join(''));
  }
  if (kind === 'globeBase') rows = ['..' + line('u', w + 6) + '..', '.u' + line('U', w + 6) + 'u.', line('u', w + 10)];
  rows = smallOutline(rows);
  if (kind === 'bed' || kind === 'pillow' || kind === 'blanket') PROP_ROWS.add(rows); // Licht und Schatten wie beim Zubehör
  sizedCache.set(k, rows);
  return rows;
}
// kleiner Umriss wie bei den Sprites
function smallOutline(rows) {
  const h = rows.length + 2;
  const w = rows[0].length + 2;
  const g = Array.from({ length: h }, (_, y) => Array.from({ length: w }, (_, x) => (rows[y - 1] && rows[y - 1][x - 1]) || '.'));
  const solid = (x, y) => g[y] && g[y][x] && g[y][x] !== '.' && g[y][x] !== 'X';
  const out = g.map((r) => r.slice());
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) if (g[y][x] === '.' && (solid(x - 1, y) || solid(x + 1, y) || solid(x, y - 1) || solid(x, y + 1))) out[y][x] = 'X';
  return out.map((r) => r.join(''));
}
function drawBehindFigure(t, frame, flip) {
  const center = (rows) => Math.round(WIDTH / 2 - rows[0].length / 2);
  if (buddyItem === 'CHAIR') { const r = sized('chairBack', WIDTH); paint(r, center(r), Math.round(HEIGHT * 0.15) - 2, flip); }
  if (buddyItem === 'BEANBAG') { const r = sized('beanbag', WIDTH); paint(r, center(r), HEIGHT - r.length + 3, flip); }
  if (buddyItem === 'HAMMOCK') { const r = sized('hammock', WIDTH); paint(r, center(r), HEIGHT - 6, flip); }
  if (buddyItem === 'BED') {
    // Bett steht hinter den Beinen, Unterkante auf Höhe der Füße
    const r = sized('bed', WIDTH), top = HEIGHT + 1 - r.length;
    paint(r, center(r), top, flip);
    if (duck.state === 'sleep') { const pl = sized('pillow', 0); paint(pl, center(r) + 2 * PM, top - pl.length + 2 * PM, flip); }
  }
}
function drawUnderFigure(t, frame, flip) {
  const center = (rows) => Math.round(WIDTH / 2 - rows[0].length / 2);
  if (buddyItem === 'CHAIR') { const r = sized('chairSeat', WIDTH); paint(r, center(r), HEIGHT - 6, flip); }
  if (buddyItem === 'BED' && duck.state === 'sleep') { const r = sized('blanket', WIDTH); paint(r, center(r), Math.round(HEIGHT * 0.55), flip); }
  if (buddyItem === 'HAMMOCK' && duck.state === 'sleep') { const r = sized('blanket', WIDTH); paint(r, center(r), Math.round(HEIGHT * 0.6), flip); }
  if (buddyItem === 'SNOWGLOBE') {
    const r = sized('globeBase', WIDTH);
    paint(r, center(r), HEIGHT - 1, flip);
    // Glaskuppel um die Figur mit Glanz und Schneeflocken innen
    const cx = PAD + WIDTH / 2;
    const cy = PAD + HEIGHT / 2;
    const rad = Math.max(WIDTH, HEIGHT) * 0.68;
    sctx.save();
    sctx.strokeStyle = 'rgba(220, 236, 255, 0.85)';
    sctx.lineWidth = 1;
    sctx.beginPath();
    sctx.arc(cx, cy, rad, Math.PI * 0.92, Math.PI * 2.08);
    sctx.stroke();
    sctx.fillStyle = 'rgba(200, 225, 255, 0.10)';
    sctx.fill();
    sctx.fillStyle = 'rgba(255, 255, 255, 0.8)';
    sctx.fillRect(Math.round(cx - rad * 0.6), Math.round(cy - rad * 0.55), 1, 3);
    sctx.fillRect(Math.round(cx - rad * 0.5), Math.round(cy - rad * 0.7), 2, 1);
    for (let i = 0; i < 9; i++) {
      const a = i * 2.4 + t / 2600;
      const fx = cx + Math.cos(a) * rad * (0.25 + (i % 3) * 0.22);
      const fy = cy - rad * 0.7 + ((t / 30 + i * 13) % (rad * 1.5));
      if (Math.hypot(fx - cx, fy - cy) < rad - 1) { sctx.fillStyle = '#ffffff'; sctx.fillRect(Math.round(fx), Math.round(fy), 1, 1); }
    }
    sctx.restore();
  }
}
// ---------- DesktopFlora: Schnee abschütteln, Blätter und Blüten fangen ----------
// DesktopFlora meldet jede Sekunde, was fällt und was auf der Figur liegt (Schnee in Punkten, Zahl der Blätter)
const flora = { weather: 'none', snow: 0, leaves: 0, shakeAt: 0, lookAt: 0, at: -Infinity, hailAt: 0, fogAt: 0 };
const floraWeather = (w) => flora.weather === w && now() - flora.at < 5000;
function onFlora(f) {
  const t = now(), before = { ...flora };
  flora.weather = String(f.weather || 'none');
  flora.snow = Number(f.snow) || 0;
  flora.leaves = Number(f.leaves) || 0;
  flora.at = t;
  if (dnd() || calmNow() || duck.dragging || duck.state === 'sleep') return;
  const idle = !acting(t) && duck.onGround;
  // Hagel: unter dem Schirm ducken, wenn es prasselt (alle paar Sekunden)
  if (flora.weather === 'hail' && t > flora.hailAt && !hardSave()) {
    flora.hailAt = t + rand(4000, 9000);
    squash(1.14, 0.78, 900);
    duck.lookTarget = { x: duck.x + DW / 2, y: duck.y - 300, until: t + 900 };
    for (let i = 0; i < 4; i++) particles.push({ type: 'dust', x: duck.x + rand(DW * 0.1, DW * 0.9), y: duck.y - 4, vx: rand(-60, 60), vy: rand(-70, -30), life: 0.6 });
  }
  // Nebel: guckt verwirrt nach links und rechts
  if (flora.weather === 'fog' && idle && t > flora.fogAt) {
    flora.fogAt = t + rand(45000, 90000);
    duck.lookTarget = { x: duck.x - 300, y: duck.y + DH / 2, until: t + 1100 };
    setTimeout(() => { duck.lookTarget = { x: duck.x + DW + 300, y: duck.y + DH / 2, until: now() + 1100 }; kick(); }, 1100);
    setTimeout(() => { say('Wo bin ich? ❓', 2200); kick(); }, 2200);
  }
  // es fängt an zu schneien, Blätter oder Blüten fallen: schaut kurz nach oben
  if (flora.weather !== before.weather && ['snow', 'leaves', 'blossoms'].includes(flora.weather) && idle && t > flora.lookAt) {
    flora.lookAt = t + 60 * 1000;
    duck.lookTarget = { x: duck.x + DW / 2, y: duck.y - 400, until: t + 2500 };
  }
  // ein Blatt oder eine Blüte ist auf ihr gelandet: freut sich kurz
  if (flora.leaves > before.leaves && idle) duck.happyUntil = t + 1200;
  // viel Schnee oder viele Blätter auf dem Kopf: schüttelt sie ab (höchstens alle 40 s)
  if ((flora.snow >= 6 || flora.leaves >= 5) && idle && t > flora.shakeAt) {
    flora.shakeAt = t + 40 * 1000;
    shakeOff(t);
  }
  kick();
}
function shakeOff(t) {
  startAction('shake', t);
  surface.holdUntil = t + 700; // DesktopFlora lässt fallen, was auf ihr lag
  surface.at = t; surface.key = 'none';
  if (bridge && bridge.setSurface) bridge.setSurface(null);
}
// Glas Wasser für die Trinken-Erinnerung
const WATER_GLASS = ['X.....X', 'XgWgggX', 'XwWwwwX', 'XwWwwwX', 'XwwwwwX', 'XwwwwwX', '.XXXXX.'];
const WATER_PAL = { g: '#eef8ff', w: '#6ec3f0', W: '#bfe6ff' };
function updateWater(t) {
  if (!drinkOn) return;
  if (!water.nextAt) water.nextAt = t + rand(80, 100) * 60 * 1000;
  if (t < water.nextAt) return;
  if (dnd() || autoQuiet() || duck.state === 'sleep' || duck.dragging || acting(t) || !duck.onGround || perch || t - duck.lastKeyAt > 5 * 60 * 1000) return;
  water.nextAt = t + rand(80, 110) * 60 * 1000;
  startAction('water', t);
  kick();
}
// Fokus-Timer (Pomodoro): 25 Minuten sitzt sie still daneben, dann freut sie sich; Pause 5 Minuten
function onFocus(cmd) {
  const t = now(), was = focus;
  focus = cmd.phase ? { phase: cmd.phase, until: cmd.until, total: Math.max(1, cmd.until - Date.now()), runde: cmd.runde || 1 } : null;
  if (cmd.event === 'start') { say('Fokus 🍅', 1800, true); duck.until = Math.min(duck.until, t + 300); }
  else if (cmd.event === 'done') { react('cheer', t); sparkle(6); say('Geschafft! 🎉', 3000, true); }
  else if (cmd.event === 'resume') { startAction('stretch', t); say('Weiter 💪', 2000, true); }
  else if (cmd.event === 'stop' && was) say('Fokus aus', 1500, true);
  kick();
}
function drawFocus(t) {
  if (!focus || duck.dragging || SECOND) return;
  const left = focus.until - Date.now();
  if (left <= 0) return;
  const r = Math.max(5, Math.round(7 * Math.min(1.6, SIZE + 0.2)));
  const cx = Math.round(duck.x - r * 0.6), cy = Math.round(duck.y + r * 1.2);
  const k = 1 - left / focus.total;
  ctx.save();
  ctx.lineWidth = Math.max(2, r * 0.34);
  ctx.strokeStyle = 'rgba(24, 20, 26, .28)';
  ctx.beginPath(); ctx.arc(cx, cy, r, 0, Math.PI * 2); ctx.stroke();
  ctx.strokeStyle = focus.phase === 'arbeit' ? '#e8463c' : '#5ab04a';
  ctx.lineCap = 'round';
  ctx.beginPath(); ctx.arc(cx, cy, r, -Math.PI / 2, -Math.PI / 2 + Math.PI * 2 * (1 - k)); ctx.stroke();
  ctx.restore();
}
// Handy, Zeitung, Selfie, Geldbeutel in der Hand
function drawActionProps(t, frame, flip) {
  const doing = (a) => duck.action === a && acting(t);
  const mug = ANCHORS.mug || [-9, Math.round(HEIGHT * 0.45)];
  if (doing('water')) {
    const sip = frame === FRAMES.sip, glass = upscale(lit(WATER_GLASS));
    let gx = mug[0] + PM;
    // Glas so hinstellen, dass es die linke Körperkante berührt (wie in der Hand), bei jeder Figur
    const y = Math.min(FRAMES.idle.length - 1, mug[1] + PM + Math.round(glass.length / 2));
    const edge = (FRAMES.idle[y] || '').search(/[^.]/);
    if (edge >= 0) gx = edge - glass[0].length + 2 * PM;
    paint(glass, gx, mug[1] + PM - (sip ? 4 * PM : 0), flip, null, WATER_PAL);
  }
  if (handItem === 'DRINK' && duck.state !== 'sleep') {
    const sip = doing('drink') && frame === FRAMES.sip;
    paint(CHAR.props.DRINK, mug[0] + PM, mug[1] + PM - (sip ? 4 * PM : 0), flip, !hiresOf('DRINK') && Math.floor(t / 500) % 6 === 0 ? { C: 'a' } : null);
  }
  if (doing('phone')) {
    paint(CHAR.props.PHONE, mug[0] + 3 * PM, mug[1] + PM, flip, Math.floor(t / 300) % 3 ? null : { c: 'a' });
  }
  if (doing('selfie')) {
    // Handy hoch in der rechten Hand, Bildschirm zu ihm
    paint(CHAR.props.PHONE, WIDTH - 2 * PM, -4 * PM, flip, flashUntil > t ? { b: 'a', c: 'a' } : null);
  }
  if (doing('newspaper')) {
    const rows = CHAR.props.NEWSPAPER;
    const since = t - (duck.actionUntil - ACTIONS.newspaper.ms);
    const low = since > 2600 && since < 3600 ? 3 * PM : 0; // kurz drüber gucken
    paint(rows, Math.round(WIDTH / 2 - rows[0].length / 2), Math.round(HEIGHT * 0.42) + low, flip);
  }
  if (handItem === 'CONTROLLER' && duck.state !== 'sleep') paint(CHAR.props.CONTROLLER, mug[0] + PM, mug[1] + 2 * PM + (isTyping(t) && Math.floor(t / 120) % 2 ? PM : 0), flip);
  if (handItem === 'ICEPOP' && duck.state !== 'sleep') paint(CHAR.props.ICEPOP, mug[0] + 3 * PM, mug[1], flip);

  if (handItem === 'WALLET' && duck.state !== 'sleep') {
    const open = doing('wallet');
    const rows = CHAR.props[open ? 'WALLET_OPEN' : 'WALLET'];
    const lift = open ? 3 * PM : 0;
    paint(rows, mug[0] + 2 * PM, mug[1] + 3 * PM - lift, flip);
  }
}
let flashUntil = 0;
// Screen-Punkt zu einer Raster-Stelle der Figur
function gridPoint(col, row) {
  return { x: duck.x + (isFlipped() ? WIDTH - col : col) * SCALE, y: duck.y + row * SCALE };
}
// Begleiter benutzen (Klick ohne Mund-Teil oder von selbst)
function useBuddy(t) {
  if (!buddyItem || acting(t) || duck.state === 'sleep' || dnd()) return false;
  if (buddyItem === 'ZIPPO') {
    zippoOpenUntil = t + 2500;
    const p = gridPoint(WIDTH + 5, HEIGHT - 8);
    for (let i = 0; i < 3; i++) particles.push({ type: 'crumb', x: p.x, y: p.y, vx: rand(-30, 30), vy: rand(-60, -20), life: 0.6, color: '#ffd04a' });
    kick();
    return true;
  }
  if (buddyItem === 'MINITEDDY' || buddyItem === 'BUNNY') {
    // kuscheln: Herzchen
    duck.happyUntil = t + 1500;
    for (let i = 0; i < 4; i++) setTimeout(() => spawn('heart', duck.x + DW * rand(0.5, 1.1), duck.y + DH * 0.3), i * 180);
    kick();
    return true;
  }
  if (buddyItem === 'THERMOS') { startAction('coffee', t); kick(); return true; } // Tee aus der Thermoskanne
  if (buddyItem === 'FRIDGE') {
    // Kühlschrank auf, Energydose raus, trinken
    startAction('fridge', t);
    setTimeout(() => { if (duck.onGround && !duck.dragging) { startAction('energy', now()); setTimeout(() => { if (duck.onGround) startAction('bounce', now()); }, ACTIONS.energy.ms); } }, ACTIONS.fridge.ms);
    kick();
    return true;
  }
  const action = { BLACKCAN: 'energy', ORANGECAN: 'energy', LIMECAN: 'energy', SHISHA: 'shisha', BONG: 'bong', ENERGYCAN: 'energy', SNUSCAN: 'snus', BUBBLETEA: 'boba', DUMBBELL: 'lift' }[buddyItem];
  if (!action) return false;
  startAction(action, t);
  if (action === 'lift') setTimeout(() => { const m = gridPoint(WIDTH * 0.8, 4); for (let i = 0; i < 2; i++) particles.push({ type: 'rain', x: m.x + rand(-4, 4), y: m.y, vx: rand(10, 30), vy: rand(-30, -10), life: 0.6 }); }, 1400);
  if (action === 'shisha' || action === 'bong') {
    // es blubbert, dann eine dicke Wolke
    const bubbleAt = () => (action === 'shisha'
      ? gridPoint(WIDTH + 5 + rand(-2, 2), HEIGHT - 3)
      : gridPoint(ANCHORS.mug[0] + 4 + rand(-2, 2), ANCHORS.mug[1] + 2));
    for (let i = 0; i < 8; i++) setTimeout(() => { const b = bubbleAt(); particles.push({ type: 'bubble', x: b.x, y: b.y, vx: rand(-4, 4), vy: rand(-22, -14), life: 1 }); }, 300 + i * 140);
    setTimeout(() => {
      duck.beakUntil = now() + 900;
      const m = mouthPoint();
      const k = Math.max(0.6, SIZE);
      for (let i = 0; i < 16; i++) particles.push({ type: 'cloud', x: m.x + rand(-6, 6), y: m.y + rand(-4, 4), vx: rand(-60, 60) * k, vy: rand(-50, -5) * k, life: 1, r: rand(3, 7) * k, grow: rand(12, 20) * k });
      if (action === 'bong' && smokeCfg.high) {
        stonedUntil = now() + 120000;
        if (munchiesUntil < now()) setTimeout(() => { munchiesUntil = now() + 30000; kick(); }, 7000);
      }
      kick();
    }, action === 'shisha' ? 1650 : 1950);
  }
  if (action === 'energy') {
    // danach kurz hyper: Funken und Freudenhüpfer
    setTimeout(() => {
      if (!duck.onGround || duck.dragging) return;
      startAction('bounce', now());
      for (let i = 0; i < 6; i++) particles.push({ type: 'spark', x: duck.x + DW * rand(0.1, 0.9), y: duck.y + DH * rand(0.1, 0.6), vx: rand(-60, 60), vy: rand(-60, 0), life: 1, seed: rand(0, 6) });
    }, ACTIONS.energy.ms);
  }
  if (action === 'snus') setTimeout(() => { snusUntil = now() + 90000; kick(); }, 900);
  stat('gestreichelt');
  kick();
  return true;
}
function updateBuddy(dt, t) {
  if (!buddyItem || !smokeCfg.self || hardSave() || duck.state !== 'idle' || acting(t) || isTyping(t) || !duck.onGround) return;
  const every = { BLACKCAN: 90, ORANGECAN: 90, LIMECAN: 90, SHISHA: 60, BONG: 90, ENERGYCAN: 100, SNUSCAN: 150, ZIPPO: 30, BUBBLETEA: 80, THERMOS: 120, DUMBBELL: 70, FRIDGE: 140, MINITEDDY: 60, BUNNY: 60 }[buddyItem];
  if (!every) return;
  if (!nextBuddyUse) nextBuddyUse = t + (every * 1000 / smokeCfg.rate) * rand(0.3, 1);
  if (t < nextBuddyUse) return;
  nextBuddyUse = t + (every * 1000 / smokeCfg.rate) * rand(0.7, 1.3);
  useBuddy(t);
}
// Rauch-Aura: feine Schwaden steigen ständig rund um die Figur auf
function updateAura(dt) {
  if (effectItem !== 'SMOKEAURA' || hardSave() || Math.random() > dt * 3) return;
  const side = Math.random();
  const x = side < 0.4 ? duck.x + rand(-4, 6) : side < 0.8 ? duck.x + DW + rand(-6, 4) : duck.x + DW * rand(0.2, 0.8);
  particles.push({ type: 'smoke', x, y: duck.y + DH * rand(0.3, 1), vx: rand(-4, 4), vy: rand(-12, -6), life: 1, seed: rand(0, 6), big: 1.8 });
}

// ---------- Mund-Zubehör: zeichnen und benutzen ----------
// Klick auf die Figur (oder ab und zu von selbst): Zug nehmen, Rauchringe, Vape-Wolke, Blasen, Tröte …
const SMOKES = new Set(['CIGARETTE', 'CIGAR', 'PIPE', 'JOINT', 'CIGARILLO', 'ROLLIE', 'SLIM', 'JOINTXXL', 'GOLDJOINT', 'GOLDRINGCIGAR', 'CIGARXXL', 'SHERLOCK', 'DIAMONDCIG']);
const JOINTS = new Set(['JOINT', 'JOINTXXL', 'GOLDJOINT']);
const VAPES = new Set(['VAPE', 'NEONVAPE', 'FRUITVAPE', 'VAPEXXL']);
const MOUTH_ART = { JOINTXXL: 'JOINTXXL', GOLDJOINT: 'GOLDJOINT', GOLDRINGCIGAR: 'GOLDRINGCIGAR', CIGARXXL: 'CIGARXXL', SHERLOCK: 'SHERLOCK', DIAMONDCIG: 'DIAMONDCIG', VAPEXXL: 'VAPEXXL', GOLDPICK: 'GOLDPICK', NOSESPRAY: 'NOSESPRAY', HOSE: 'HOSE', CIGARILLO: 'CIGARILLO', ROLLIE: 'ROLLIE', SLIM: 'SLIM', FRUITVAPE: 'FRUITVAPE', GRILLZ: 'GRILLZ', CHEW: 'CHEW', JOINT: 'JOINT', CIGARETTE: 'CIGARETTE', CIGAR: 'CIGAR', PIPE: 'PIPE', VAPE: 'VAPE', NEONVAPE: 'VAPE', TOOTHPICK: 'TOOTHPICK' };
const LED_COLORS = ['b', 'p', 'V', 'i', 'C'];
const FRUIT_TINTS = ['255, 150, 205', '130, 215, 255', '160, 245, 160', '255, 220, 140'];
let mouthUse = null; // { item, start, done }
const mouthUsing = (t) => mouthUse && t < mouthUse.done;
// Zigarette, Zigarre, Pfeife und Vape hält sie in der Hand; zum Ziehen führt sie die Hand zum Mund
const HELD = new Set(['CIGARETTE', 'CIGAR', 'PIPE', 'JOINT', 'VAPE', 'NEONVAPE', 'CIGARILLO', 'ROLLIE', 'SLIM', 'FRUITVAPE', 'JOINTXXL', 'GOLDJOINT', 'GOLDRINGCIGAR', 'CIGARXXL', 'SHERLOCK', 'DIAMONDCIG', 'VAPEXXL', 'NOSESPRAY']);
// Glut beim Ziehen: heller (je Teil eigene Farben)
const EMBER_HOT = { CIGAR: { 7: '8', 6: '7' }, GOLDRINGCIGAR: { 7: '8', 6: '7' }, CIGARXXL: { 7: '8', 6: '7' }, SHERLOCK: { 7: '8', 6: '7' }, DIAMONDCIG: { 7: '8', 6: '7' }, JOINTXXL: { '+': '7', '-': '+' }, GOLDJOINT: { '+': '7', '-': '+' }, CIGARETTE: { 7: '8', 6: '7' }, SLIM: { 7: '8', 6: '7' }, ROLLIE: { 7: '8', 6: '7' }, CIGARILLO: { 7: '8', 6: '7' }, JOINT: { '+': '7', '-': '+' } };
const EMBER_KEYS = ['7', '+', 'R', 'b'];
// Wo im Bild die Glut sitzt (einmal je Bild berechnet)
const emberCache = new Map();
function emberCell(rows) {
  if (!emberCache.has(rows)) {
    let best = null;
    rows.forEach((line, r) => [...line].forEach((ch, c) => { if (EMBER_KEYS.includes(ch) && (!best || c > best[0] || (c === best[0] && r < best[1]))) best = [c, r]; }));
    emberCache.set(rows, best || [rows[0].length - 1, 0]);
  }
  return emberCache.get(rows);
}
const AT_MOUTH_MS = [250, 1150]; // so lange ist die Hand am Mund
function itemAnchor(t) {
  const using = mouthUsing(t) ? t - mouthUse.start : -1;
  const atMouth = !ANCHORS.hand || !HELD.has(mouthItem) || (using >= AT_MOUTH_MS[0] && using < AT_MOUTH_MS[1]);
  if (atMouth && mouthItem === 'NOSESPRAY') return { pos: [ANCHORS.mouth[0] - 3, ANCHORS.mouth[1] - 5], atMouth: true }; // an die Nase
  return atMouth ? { pos: ANCHORS.mouth, atMouth: true } : { pos: ANCHORS.hand, atMouth: false };
}
// Bild des Mund-Teils; die Zigarette wird mit der Zeit kürzer
function mouthRows() {
  if (mouthItem === 'CIGARETTE') return cigRows(Math.ceil(cig.left));
  return CHAR.props[MOUTH_ART[mouthItem] || 'CIGARETTE'];
}
function mouthTip() {
  // Spitze des Teils (Glut, LED) in Bildschirm-Koordinaten
  const rows = mouthRows();
  const { pos } = itemAnchor(now());
  const [ec, er] = rows ? emberCell(rows) : [6, 0];
  const col = pos[0] + ec + 0.5;
  const flip = isFlipped();
  return { x: duck.x + (flip ? WIDTH - col : col) * SCALE, y: duck.y + (pos[1] - 1 + er) * SCALE };
}
// Grillz, Kautabak und Snus haben kein Teil in der Hand, sondern zeigen sich am Mund
const GRIN_FRAMES = () => [FRAMES.happy, FRAMES.cheer1, FRAMES.cheer2, FRAMES.talk, FRAMES.quack, FRAMES.dance1, FRAMES.dance2, FRAMES.wave1, FRAMES.wave2];
let grinUntil = 0;
let snusUntil = 0;
function drawMouthExtras(t, frame, offY, flip) {
  if (!ANCHORS.mouth || duck.state === 'sleep') return;
  const [mx, my] = ANCHORS.mouth;
  if (mouthItem === 'GRILLZ' && (grinUntil > t || GRIN_FRAMES().includes(frame))) {
    paint(CHAR.props.GRILLZ, mx - 3 * PM, my + offY, flip, Math.floor(t / 300) % 3 === 0 ? { i: 'I', I: 'i' } : null);
  }
  if (mouthItem === 'CHEW') {
    // dicke Backe (Glanz oben, Schatten unten) und ein brauner Mundwinkel
    paint(upscale(lit(['hh', 'WW', 'ww'])), mx + 2 * PM, my - 2 * PM + offY, flip);
    paint(upscale(lit(['('])), mx, my + offY, flip);
  }
  if (snusUntil > t) paint(upscale(lit(['hhhh', 'wwww'])), mx - 3 * PM, my - 2 * PM + offY, flip); // Beutel unter der Lippe
  if (mouthItem === 'HOSE') {
    // Shisha-Schlauch: Mundstück im Mund, der Schlauch hängt bis zum Boden neben ihm
    paint(upscale(lit(['jj'])), mx, my - PM + offY, flip);
    const ex = WIDTH + 4 * PM;
    const ey = HEIGHT;
    // durchgehender Schlauch: erst der ganze Schlauch, dann darauf eine ruhige, durchgehende Glanzlinie
    drawHose([mx + 2 * PM, my - PM + offY], [ex, ey - PM + offY], 4 * PM, flip);
  }
}
function drawMouthItem(t, offY, flip) {
  const art = MOUTH_ART[mouthItem];
  if (art === 'GRILLZ' || art === 'CHEW' || art === 'HOSE') return;
  if (!art || !ANCHORS.mouth || duck.action === 'eat' || duck.state === 'sleep') return;
  const using = mouthUsing(t) ? t - mouthUse.start : -1;
  const { pos, atMouth } = itemAnchor(t);
  if (atMouth && duck.beakUntil > t) return; // Mund offen (reden, auspusten): nichts im Mund
  let rows = mouthRows();
  let map = null;
  let dy = 0;
  // Ausdrücken und neu anzünden
  if (duck.action === 'relight' && acting(t)) {
    const since = t - (duck.actionUntil - ACTIONS.relight.ms);
    if (since < 700) rows = cigRows(1);   // Stummel, gleich weg
    else if (since < 1400) return;                     // kurz nichts
    else {
      // neue Zigarette im Mund, Feuerzeug an die Spitze
      rows = cigRows(9);
      const m = ANCHORS.mouth;
      const lit = since > 1900;
      paint(rows, m[0], m[1] + offY - PM, flip, lit ? { 7: '8' } : { 7: '4', 6: '4', 5: '4' });
      if (since < 2500) {
        const [ec] = emberCell(rows);
        const lx = m[0] + ec - PM;
        const ly = m[1] + offY + PM;
        paint(CHAR.props.LIGHTER, lx, ly, flip);
        paint(upscale(lit(Math.floor(t / 90) % 2 ? ['.8.', '878'] : ['8..', '.87'])), lx + PM, ly - PM, flip);
      }
      return;
    }
  }
  if (SMOKES.has(mouthItem)) {
    // Glut: beim Ziehen hell, sonst leises Flackern
    const hot = (using >= AT_MOUTH_MS[0] && using < AT_MOUTH_MS[1]) || Math.floor(t / 700) % 5 === 0;
    map = hot ? (EMBER_HOT[mouthItem] || { R: 'i' }) : null;
  }
  if (VAPES.has(mouthItem)) {
    // LED: beim Ziehen hell, die Neon-Vape wechselt ständig die Farbe
    const pulling = using >= AT_MOUTH_MS[0] && using < AT_MOUTH_MS[1];
    const led = mouthItem === 'NEONVAPE' ? LED_COLORS[Math.floor(t / 250) % LED_COLORS.length] : mouthItem === 'FRUITVAPE' ? (pulling ? 'a' : 'g') : (pulling ? 'a' : 'b');
    map = { b: pulling ? 'a' : led };
  }
  if (mouthItem === 'TOOTHPICK' || mouthItem === 'GOLDPICK') dy = (using >= 0 ? Math.floor(t / 90) : Math.floor(t / 1400)) % 2; // wippt
  // in der Hand: ohne Kopf-Wippen; am Mund: wippt mit dem Kopf
  paint(rows, pos[0], pos[1] + (atMouth ? offY : 0) - PM + dy * PM, flip, map);
}
function useMouthItem(t) {
  if (!mouthItem || mouthUsing(t) || duck.state === 'sleep' || dnd()) return false;
  if (!MOUTH_ART[mouthItem]) return false;
  mouthUse = { item: mouthItem, start: t, done: t + 2200 };
  if (mouthItem === 'CIGARETTE') cig.left -= 0.7; // ein Zug brennt ein Stück ab
  // Ablauf: Hand zum Mund (0,25 s), ziehen mit halb geschlossenen Augen (bis 1,15 s), Hand runter, auspusten
  ACTIONS.drag = ACTIONS.drag || { frames: ['smokeHold', 'smokeUp', 'smokeUp', 'smokeUp', 'idle', 'idle', 'happy', 'happy'], step: 275, ms: 2200 };
  if (SMOKES.has(mouthItem)) {
    startAction('drag', t);
    setTimeout(() => {
      // Mund auf und ausatmen: ein gleichmäßiger Strahl, der nach vorne zieht, aufsteigt und zerfließt
      duck.beakUntil = now() + 900;
      const dir = CHAR.front ? (Math.random() < 0.5 ? -1 : 1) : (isFlipped() ? -1 : 1);
      exhale = { until: now() + 850, dir, acc: 0 };
      if (effectItem === 'RINGPRO') blowRings(dir);
      if (mouthUse && JOINTS.has(mouthUse.item) && smokeCfg.high) {
        // danach: rote, müde Augen und kurz darauf Heißhunger
        stonedUntil = now() + 120000;
        if (munchiesUntil < now()) setTimeout(() => { munchiesUntil = now() + 30000; kick(); }, 7000);
      }
      // ab und zu zum Schluss ein einzelner Rauchring
      if (effectItem !== 'RINGPRO' && Math.random() < 0.35) {
        setTimeout(() => { const m = mouthPoint(); particles.push({ type: 'ring', x: m.x + dir * 3, y: m.y - 2, vx: dir * 14, vy: -18, life: 1, r: 2 }); }, 950);
      }
      kick();
    }, AT_MOUTH_MS[1] + 100);
  } else if (VAPES.has(mouthItem)) {
    // lange ziehen, dann eine dicke Wolke; ab und zu verschluckt sie sich
    startAction('drag', t);
    setTimeout(() => {
      duck.beakUntil = now() + 700;
      const m = mouthPoint();
      const k = Math.max(0.6, SIZE);
      const big = mouthItem === 'VAPEXXL' ? 1.7 : 1; // XXL-Vape: doppelt so viel, viel größer
      for (let i = 0; i < 14 * (big > 1 ? 2 : 1); i++) {
        const tint = mouthItem === 'FRUITVAPE' ? FRUIT_TINTS[i % FRUIT_TINTS.length] : null;
        particles.push({ type: 'cloud', x: m.x + rand(-6, 6), y: m.y + rand(-4, 4), vx: rand(-55, 55) * k * big, vy: rand(-45, -5) * k * big, life: 1, r: rand(3, 6) * k * big, grow: rand(10, 18) * k * big, tint });
      }
      if (Math.random() < 0.18) {
        setTimeout(() => { react('startle', now()); for (let i = 0; i < 4; i++) particles.push({ type: 'cloud', x: m.x, y: m.y, vx: rand(-80, 80), vy: rand(-40, 10), life: 0.7, r: 2, grow: 8 }); }, 700);
      }
      kick();
    }, AT_MOUTH_MS[1] + 100);
  } else if (mouthItem === 'GRILLZ') {
    // breit grinsen, die Goldzähne blitzen
    mouthUse.done = t + 1500;
    grinUntil = t + 1500;
    duck.happyUntil = t + 1500;
    const m = mouthPoint();
    for (let i = 0; i < 3; i++) setTimeout(() => spawn('star', m.x + rand(-8, 8), m.y + rand(-4, 2)), i * 250);
  } else if (mouthItem === 'CHEW') {
    // ausspucken: brauner Tropfen fliegt im Bogen zur Seite
    mouthUse.done = t + 900;
    duck.beakUntil = t + 300;
    const m = mouthPoint();
    const dir = isFlipped() ? -1 : 1;
    setTimeout(() => particles.push({ type: 'crumb', x: m.x, y: m.y, vx: dir * rand(70, 110), vy: rand(-120, -80), life: 1.6, color: '#4a2c12' }), 200);
  } else if (mouthItem === 'NOSESPRAY') {
    // an die Nase, sprühen: große Augen, schütteln, blauer Glitzer
    startAction('drag', t);
    setTimeout(() => {
      react('startle', now());
      const m = mouthPoint();
      for (let i = 0; i < 10; i++) particles.push({ type: 'glint', x: m.x + rand(-14, 14), y: m.y - rand(4, 22), vx: 0, vy: 0, life: 1, color: i % 2 ? '#7fd3ff' : '#ffffff' });
      squash(1.08, 0.92, 120);
      setTimeout(() => squash(0.94, 1.06, 120), 140);
      setTimeout(() => squash(1.05, 0.95, 120), 280);
      kick();
    }, 700);
  } else if (mouthItem === 'HOSE') {
    // am Schlauch ziehen, dann eine dicke Wolke
    mouthUse.done = t + 2400;
    startAction('shisha', t);
    setTimeout(() => {
      duck.beakUntil = now() + 900;
      const m = mouthPoint();
      const k = Math.max(0.6, SIZE);
      for (let i = 0; i < 16; i++) particles.push({ type: 'cloud', x: m.x + rand(-6, 6), y: m.y + rand(-4, 4), vx: rand(-60, 60) * k, vy: rand(-50, -5) * k, life: 1, r: rand(3, 7) * k, grow: rand(12, 20) * k });
      kick();
    }, 1650);
  } else if (mouthItem === 'GOLDPICK') {
    mouthUse.done = t + 1100;
    duck.happyUntil = t + 1100;
    const m = mouthPoint();
    for (let i = 0; i < 3; i++) setTimeout(() => spawn('star', m.x + rand(0, 14), m.y + rand(-4, 2)), i * 200);
  } else if (mouthItem === 'TOOTHPICK') {
    mouthUse.done = t + 1100; // wippt schnell hin und her
    duck.happyUntil = t + 1100;
  }
  stat('gestreichelt');
  kick();
  return true;
}
// Rauchring-Profi: kurzer Hauch, dann perfekte Ringe; der zweite, kleinere fliegt durch den ersten
function blowRings(dir) {
  if (exhale) exhale.until = Math.min(exhale.until, now() + 250);
  const ring = (delay, r, speed) => setTimeout(() => {
    const m = mouthPoint();
    particles.push({ type: 'ring', x: m.x + dir * 3, y: m.y - 2, vx: dir * speed, vy: -10, life: 1.2, r });
    kick();
  }, delay);
  ring(250, 3, 12);
  ring(650, 1.4, 34);
  if (Math.random() < 0.4) ring(1100, 1, 40);
}
// Nach einem Sturz: mit Zigarette & Co. erst mal einen Zug nehmen (meistens)
function calmDown(delay) {
  if (!smokeCfg.self || !HELD.has(mouthItem) || Math.random() > 0.75) return;
  setTimeout(() => { if (duck.onGround && !duck.dragging) { duck.action = null; useMouthItem(now()); } }, delay);
}

// Ausatmen: ein paar Bilder lang strömt Rauch aus dem Mund
let exhale = null; // { until, dir, acc, kind }
function updateExhale(dt, t) {
  if (!exhale || t > exhale.until) { exhale = null; return; }
  const m = mouthPoint();
  const k = Math.max(0.6, SIZE);
  const left = (exhale.until - t) / 850; // 1 → 0: am Anfang kräftig, dann schwächer
  exhale.acc += dt * 34;
  while (exhale.acc >= 1) {
    exhale.acc--;
    particles.push({
      type: 'smoke', x: m.x + exhale.dir * 2, y: m.y + rand(-1, 1),
      vx: exhale.dir * (30 + 50 * left) * k + rand(-6, 6), vy: rand(-10, -2) * k,
      life: 1, seed: rand(0, 6), big: 1.4 + (1 - left) * 1.2, exhaled: true,
    });
  }
}

// Rauchfäden: zwei dünne, verschnörkelte Pixel-Linien steigen aus der Glut auf
// Jedes Pixel bewegt sich nach derselben Regel, so ergibt die Reihe eine Wellenlinie, die nach oben fließt.
const wisp = { acc: 0, n: 0 };
const WISP_COLOR = { GOLDJOINT: '#f2cf63', DIAMONDCIG: '#e8f8ff' };
function emitWisps(dt) {
  const p = mouthTip();
  const px = fxPx();
  const color = WISP_COLOR[mouthItem] || null;
  // Zigarre XXL: raucht wie ein Schornstein (mehr und breitere Fäden)
  const lines = mouthItem === 'CIGARXXL' ? [0, 1, 0, 1] : [0, 1];
  if (mouthItem === 'DIAMONDCIG' && Math.random() < dt * 3) particles.push({ type: 'glint', x: p.x + rand(-6, 6), y: p.y - rand(4, 20), vx: 0, vy: 0, life: 1, color: '#ffffff' });
  if (mouthItem === 'GOLDJOINT' && Math.random() < dt * 2) particles.push({ type: 'gold', x: p.x + rand(-4, 4), y: p.y - rand(2, 12), vx: 0, vy: -8, life: 1, seed: rand(0, 6) });
  wisp.acc += dt * 18;
  const count = Math.floor(wisp.acc);
  wisp.acc -= count;
  for (let i = 0; i < count; i++) {
    const age = (i / Math.max(1, count)) * dt; // bei wenigen Bildern/s gleichmäßig verteilen
    lines.forEach((line, n) => {
      const spread = n >= 2 ? (line ? px * 3 : -px * 2) : 0;
      particles.push({ type: 'wisp', x0: p.x + (line ? px * 1.5 : -px * 0.5) + spread, y0: p.y - px, age, line, life: 1 - age * 0.7, px, color });
    });
  }
}

// Ab und zu benutzt sie ihr Mund-Teil von selbst
// Zigarette brennt ab (ca. 6 Minuten), dann ausdrücken und eine neue anzünden
const cig = { left: 9, item: null };
let butts = 0; // Kippen im Aschenbecher
let stonedUntil = 0;
let munchiesUntil = 0;
const THOUGHT = ['..aaaaaaa..', '.aaaaaaaaa.', 'aaaaaaaaaaa', 'aaaaaaaaaaa', 'aaaaaaaaaaa', 'aaaaaaaaaaa', '.aaaaaaaaa.', '..aaaaaaa..', '.a.........', 'a..........'];
function updateCigarette(dt, t) {
  if (cig.item !== mouthItem) { cig.item = mouthItem; cig.left = 9; }
  if (mouthItem !== 'CIGARETTE' || duck.state === 'sleep') return;
  if (!smokeCfg.burn) { cig.left = 9; return; }
  if (!(duck.action === 'relight' && acting(t))) cig.left -= dt / 40;
  if (cig.left > 0.5 || duck.dragging || !duck.onGround || acting(t) || mouthUsing(t) || isTyping(t)) return;
  startAction('relight', t);
  // ausdrücken: kleiner Funkenregen, die Kippe landet im Aschenbecher oder fällt runter
  const p = mouthTip();
  for (let i = 0; i < 4; i++) particles.push({ type: 'crumb', x: p.x, y: p.y, vx: rand(-25, 25), vy: rand(-40, 0), life: 1, color: i % 2 ? '#ff7a1a' : '#8a8a90' });
  if (buddyItem === 'ASHTRAY') butts = Math.min(5, butts + 1);
  else particles.push({ type: 'crumb', x: p.x, y: p.y, vx: rand(-10, 10), vy: 20, life: 1.6, color: '#e8a066' });
  setTimeout(() => { cig.left = 9; }, 1400);
  setTimeout(() => {
    // erster Zug der neuen: ausatmen
    if (duck.action !== 'relight') return;
    duck.beakUntil = now() + 800;
    exhale = { until: now() + 700, dir: Math.random() < 0.5 ? -1 : 1, acc: 0 };
    kick();
  }, 2700);
  kick();
}
// Wo die Asche hinfällt: mit Aschenbecher genau hinein
function ashVx(p) {
  if (buddyItem !== 'ASHTRAY') return rand(-5, 5);
  const flip = isFlipped();
  const col = WIDTH + 6;
  const tx = duck.x + (flip ? WIDTH - 1 - col : col) * SCALE;
  const fall = Math.max(10, duck.y + DH - 2 * (SCALE * PM) - p.y);
  const time = (-10 + Math.sqrt(100 + 2 * 380 * fall)) / 380;
  return (tx - p.x) / Math.max(0.15, time);
}

function updateMouth(dt, t) {
  updateCigarette(dt, t);
  updateBuddy(dt, t);
  updateAura(dt);
  if (!mouthItem || hardSave() || duck.state !== 'idle' || acting(t) || isTyping(t)) return;
  if (smokeCfg.self && !calmNow() && Math.random() < (dt / 40) * smokeCfg.rate) useMouthItem(t);
  // Selbstgedrehte: ab und zu rieseln Tabakfusseln
  if (mouthItem === 'ROLLIE' && Math.random() < dt / 12) {
    const p = mouthTip();
    particles.push({ type: 'crumb', x: p.x - rand(4, 14), y: p.y + 2, vx: rand(-6, 6), vy: 6, life: 1, color: '#8a5a30' });
  }
  // Zigarette & Co.: feiner Rauch aus der Spitze, ab und zu fällt Asche
  if (SMOKES.has(mouthItem) && ANCHORS.mouth) emitWisps(dt);
  // Asche: fällt ab und zu; mit Aschenbecher klopft er sie dort ab (ein paar Flocken auf einmal)
  if (SMOKES.has(mouthItem) && mouthItem !== 'PIPE' && mouthItem !== 'JOINT' && Math.random() < dt / (buddyItem === 'ASHTRAY' ? 18 : 25)) {
    const p = mouthTip();
    const n = buddyItem === 'ASHTRAY' ? 3 : 1;
    for (let i = 0; i < n; i++) particles.push({ type: 'crumb', x: p.x, y: p.y + 2, vx: ashVx(p) + rand(-4, 4), vy: 10, life: 1.4, color: i ? '#6e6e76' : '#9a9aa2' });
  }
  // Vape: dünner Dampf aus der Spitze
  if (VAPES.has(mouthItem) && Math.random() < dt * 0.8) {
    const p = mouthTip();
    particles.push({ type: 'smoke', x: p.x, y: p.y, vx: rand(-4, 4), vy: rand(-20, -12), life: 0.8, seed: rand(0, 6) });
  }
}

// ---------- Lichtschein und Namensschild ----------
// Lichter hinter der Figur: Polarlicht, Licht von oben, Kuschel-Schimmer, goldener Schatten, Sternenkreis
function drawEffectLights(t) {
  if (hardSave() || !effectItem) return;
  const cx = duck.x + DW / 2;
  const cy = duck.y + DH * 0.55;
  if (effectItem === 'AURORA') {
    // grün-violette Bänder wogen über der Figur
    for (let band = 0; band < 3; band++) {
      const hue = [150, 175, 285][band];
      ctx.fillStyle = `hsla(${hue}, 85%, 60%, 0.16)`;
      ctx.beginPath();
      const top = duck.y - DH * (0.55 - band * 0.12);
      ctx.moveTo(duck.x - DW * 0.3, top + DH * 0.3);
      for (let i = 0; i <= 12; i++) {
        const x = duck.x - DW * 0.3 + (DW * 1.6 * i) / 12;
        ctx.lineTo(x, top + Math.sin(i * 0.9 + t / 900 + band) * DH * 0.08);
      }
      ctx.lineTo(duck.x + DW * 1.3, top + DH * 0.3);
      ctx.closePath();
      ctx.fill();
    }
  }
  if (effectItem === 'TOPLIGHT') {
    const g = ctx.createLinearGradient(0, duck.y - DH, 0, duck.y + DH);
    g.addColorStop(0, 'rgba(255,255,255,0)');
    g.addColorStop(0.5, 'rgba(255,255,255,0.22)');
    g.addColorStop(1, 'rgba(255,255,255,0.05)');
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.moveTo(cx - DW * 0.18, duck.y - DH);
    ctx.lineTo(cx + DW * 0.18, duck.y - DH);
    ctx.lineTo(cx + DW * 0.7, duck.y + DH);
    ctx.lineTo(cx - DW * 0.7, duck.y + DH);
    ctx.closePath();
    ctx.fill();
  }
  if (effectItem === 'COZYGLOW' || effectItem === 'GOLDOUTLINE') {
    const r = Math.max(DW, DH) * 0.75;
    const col = effectItem === 'COZYGLOW' ? '255, 170, 120' : '255, 210, 90';
    const g = ctx.createRadialGradient(cx, cy, 0, cx, cy, r);
    g.addColorStop(0, `rgba(${col}, ${0.2 + Math.sin(t / 700) * 0.05})`);
    g.addColorStop(1, `rgba(${col}, 0)`);
    ctx.fillStyle = g;
    ctx.beginPath(); ctx.arc(cx, cy, r, 0, Math.PI * 2); ctx.fill();
  }
  if (effectItem === 'GOLDSHADOW') {
    ctx.fillStyle = `rgba(255, 196, 60, ${0.35 + Math.sin(t / 600) * 0.08})`;
    ctx.beginPath();
    ctx.ellipse(cx, groundY() + DH - (SCALE * PM), DW * 0.5, Math.max(2, (SCALE * PM) * 2.4), 0, 0, Math.PI * 2);
    ctx.fill();
  }
  if (effectItem === 'STARCIRCLE') {
    // kleine Sterne kreisen langsam um die Figur
    const px = fxPx();
    for (let i = 0; i < 6; i++) {
      const a = t / 1800 + (i * Math.PI * 2) / 6;
      const x = cx + Math.cos(a) * DW * 0.62;
      const y = cy + Math.sin(a) * DH * 0.42;
      ctx.globalAlpha = 0.55 + 0.45 * Math.sin(t / 300 + i);
      drawSmall(CHAR.props.STAR, x, y, px);
    }
    ctx.globalAlpha = 1;
  }
}
function drawGlow(t) {
  drawEffectLights(t);
  if (effectItem === 'FIREAURA' && glowUntil <= t && !hardSave()) {
    const cx = duck.x + DW / 2;
    const cy = duck.y + DH * 0.6;
    const r = Math.max(DW, DH) * 0.8;
    const g = ctx.createRadialGradient(cx, cy, 0, cx, cy, r);
    g.addColorStop(0, `rgba(255, 140, 40, ${0.22 + Math.sin(t / 180) * 0.05})`);
    g.addColorStop(1, 'rgba(255, 140, 40, 0)');
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.arc(cx, cy, r, 0, Math.PI * 2);
    ctx.fill();
  }
  if (glowUntil <= t) return;
  const k = Math.min(1, (glowUntil - t) / 800); // blendet am Ende aus
  const cx = duck.x + DW / 2;
  const cy = duck.y + DH * 0.45;
  const r = Math.max(DW, DH) * 1.1;
  const g = ctx.createRadialGradient(cx, cy, 0, cx, cy, r);
  g.addColorStop(0, `rgba(255, 232, 140, ${0.55 * k})`);
  g.addColorStop(1, 'rgba(255, 232, 140, 0)');
  ctx.fillStyle = g;
  ctx.beginPath();
  ctx.arc(cx, cy, r, 0, Math.PI * 2);
  ctx.fill();
  // langsam drehende Strahlen
  ctx.fillStyle = `rgba(255, 240, 180, ${0.35 * k})`;
  for (let i = 0; i < 8; i++) {
    const a = t / 900 + (i * Math.PI) / 4;
    ctx.beginPath();
    ctx.moveTo(cx, cy);
    ctx.arc(cx, cy, r * 1.15, a - 0.09, a + 0.09);
    ctx.closePath();
    ctx.fill();
  }
}
let labelText = '';
let labelUntil = 0;
let symbolMode = true, labelSym = false, labelAt = 0;
const EMOJI_RE = /\p{Extended_Pictographic}(?:\uFE0F|\u200D\p{Extended_Pictographic})*/gu;
const SYMBOL_OF = { 'Knack!': '💥', 'Da bist du ja wieder!': '👋' };
// Symbole an: statt Text nur das passende Zeichen (☕, 🌙 …) in einer kleinen runden Blase; Tagesbilanz bleibt Text
function say(text, ms = 2500, force = false) {
  text = String(text || '');
  const keep = /^Heute /.test(text);
  if (!force && quietNow() && !keep) return; // in Meetings, im Vollbild und beim Fokus still
  let sym = null;
  if (symbolMode && !keep) {
    const em = text.match(EMOJI_RE);
    sym = em ? em.join('') : SYMBOL_OF[text] || (/^Dose \d+ leer/.test(text) ? '🥫' : null);
  }
  labelText = sym || text; labelSym = Boolean(sym); labelAt = now();
  labelUntil = labelAt + (sym ? Math.min(ms, 2600) : ms);
}
function drawSymbol(t) {
  const k = Math.min(1, (t - labelAt) / 160), pop = k < 1 ? 0.6 + 0.5 * Math.sin(k * Math.PI / 2) : 1;
  const fade = Math.min(1, (labelUntil - t) / 250);
  const fs = Math.max(12, Math.round(16 * Math.min(1.6, SIZE + 0.3)));
  ctx.font = `${fs}px "Segoe UI Emoji", "Apple Color Emoji", "Noto Color Emoji", sans-serif`;
  const w = Math.max(fs * 1.9, ctx.measureText(labelText).width + fs * 0.9), h = fs * 1.8;
  const cx = Math.round(duck.x + DW / 2 + DW * 0.18), cy = Math.round(duck.y - h / 2 - 6 * Math.max(0.6, SIZE));
  ctx.save();
  ctx.globalAlpha = Math.max(0, fade);
  ctx.translate(cx, cy); ctx.scale(pop, pop);
  ctx.fillStyle = 'rgba(255, 252, 246, .95)';
  ctx.strokeStyle = 'rgba(24, 20, 26, .55)';
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  if (ctx.roundRect) ctx.roundRect(-w / 2, -h / 2, w, h, h / 2); else ctx.rect(-w / 2, -h / 2, w, h);
  ctx.moveTo(-w * 0.18, h / 2 - 1); ctx.lineTo(-w * 0.3, h / 2 + fs * 0.45); ctx.lineTo(-w * 0.02, h / 2 - 1);
  ctx.fill(); ctx.stroke();
  ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
  ctx.fillStyle = '#1b1b1b';
  ctx.fillText(labelText, 0, 1);
  ctx.restore();
  ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic';
}
function drawNameTag(t) {
  const saying = labelUntil > t;
  if (saying && labelSym && pauseUntil <= t && !duck.dragging) { drawSymbol(t); return; }
  const petNameShown = saying ? labelText : petName;
  if (!petNameShown || pauseUntil > t || duck.dragging) return;
  const hovering = hoverSince && t - hoverSince > 700;
  if (!saying && !hovering && nameUntil <= t) return;
  const fs = Math.max(9, Math.round(11 * Math.min(1.5, SIZE + 0.3)));
  ctx.font = `600 ${fs}px "Segoe UI", sans-serif`;
  const w = Math.round(ctx.measureText(petNameShown).width + fs);
  const h = Math.round(fs * 1.6);
  const x = Math.round(duck.x + DW / 2 - w / 2);
  const y = Math.round(duck.y - h - 6 * Math.max(0.6, SIZE));
  ctx.fillStyle = 'rgba(24, 20, 26, .78)';
  ctx.beginPath();
  if (ctx.roundRect) ctx.roundRect(x, y, w, h, h / 2); else ctx.rect(x, y, w, h);
  ctx.fill();
  ctx.fillStyle = '#fffaf0';
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.fillText(petNameShown, x + w / 2, y + h / 2 + 1);
  ctx.textAlign = 'left';
  ctx.textBaseline = 'alphabetic';
}

// ---------- Schnee: liegt mit der Zeit auf der Taskleiste, dann baut sie einen Schneemann ----------
const snow = { depth: 0, cap: 0, man: 0, manX: null };
function updateSnow(dt, t) {
  const falling = snowFalls() && !hardSave();
  if (falling) { snow.depth = Math.min(1, snow.depth + dt / 150); snow.cap = Math.min(1, snow.cap + dt / 40); }
  else { snow.depth = Math.max(0, snow.depth - dt / 900); snow.cap = Math.max(0, snow.cap - dt / 20); }
  if (duck.state === 'sleep') snow.cap = Math.min(snow.cap, 0.4);
  // genug Schnee: Schneemann bauen (einmal, neben ihrem Platz)
  if (snow.depth > 0.6 && snow.man === 0 && duck.state === 'idle' && duck.onGround && !perch && !ball.on && !acting(t) && !dnd()) {
    const w = CHAR.props.SNOWMAN[0].length * SCALE;
    snow.manX = duck.x + DW + 4 * (SCALE * PM) + w < W ? duck.x + DW + 4 * (SCALE * PM) : duck.x - w - 4 * (SCALE * PM);
    snow.man = 0.01;
    ACTIONS.build = ACTIONS.build || { frames: ['tapL', 'tapR'], step: 220, ms: 5000 };
    startAction('build', t);
  }
  if (duck.action === 'build' && acting(t)) snow.man = Math.min(1, snow.man + dt / 4.5);
  else if (snow.man > 0 && snow.man < 1) {
    snow.man = 1; // fertig: Freude
    duck.happyUntil = t + 1500;
    sparkle(3);
    moodPing('snowman', 3, 3600000);
  }
  // kein Schnee mehr: Schneemann schmilzt langsam
  if (!falling && snow.depth === 0 && snow.man > 0) snow.man = Math.max(0, snow.man - dt / 600);
}
function drawSnow() {
  if (snow.depth > 0) {
    const h = Math.max(1, Math.round(snow.depth * 4 * Math.max(0.6, SIZE)));
    const left = FOLLOW ? view.x : 0;
    const width = FOLLOW ? VW : W;
    // auf der Taskleiste (sichtbarer Bereich) und auf dem Fenster, auf dem sie sitzt
    ctx.fillStyle = '#f4f8ff';
    ctx.fillRect(left, bottomY() + DH - h, width, h);
    ctx.fillStyle = '#d8e4f4';
    ctx.fillRect(left, bottomY() + DH - Math.max(1, Math.round(h / 3)), width, Math.max(1, Math.round(h / 3)));
    if (perch && perch.side === 'top') { ctx.fillStyle = '#f4f8ff'; ctx.fillRect(perch.left, perch.top - h, perch.width, h); }
  }
  if (snow.man > 0 && snow.manX !== null) {
    const rows = CHAR.props.SNOWMAN;
    const show = Math.ceil(rows.length * Math.min(1, snow.man)); // von unten nach oben gebaut
    const px = SCALE;
    const baseY = bottomY() + DH - rows.length * px;
    for (let r = rows.length - show; r < rows.length; r++) {
      for (let c = 0; c < rows[r].length; c++) {
        const color = PROP_PALETTE[rows[r][c]];
        if (!color) continue;
        ctx.fillStyle = color;
        ctx.fillRect(Math.round(snow.manX + c * px), Math.round(baseY + r * px), Math.ceil(px), Math.ceil(px));
      }
    }
  }
}

// ---------- Tägliches Geschenk ----------
const EFFECTS = ['FIREAURA', 'SMOKEAURA', 'RINGPRO', 'GOLDDUST', 'GLITTER', 'GOLDOUTLINE', 'DIAMOND', 'SNOWAROUND', 'BREATH', 'COZYGLOW', 'AURORA', 'STARCIRCLE', 'BOKEH', 'FROSTFLOOR', 'GOLDSHADOW', 'TOPLIGHT', 'CRYSTALS', 'FROST'];
const SPECIAL_ACCESSORIES = new Set([...EFFECTS, 'SPIEGELBRILLE']); // keine Hüte
// Regenbogen-Glitzer: zieht beim Bewegen eine bunte Spur, in Ruhe funkelt es leise
let rainbowAcc = 0;
function updateAccessoryFx(dt, t) {
  if (hardSave() || dnd()) return;
  const moving = !duck.onGround || duck.dragging || duck.sliding || (duck.walkTo !== null && duck.walkTo !== undefined);
  const chance = (perSec) => Math.random() < dt * perSec;
  const around = () => ({ x: duck.x + DW * rand(-0.1, 1.1), y: duck.y + DH * rand(-0.1, 0.95) });
  if (effectItem === 'FIREAURA') {
    // Flammen steigen rundherum auf, beim Bewegen lodert es stärker
    rainbowAcc += dt * (moving ? 45 : 24);
    while (rainbowAcc >= 1) {
      rainbowAcc--;
      const side = Math.random() < 0.5 ? rand(0, 0.25) : rand(0.75, 1);
      particles.push({ type: 'flame', x: duck.x + DW * side, y: duck.y + DH * rand(0.55, 1), vx: rand(-8, 8), vy: rand(-70, -40) * Math.max(0.6, SIZE), life: 1, seed: rand(0, 6.28) });
    }
  }
  if (effectItem === 'GOLDDUST' && chance(moving ? 24 : 12)) { const p = around(); particles.push({ type: 'gold', x: p.x, y: duck.y + DH * rand(-0.2, 0.3), vx: rand(-6, 6), vy: rand(12, 26), life: 1, seed: rand(0, 6) }); }
  if (effectItem === 'GLITTER' && chance(9)) { const p = { x: duck.x + DW * rand(0.15, 0.85), y: duck.y + DH * rand(0.15, 0.85) }; particles.push({ type: 'glint', x: p.x, y: p.y, vx: 0, vy: 0, life: 1, color: '#ffffff' }); }
  if (effectItem === 'DIAMOND' && chance(3)) { const p = around(); particles.push({ type: 'diamond', x: p.x, y: p.y, vx: 0, vy: -4, life: 1 }); }
  if (effectItem === 'FROST' && chance(0.7)) { const p = around(); particles.push({ type: 'crystal', x: p.x, y: p.y, vx: rand(-4, 4), vy: rand(4, 10), life: 1, seed: rand(0, 6) }); }
  if (effectItem === 'CRYSTALS' && chance(1.2)) { const p = around(); particles.push({ type: 'crystal', x: p.x, y: p.y, vx: rand(-5, 5), vy: rand(-10, -4), life: 1, seed: rand(0, 6) }); }
  if (effectItem === 'SNOWAROUND' && chance(5)) particles.push({ type: 'snow', x: duck.x + DW * rand(-0.2, 1.2), y: duck.y - rand(5, 25) * Math.max(0.6, SIZE), vx: rand(-8, 8), vy: rand(18, 30), life: 1 });
  if (effectItem === 'FROSTFLOOR' && chance(5)) particles.push({ type: 'glint', x: duck.x + DW * rand(-0.15, 1.15), y: duck.y + DH - rand(0, 3), vx: 0, vy: 0, life: 1, color: '#cfe9ff' });
  if (effectItem === 'BREATH' && chance(0.25) && duck.state !== 'sleep') {
    // warmer Atem in der Kälte: kleines weißes Wölkchen aus dem Mund
    const m = mouthPoint();
    const dir = isFlipped() ? -1 : 1;
    for (let i = 0; i < 4; i++) particles.push({ type: 'smoke', x: m.x + dir * 3, y: m.y, vx: dir * rand(8, 16), vy: rand(-6, -2), life: 0.8, seed: rand(0, 6), big: 1.2 });
  }
  if (effectItem === 'BOKEH' && chance(1)) { const p = around(); particles.push({ type: 'bokeh', x: p.x, y: p.y, vx: rand(-3, 3), vy: rand(-6, -2), life: 1, r: rand(3, 7) * Math.max(0.7, SIZE), hue: [45, 200, 320][Math.floor(rand(0, 3))] }); }
  if (mouthItem === 'GOLDPICK' && chance(0.5)) { const m = mouthPoint(); spawn('star', m.x + rand(0, 12), m.y + rand(-4, 2)); }
  if (['GOLDCROWN', 'SIMPLECROWN', 'CHAINBEANIE', 'GOLDHALO'].includes(accessory) && chance(0.7)) {
    spawn('star', duck.x + DW / 2 + rand(-DW * 0.25, DW * 0.25), duck.y + rand(-4, DH * 0.15));
  }
}
let giftX = null; // gesetzt = Geschenk liegt bereit (die Lage wird jedes Bild neu neben der Figur bestimmt)
const giftRows = () => (giftGold ? CHAR.props.GIFTGOLD : CHAR.props.GIFT);
// sichtbarer Bereich (bei mitlaufendem Fenster nur der Ausschnitt um die Figur)
function visibleX() { return FOLLOW ? [view.x || 0, (view.x || 0) + VW] : [0, W]; }
function giftBox() {
  if (!giftReady || SECOND || ball.on || giftX === null) return null;
  const rows = giftRows();
  const px = Math.max(SCALE * 0.9, 12 / rows[0].length); // mindestens ca. 12 Pixel breit, sonst übersieht man es
  const w = rows[0].length * px, h = rows.length * px;
  // immer direkt neben der Figur, nie außerhalb des Fensters und nie über der Figur (sonst nicht anklickbar)
  const gap = Math.max(4, 3 * SCALE * PM);
  const [vx0, vx1] = visibleX();
  const left = duck.x - gap - w, right = duck.x + DW + gap;
  let x;
  if (left >= vx0 + 2) x = left;
  else if (right + w <= vx1 - 2) x = right;
  else x = left >= vx0 ? left : Math.max(vx0 + 2, Math.min(vx1 - w - 2, right)); // sehr schmales Fenster: so gut es geht
  return { x, y: bottomY() + DH - h, w, h, px };
}
function placeGift() {
  if (giftReady && giftX === null) giftX = 0;
}
function overGift(x, y) {
  const g = giftBox();
  if (!g) return false;
  // Trefferfläche mindestens 28 × 28 Pixel, auch bei kleiner Figur
  const padX = Math.max(4, (28 - g.w) / 2), padY = Math.max(4, (28 - g.h) / 2);
  return x >= g.x - padX && x <= g.x + g.w + padX && y >= g.y - padY && y <= g.y + g.h + padY;
}
// Pixel-Bild direkt auf die Hauptleinwand malen – mit den eigenen Farben fein gezeichneter Teile und ihrem Licht
function drawRowsOnScreen(rows, x, y, px, alpha = 1) {
  const pal = PROP_PAL_OF.get(rows) || null;
  const shade = PROP_ROWS.has(rows) ? shadeOf(rows) : null;
  ctx.save();
  ctx.globalAlpha = alpha;
  rows.forEach((line, r) => [...line].forEach((ch, c) => {
    const color = (pal && pal[ch] && ch !== 'X' && ch !== 'x') ? pal[ch] : PROP_PALETTE[ch];
    if (!color) return;
    const f = shade ? shade[r][c] : 0;
    ctx.fillStyle = f ? tone(color, f) : color;
    ctx.fillRect(Math.round(x + c * px), Math.round(y + r * px), Math.ceil(px), Math.ceil(px));
  }));
  ctx.restore();
}
function drawGift(t) {
  const g = giftBox();
  if (g && giftGold && Math.random() < 0.08) spawn('star', g.x + rand(0, g.w), g.y + rand(-4, g.h * 0.5)); // goldenes Päckchen funkelt
  if (g) {
    const hop = Math.floor(t / 1600) % 3 === 0 ? Math.round(Math.abs(Math.sin(t / 120)) * 2 * Math.max(0.6, SIZE)) : 0; // wackelt ab und zu
    drawRowsOnScreen(giftRows(), g.x, g.y - hop, g.px);
  }
  // Auspacken: das Teil springt aus dem Päckchen, wird kurz groß, mit Lichtstrahlen dahinter, und schwebt dann weg
  if (reveal && reveal.until > t && CHAR.props[reveal.item]) {
    const rows = CHAR.props[reveal.item];
    const k = 1 - (reveal.until - t) / 2500; // 0 … 1
    const pop = k < 0.25 ? 1 + 1.7 * Math.sin((k / 0.25) * Math.PI / 2) * (1 - k * 0.4) : 1.45 - Math.min(0.45, (k - 0.25) * 0.9); // federt auf
    const px = SCALE * Math.max(1, pop);
    const w = rows[0].length * px, h = rows.length * px;
    const cx = reveal.x, cy = reveal.y - h / 2 - Math.min(1, k * 1.6) * 34 * Math.max(0.6, SIZE);
    const fade = k > 0.8 ? (1 - k) / 0.2 : 1;
    // Lichtstrahlen und Schein (golden bei seltenen Teilen)
    const R = Math.max(w, h) * 0.95 + 6;
    ctx.save();
    ctx.globalAlpha = 0.55 * fade * Math.min(1, k * 5);
    const glow = ctx.createRadialGradient(cx, cy, 0, cx, cy, R);
    glow.addColorStop(0, reveal.golden ? 'rgba(255, 214, 90, 0.9)' : 'rgba(255, 255, 255, 0.85)');
    glow.addColorStop(1, 'rgba(255, 255, 255, 0)');
    ctx.fillStyle = glow;
    ctx.beginPath(); ctx.arc(cx, cy, R, 0, Math.PI * 2); ctx.fill();
    ctx.fillStyle = reveal.golden ? 'rgba(255, 200, 60, 0.5)' : 'rgba(255, 255, 255, 0.45)';
    for (let i = 0; i < 8; i++) {
      const a0 = t / 900 + (i * Math.PI) / 4;
      ctx.beginPath(); ctx.moveTo(cx, cy);
      ctx.arc(cx, cy, R * 1.25, a0, a0 + 0.16); ctx.closePath(); ctx.fill();
    }
    ctx.restore();
    drawRowsOnScreen(rows, cx - w / 2, cy - h / 2, px, fade);
    // Funken rundherum
    if (Math.random() < 0.35 * fade) spawn('star', cx + rand(-R, R), cy + rand(-R, R) * 0.8);
  }
}
let reveal = null;
function openGift() {
  const g = giftBox();
  if (!g) return;
  giftReady = false;
  const t = now();
  for (let i = 0; i < 24; i++) spawn('confetti', g.x + g.w / 2 + rand(-10, 10), g.y);
  squash(0.9, 1.1, 140);
  duck.lookTarget = { x: g.x + g.w / 2, y: g.y, until: t + 2500 };
  reveal = { item: null, x: g.x + g.w / 2, y: g.y - 6, until: t + 2500 };
  if (bridge && bridge.openGift) bridge.openGift();
  else onGift({ item: Object.keys(CHAR.props).includes('CROWN') ? 'CROWN' : null });
  kick();
}
function onGift({ item, golden, slot }) {
  const PREVIEW = {
    NEONVAPE: 'VAPE', CHEW: 'SNUSCAN', CHAIR: 'DUMBBELL', BED: 'MINITEDDY', BEANBAG: 'BUNNY', HAMMOCK: 'MINITEDDY', SNOWGLOBE: 'STAR',
    ...Object.fromEntries(EFFECTS.map((k) => [k, 'STAR'])),
  };
  if (reveal) { reveal.item = PREVIEW[item] || item; reveal.golden = Boolean(golden); }
  if (golden) {
    glowUntil = now() + 3500;
    for (let i = 0; i < 30; i++) spawn('confetti', duck.x + rand(-DW * 0.5, DW * 1.5), duck.y - rand(0, 60) * Math.max(0.5, SIZE));
  }
  setTimeout(() => {
    react('cheer', now());
    giftX = null;
    if (slot === 'mund') mouthItem = item;
    else if (slot === 'hand') handItem = item;
    else if (slot === 'hals') halsItem = item;
    else if (slot === 'begleiter') buddyItem = item;
    else if (slot === 'kopf') accessory = item; // auch Spiegelbrille (kein Hut, aber Kopf-Teil)
    else if (slot === 'effekt' || SPECIAL_ACCESSORIES.has(item)) effectItem = item;
    else if (item) accessory = item;
    kick();
  }, 1600);
}

// ---------- Pausen-Erinnerung ----------
const work = { start: 0, nextAt: 0 };
let pauseUntil = 0;
function updatePause(t) {
  if (!pauses || !work.start || t < work.nextAt || t - duck.lastKeyAt > 2 * 60 * 1000 || dnd()) return;
  work.nextAt = t + 30 * 60 * 1000; // falls keine Pause: in 30 Minuten wieder
  pauseUntil = t + 12000;
  startAction('stretch', t);
  setTimeout(() => startAction(CHAR.front ? 'wave' : 'hop', now()), 1400);
  kick();
}
function drawPauseSign(t) {
  if (pauseUntil <= t) return;
  const px = Math.max(1, Math.round(1.5 * Math.min(1.6, SIZE + 0.3)));
  ctx.font = `bold ${Math.max(9, Math.round(12 * Math.min(1.5, SIZE + 0.2)))}px "Segoe UI", sans-serif`;
  const text = 'Pause?';
  const w = ctx.measureText(text).width + px * 10;
  const h = Math.max(14, Math.round(18 * Math.min(1.5, SIZE + 0.2)));
  const x = Math.round(duck.x + DW / 2 - w / 2);
  const y = Math.round(duck.y - h - 8 * Math.max(0.6, SIZE) + Math.sin(t / 300) * 2);
  ctx.fillStyle = '#fff7e0';
  ctx.strokeStyle = '#3a2b26';
  ctx.lineWidth = px;
  ctx.fillRect(x, y, w, h);
  ctx.strokeRect(x, y, w, h);
  ctx.fillRect(Math.round(x + w / 2 - px), y + h, px * 2, Math.round(6 * Math.max(0.6, SIZE))); // Stiel
  ctx.fillStyle = '#3a2b26';
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'center';
  ctx.fillText(text, x + w / 2, y + h / 2 + 1);
  ctx.textAlign = 'left';
  ctx.textBaseline = 'alphabetic';
}

// ---------- Abzeichen und Downloads ----------
let medalUntil = 0;
function celebrateBadge() {
  if (dnd()) return;
  const t = now();
  react('cheer', t);
  medalUntil = t + 6000;
  glowUntil = t + 3000;
  for (let i = 0; i < 30; i++) spawn('confetti', duck.x + rand(-DW * 0.5, DW * 1.5), duck.y - rand(10, 60) * Math.max(0.5, SIZE));
  kick();
}
function downloadDone() {
  const t = now();
  if (dnd() || duck.state === 'sleep' || duck.dragging || hanging()) return;
  if (duck.onGround) { duck.onGround = false; duck.vy = -330; squash(0.88, 1.15, 160); }
  duck.happyUntil = t + 1200;
  sparkle(3);
  kick();
}

// ---------- Auf das aktive Fenster springen ----------
let nextWindowJump = 0;
function maybeJumpToWindow(t, r) {
  if (!windowJumps || !bridge || ball.on || duck.state !== 'idle' || !duck.onGround || mood() !== 'awake') return false;
  // sitzt schon auf einem Fenster: nach einer Weile wieder runter nach Hause
  if (perch) {
    if (t > nextWindowJump && r < 0.25) { jumpHome(t); return true; }
    return false;
  }
  if (t < nextWindowJump || r > 0.06) return false;
  const rect = bridge.perchForeground();
  if (!rect) return false;
  nextWindowJump = t + rand(90, 240) * 1000; // so lange bleibt sie mindestens oben
  const x = Math.min(Math.max(duck.x, rect.left + 8), rect.left + rect.width - DW - 8);
  jumpTarget = rect;
  launchTo(x, rect.top - DH);
  return true;
}
// ---------- Fenster-Parkour ----------
// klettert ab und zu auf ein Fenster, läuft auf der Kante, springt von Fenster zu Fenster, sitzt mit baumelnden Beinen
// und springt nach ein paar Minuten wieder nach Hause. Fällt sie von einem Fenster, landet sie auf einem darunter.
const pk = { nextAt: performance.now() + rand(6, 14) * 60 * 1000, list: null, listAt: -Infinity, stepAt: 0, leaveAt: 0, sitUntil: 0 };
function platforms(t, maxAge = 400) {
  if (pk.list && t - pk.listAt < maxAge) return pk.list;
  pk.listAt = t;
  const raw = bridge && bridge.platforms ? bridge.platforms() : (window.__platforms || null);
  pk.list = Array.isArray(raw) ? raw.filter((p) => p && p.top > DH * 0.6 && p.top < H - DH * 0.8 && Array.isArray(p.segs)) : [];
  return pk.list;
}
// Stücke von Oberkanten, auf denen die Figur Platz hat
function spots(list, exceptId) {
  return list.flatMap((p) => (p.id === exceptId ? [] : p.segs
    .map(([a, b]) => ({ p, a: Math.max(a, EDGE()), b: Math.min(b, W - EDGE()) }))
    .filter((s) => s.b - s.a >= DW * 0.9)));
}
// x für die Landung: Mitte der Figur auf dem Stück, möglichst nah an der jetzigen Stelle
const landX = (s) => clamp(duck.x, s.a - DW * 0.25, s.b - DW * 0.75);
function jumpToPlatform(s, t) {
  if (bridge && bridge.adoptPerch && !bridge.adoptPerch(s.p.id)) return false;
  const { left, top, width, height, id } = s.p;
  perch = null;
  jumpTarget = { left, top, width, height, id };
  launchTo(landX(s), top - DH);
  pk.stepAt = t + rand(3000, 6000);
  return true;
}
const parkourFree = (t) => parkourOn && !VISITING && duck.state === 'idle' && duck.onGround && !duck.dragging && !acting(t) && !ball.on
  && !dnd() && !calmNow() && !hardSave() && mood() === 'awake' && (duck.walkTo === null || duck.walkTo === undefined) && !jumpTarget && !duck.exitSide;
function updateParkour(t) {
  if (perch && perch.sit && (t > pk.sitUntil || duck.dragging || !duck.onGround)) { perch.sit = false; if (duck.onGround) duck.y = groundY(); }
  if (!parkourFree(t)) return;
  const k = Math.max(0.6, SIZE);
  // unten an der Taskleiste: ab und zu hinaufklettern
  if (!perch) {
    if (t < pk.nextAt || (!gravity && restBottom !== null)) return;
    pk.nextAt = t + rand(12, 30) * 60 * 1000;
    const cand = spots(platforms(t, 0)).filter((s) => s.p.top > groundY() - 700 * k);
    if (!cand.length) return;
    cand.sort((u, v) => Math.abs(landX(u) - duck.x) - Math.abs(landX(v) - duck.x));
    const s = cand[Math.floor(Math.random() * Math.min(3, cand.length))];
    if (jumpToPlatform(s, t)) { pk.leaveAt = t + rand(2, 5) * 60 * 1000; say('Hopp! 🧗', 1500); }
    return;
  }
  if (perch.side !== 'top' || perch.sit || t < pk.stepAt) return;
  pk.stepAt = t + rand(4000, 9000);
  if (pk.leaveAt && t > pk.leaveAt) { pk.leaveAt = 0; jumpHome(t); return; }
  const r = Math.random();
  if (r < 0.35) {
    // auf der Kante entlanglaufen
    const [lo, hi] = walkBounds();
    if (hi - lo > DW * 0.5) { duck.walkTo = clamp(duck.x + (Math.random() < 0.5 ? -1 : 1) * rand(60, 260) * k, lo, hi); duck.walkForced = true; }
  } else if (r < 0.65) {
    // zum nächsten Fenster springen (nicht zu weit, nicht zu hoch)
    const cand = spots(platforms(t, 0), perch.id).filter((s) => {
      const dx = Math.abs(landX(s) - duck.x), dy = s.p.top - perch.top;
      return dx <= 520 * k && dy >= -260 * k && dy <= 650 * k;
    });
    if (cand.length) jumpToPlatform(cand[Math.floor(Math.random() * cand.length)], t);
  } else if (r < 0.85) {
    // hinsetzen und die Beine baumeln lassen
    perch.sit = true;
    pk.sitUntil = t + rand(8000, 20000);
    duck.y = groundY();
  }
}
// fällt (vom Fenster gerutscht, geworfen): landet auf einer Fensterkante darunter, wenn eine da ist
function landOnPlatform(t, prevY) {
  if (!parkourOn || jumpTarget || duck.vy <= 0 || !(duck.parkourFall || duck.thrown) || VISITING) return false;
  const cx = duck.x + DW / 2;
  for (const p of platforms(t, 300)) {
    if (!(prevY + DH <= p.top + 1 && duck.y + DH >= p.top)) continue;
    if (!p.segs.some(([a, b]) => cx >= a + DW * 0.15 && cx <= b - DW * 0.15)) continue;
    if (bridge && bridge.adoptPerch && !bridge.adoptPerch(p.id)) continue;
    perch = { left: p.left, top: p.top, width: p.width, height: p.height, id: p.id, side: 'top', dy: 0 };
    duck.y = groundY(); duck.vy = 0; duck.vx = 0; duck.onGround = true;
    duck.parkourFall = false; fallStartY = null;
    squash(1.2, 0.84, 160);
    settle();
    pk.stepAt = t + rand(2000, 4000);
    pk.leaveAt = t + rand(1, 3) * 60 * 1000;
    return true;
  }
  return false;
}
function jumpHome(t) {
  perch = null;
  if (bridge) bridge.releasePerch();
  nextWindowJump = t + rand(120, 300) * 1000;
  launchTo(homeX !== null ? homeX : duck.x, bottomY());
}
// Sprung auf einer Wurfparabel genau zu (x, y); oben 40 px Luft
function launchTo(x, y) {
  const k = Math.max(0.4, SIZE); // y-Bewegung wird mit der Größe skaliert (siehe update)
  const g = GRAVITY * k;
  const peak = Math.min(duck.y, y) - 40 * Math.max(0.6, SIZE);
  const up = Math.sqrt(2 * g * Math.max(1, duck.y - peak));
  const down = Math.sqrt(2 * Math.max(1, y - peak) / g);
  const time = up / g + down;
  duck.vy = -up / k;
  duck.vx = (x - duck.x) / time;
  duck.onGround = false;
  duck.walkTo = null;
  fallStartY = null;
  squash(0.85, 1.18, 180);
}

// Rutschen auf dem Bauch: wenig Reibung, Staub, an Rändern abprallen
function updateSlide(dt, t) {
  duck.x += duck.vx * dt;
  duck.vx *= Math.exp(-1.4 * dt);
  if (!perch && (duck.x < EDGE() || duck.x > W - DW - EDGE())) { duck.x = Math.min(Math.max(duck.x, EDGE()), W - DW - EDGE()); duck.vx *= -0.6; }
  if (perch && offEdge()) { duck.sliding = false; checkPerchEdge(); return; }
  if (Math.random() < dt * 12 && !hardSave()) {
    particles.push({ type: 'dust', x: duck.x + (duck.vx > 0 ? 0 : DW), y: groundY() + DH - 4,
      vx: -Math.sign(duck.vx) * rand(20, 50), vy: rand(-15, -5), life: 1 });
  }
  if (Math.abs(duck.vx) < 25) {
    duck.sliding = false;
    duck.vx = 0;
    startAction('stretch', t); // wieder aufstehen
    settle();
  }
}

// Nach Wurf oder Rutschpartie zur Ruhe gekommen: hier ist der neue Stammplatz
function settle() {
  if (!duck.thrown) return;
  if (perch) { duck.thrown = false; return; } // auf einem Fenster: Stammplatz bleibt
  duck.thrown = false;
  if (!gravity) restBottom = Math.round(Math.min(duck.y, bottomY()) + DH);
  saveHome(gravity ? null : restBottom);
}

// ---------- Bildrate: nur so oft zeichnen wie nötig (spart Akku) ----------
// Dauer-Effekte halten die Bildrate nicht hoch (sie sehen auch mit 15 Bildern/s gut aus)
const AMBIENT_FX = new Set(['rain', 'snow', 'steam', 'flame', 'spark', 'rainbow', 'smoke', 'crumb', 'wisp', 'fizz', 'gold', 'glint', 'diamond', 'crystal', 'bokeh']);
let lastCursorMove = 0;
function targetFps(t) {
  const busy = duck.dragging || duck.sliding || ball.on || pauseUntil > t || (duck.walkTo !== null && duck.walkTo !== undefined) || !duck.onGround || particles.some((p) => !AMBIENT_FX.has(p.type)) || isTyping(t) || acting(t)
    || micMouth() > 0 || duck.happyUntil > t || duck.beakUntil > t || t - duck.squash.start < duck.squash.ms
    || (hoverSince && t - hoverSince < 1200);
  // Bilder pro Sekunde je Stufe: [Bewegung, Zeiger bewegt, Ruhe, Schlaf]
  const LEVELS = { 1: [30, 20, 10, 5], 2: [20, 12, 6, 3], 3: [10, 4, 2, 1] };
  if (energy) {
    const [moving, pointer, rest, sleep] = LEVELS[energy];
    if (busy) return moving;
    if (t - lastCursorMove < 400) return pointer;
    return duck.state === 'sleep' ? sleep : rest;
  }
  // schnelle Bewegung (ziehen, fliegen, laufen, Ball) flüssig mit 60, sonst reichen 30 (Tippen, Wippen, kleine Aktionen)
  const fast = duck.dragging || duck.sliding || ball.on || !duck.onGround || (duck.walkTo !== null && duck.walkTo !== undefined);
  if (busy) return onBattery || !fast ? 30 : 60;
  if (t - lastCursorMove < 400) return 30;  // Augen folgen dem Zeiger
  if (duck.state === 'sleep') return 8;
  if (weatherFalling()) return 20;           // Regen/Schnee
  return 15;                                 // ruhig sitzen, atmen, blinzeln
}

let last = now();
// Es gibt immer genau einen geplanten nächsten Schritt: entweder ein Bild (raf) oder eine Wartezeit (wait).
let next = null;
function schedule(fps) {
  if (fps >= 60) next = { kind: 'raf', id: requestAnimationFrame(loop) };
  else {
    next = {
      kind: 'wait',
      id: setTimeout(() => { next = { kind: 'raf', id: requestAnimationFrame(loop) }; }, 1000 / fps),
    };
  }
}
function loop(t) {
  next = null;
  const dt = Math.min((t - last) / 1000, 0.15);
  last = t;
  update(dt, t);
  draw(t);
  schedule(targetFps(t));
}
// Bei Eingaben sofort weiterzeichnen statt auf den nächsten langsamen Takt zu warten
function kick() {
  if (!next || next.kind !== 'wait') return; // schon ein Bild geplant
  if (hardSave()) return; // Hart: nicht extra aufwecken, der nächste Takt kommt sowieso
  clearTimeout(next.id);
  next = { kind: 'raf', id: requestAnimationFrame(loop) };
}
schedule(60);

// Begrüßung beim Start: Mini-Claude winkt, die Ente streckt sich und hüpft
setTimeout(() => {
  const t = now();
  if (dnd()) return;
  if (isBirthday()) { react('cheer', t); nextConfetti = 0; return; }
  if (CHAR.front) startAction('wave', t);
  else { startAction('stretch', t); setTimeout(() => startAction('hop', now()), 1300); }
}, 900);

// Wecker / Timer: klingelt und hüpft (höchstens 30 s), bis man auf die Figur klickt
let ringing = false;
let ringTimer = null;
function stopRing() {
  ringing = false;
  clearInterval(ringTimer);
  if (duck.action === 'alarm') duck.action = null;
}
function ring() {
  const t = now();
  lastActivity = t;
  ringing = true;
  startAction('alarm', t);
  clearInterval(ringTimer);
  ringTimer = setInterval(() => {
    const n = now();
    if (duck.action !== 'alarm' || !acting(n)) { stopRing(); return; }
    if (duck.onGround && !duck.dragging) { duck.onGround = false; duck.vy = -260; squash(0.9, 1.1, 120); }
    spawn('bang', duck.x + DW * 0.5, duck.y - 6);
    kick();
  }, 650);
  kick();
}

// ---------- Füttern ----------
// Der Snack ploppt mit Funkeln über ihr auf und segelt im Bogen herunter. Sie schaut hoch, macht den Mund auf
// und schnappt ihn mit einem kleinen Hüpfer. Dann drei Bissen (der Snack wird kleiner, Krümel fliegen),
// zum Schluss zufrieden mit Herzen.
// Lieblingsessen je Figur (kommt öfter und freut sie besonders)
const FAVORITE_FOOD = { claude: 'PIZZA', kuschel: 'PANCAKES', igel: 'APPLE', mokka: 'CROISSANT', orangi: 'BURGER', monsti: 'POPCORN' };
const FOODS = ['DOENER', 'PIZZA', 'BURGER', 'FRIES', 'TACO', 'PRETZEL', 'PASTA', 'DONUT', 'ICECREAM', 'CROISSANT', 'PANCAKES', 'CHOCOLATE', 'MUFFIN', 'MELON', 'BANANA', 'POPCORN', 'APPLE', 'COOKIE'];
const FOOD_COLOR = {
  APPLE: '#e2463d', COOKIE: '#c9954f',
  DOENER: '#c9954f', PIZZA: '#f2cf63', BURGER: '#b8913f', FRIES: '#f2cf63', TACO: '#efd27c', PRETZEL: '#8a5a30',
  PASTA: '#e2463d', DONUT: '#f6a3bd', ICECREAM: '#f6a3bd', CROISSANT: '#d9a35a', PANCAKES: '#efd27c',
  CHOCOLATE: '#5a3418', MUFFIN: '#5a3418', MELON: '#e2463d', BANANA: '#f2cf63', POPCORN: '#ffffff',
};
let lastFood = null;
function pickFood() {
  const fav = FAVORITE_FOOD[CHAR.id];
  if (fav && Math.random() < 0.35) return fav;
  let f;
  do { f = FOODS[Math.floor(Math.random() * FOODS.length)]; } while (f === lastFood);
  return f;
}
let meal = null; // { food, bites, nextBite } während sie isst
function mouthPoint() {
  if (CHAR.front) return { x: duck.x + DW / 2, y: duck.y + DH * 0.55 };
  return { x: duck.x + DW * (isFlipped() ? 0.18 : 0.82), y: duck.y + DH * 0.38 };
}
function feed() {
  const t = now();
  if (munchiesUntil > t) { munchiesUntil = 0; duck.happyUntil = t + 1500; for (let i = 0; i < 3; i++) spawn('heart', duck.x + DW * rand(0.2, 0.8), duck.y); }
  if (meal || particles.some((p) => p.type === 'food')) return; // isst gerade schon
  wake();
  if (duck.state === 'sleep') { duck.state = 'idle'; duck.until = t + 6000; }
  stopWalk();
  const food = pickFood();
  lastFood = food;
  const m = mouthPoint();
  const side = Math.random() < 0.5 ? -1 : 1;
  const k = Math.max(0.6, SIZE);
  const start = { x: m.x + side * 55 * k, y: m.y - 110 * k };
  // Funkeln, wo der Snack erscheint
  for (let i = 0; i < 4; i++) spawn('star', start.x + rand(-8, 8), start.y + rand(-6, 6));
  // Bogen so berechnet, dass der Snack nach ~0,9 s am Mund ankommt
  const flight = 0.9;
  const g = 420;
  particles.push({ type: 'food', food, x: start.x, y: start.y, vx: (m.x - start.x) / flight,
    vy: (m.y - start.y - 0.5 * g * flight * flight) / flight, g, life: 1, spin: 0, t0: t });
  duck.happyUntil = t + 600;
  kick();
}
function updateFood(p, dt) {
  p.vy += p.g * dt;
  p.life = 1;
  p.spin += dt * 5; // dreht sich langsamer, man erkennt das Essen besser
  const m = mouthPoint();
  const t = now();
  // schaut dem Snack nach, Mund geht auf, kurz vorher ein kleiner Schnapp-Hüpfer
  duck.lookTarget = { x: p.x, y: p.y, until: t + 200 };
  const left = Math.hypot(m.x - p.x, m.y - p.y);
  if (left < 70 * Math.max(0.6, SIZE)) duck.beakUntil = t + 150;
  if (!p.hopped && left < 40 * Math.max(0.6, SIZE) && duck.onGround && !hanging()) {
    p.hopped = true;
    duck.onGround = false;
    duck.vy = -230;
    squash(0.88, 1.14, 140);
  }
  if (p.vy > 0 && p.y >= m.y - 6 || t - p.t0 > 2500) {
    p.life = 0;
    startMeal(p.food);
  }
}
function startMeal(food) {
  const t = now();
  meal = { food, bites: 3, nextBite: t + 350 };
  ACTIONS.eat = ACTIONS.eat || { frames: ['chew1', 'chew2'], step: 160, ms: 2600 };
  startAction('eat', t);
  duck.until = t + 4500;
  squash(1.12, 0.9, 160); // „Hamm!“
  kick();
}
function updateMeal(t) {
  if (!meal || t < meal.nextBite) return;
  meal.bites--;
  meal.nextBite = t + 700;
  const m = mouthPoint();
  const color = FOOD_COLOR[meal.food] || '#e9dcc6';
  // Bissen: Backen blähen sich, Krümel fliegen in der Farbe des Snacks
  squash(1.08, 0.94, 130);
  const n = meal.food === 'POPCORN' ? 10 : 5;
  for (let i = 0; i < n; i++) particles.push({ type: 'crumb', x: m.x + rand(-4, 4), y: m.y, vx: rand(-70, 70), vy: rand(-110, -40), life: 1, color: meal.food === 'POPCORN' && i % 3 === 0 ? '#f2cf63' : color });
  if (meal.bites <= 0) {
    const food = meal.food;
    const favorite = FAVORITE_FOOD[CHAR.id] === food;
    meal = null;
    duck.action = null;
    duck.happyUntil = t + 2600;
    // richtig zufrieden: viele Herzen, Funkeln, ein kleiner Freudentanz (beim Lieblingsessen auch Konfetti)
    [0, 180, 360, 540, 720].forEach((ms) => setTimeout(() => spawn('heart', duck.x + DW * rand(0.15, 0.85), duck.y + DH * 0.1), ms));
    sparkle(favorite ? 8 : 5);
    if (favorite) for (let i = 0; i < 16; i++) spawn('confetti', duck.x + DW * rand(0, 1), duck.y - rand(0, 30));
    setTimeout(() => { if (duck.onGround && !duck.dragging && !acting(now())) startAction(CHAR.front ? 'dance' : 'bounce', now()); }, 500);
    // Extras: Kerne spucken, Bananenschale bleibt kurz liegen
    if (food === 'MELON') {
      const dir = isFlipped() ? -1 : 1;
      [300, 500, 700].forEach((ms) => setTimeout(() => { const mm = mouthPoint(); particles.push({ type: 'crumb', x: mm.x, y: mm.y, vx: dir * rand(80, 130), vy: rand(-140, -90), life: 1.6, color: '#1c1416' }); }, ms));
    }
    if (food === 'BANANA') particles.push({ type: 'peel', x: duck.x + DW * (isFlipped() ? -0.25 : 1.05), y: groundY() + DH - 3 * fxPx() * 2, vx: 0, vy: 0, life: 1 });
    if (Math.random() < 0.35) setTimeout(() => { if (!duck.dragging) startAction('burp', now()); }, 3200); // Bäuerchen
    lastAttention = t;
    moodPing('feed', favorite ? 20 : 15);
    stat('gefuettert');
  }
  kick();
}
// der Snack am Mund wird mit jedem Bissen kleiner
function drawMeal() {
  if (!meal) return;
  const rows = CHAR.props[meal.food];
  const px = fxPx();
  const cols = Math.max(1, Math.ceil(rows[0].length * meal.bites / 3));
  const m = mouthPoint();
  const part = rows.map((r) => r.slice(0, cols));
  drawSmall(part, m.x - (cols * px) / 2, m.y - rows.length * px * 0.6, px);
}

// neuer Tipp-Rekord: Jubel mit Konfetti (Axolotl feiert doppelt)
function celebrateRecord() {
  if (dnd()) return;
  react('cheer', now());
  const n = 16;
  for (let i = 0; i < n; i++) spawn('confetti', duck.x + rand(-DW * 0.4, DW * 1.4), duck.y - rand(10, 50) * Math.max(0.5, SIZE));
  kick();
}

// Ein Fenster wird nah an der Figur verschoben: hinschauen, bei Berührung erschrecken
let windowStartle = 0;
function onWindowMove(r) {
  if (dnd() || duck.dragging) return;
  const t = now();
  const dx = Math.max(r.x - (duck.x + DW), duck.x - (r.x + r.width), 0);
  const dy = Math.max(r.y - (duck.y + DH), duck.y - (r.y + r.height), 0);
  const dist = Math.hypot(dx, dy);
  if (dist > 160 * Math.max(0.6, SIZE)) return;
  // auf den nächsten Punkt des Fensters schauen
  const tx = Math.min(Math.max(duck.x + DW / 2, r.x), r.x + r.width);
  const ty = Math.min(Math.max(duck.y + DH / 2, r.y), r.y + r.height);
  duck.lookTarget = { x: tx, y: ty, until: t + 1500 };
  if (dist === 0 && t > windowStartle) {
    // Fenster schiebt sich über die Figur: aufwachen und erschrecken
    windowStartle = t + 6000;
    wake();
    react('startle', t);
  }
  kick();
}

// Einstellungen aus dem Menü übernehmen
function applyAppSettings(s) {
  energy = energyLevel(s.energiesparen);
  const g = s.schwerkraft !== false;
  if (g !== gravity) {
    gravity = g;
    if (gravity) { restBottom = null; duck.onGround = false; } // fällt wieder runter
    else restBottom = Math.round(duck.y + DH);                  // bleibt, wo sie gerade ist
  }
  extras = s.extras || {};
  sitOnWindows = Boolean(s.aufFenstern);
  walking = Boolean(s.laufen);
  windowJumps = Boolean(s.fensterSpringen) && !SECOND;
  parkourOn = s.parkour !== false && !SECOND;
  lively = ['ruhig', 'normal', 'lebhaft'].includes(s.lebhaft) ? s.lebhaft : 'ruhig';
  appReact = s.appReaktionen !== false; pcReact = s.pcZeit !== false; mouseReact = s.mausReaktionen !== false;
  symbolMode = s.symbole !== false; autoRuhe = s.autoRuhe !== false; drinkOn = s.trinken !== false && !SECOND;
  const gold = Array.isArray(s.goldTeile) ? s.goldTeile.map(String) : [];
  if (gold.join() !== goldTeile.join()) {
    const removed = goldTeile.some((k) => !gold.includes(k));
    goldTeile = gold;
    // Gold wieder aus: Farben neu laden (Figur bleibt mit den Füßen, wo sie ist)
    if (removed && CHAR) { const bottom = duck.y + DH; applyCharacter(CHAR.id); duck.y = bottom - DH; } else applyGold();
    frameCache.clear();
  }
  if (SECOND) sitOnWindows = false; // nur die Haupt-Figur setzt sich auf Fenster
  twoPets = Boolean(s.zweiteFigur);
  playTogether = s.zusammenSpielen !== false;
  if (s.charakter && typeof s.charakter === 'object') trait = s.charakter;
  pauses = s.pausen !== false && !SECOND; // eine Erinnerung reicht
  moodOn = s.launeAn !== false;
  accessory = s.zubehoer || null;
  effectItem = s.zubehoerEffekt || null;
  mouthItem = s.zubehoerMund || null;
  buddyItem = s.zubehoerBegleiter || null;
  handItem = s.zubehoerHand || null;
  halsItem = s.zubehoerHals || null;
  catchGame = Boolean(s.fangen) && !SECOND;
  const r = s.rauchen || {};
  smokeCfg = { self: r.selbst !== false, rate: { selten: 0.4, normal: 1, oft: 2.2 }[r.oft] || 1, burn: r.abbrennen !== false, high: r.effekt !== false };
  giftReady = Boolean(s.geschenk) && !SECOND;
  giftGold = Boolean(s.geschenkGold);
  petName = (SECOND ? s.name2 : s.name) || '';
  if (!giftReady) giftX = null;
  if (typeof s.laune === 'number') moodValue = s.laune;
  if (!sitOnWindows && !windowJumps && perch) { perch = null; duck.onGround = false; fallStartY = duck.y; }
  // Hart: Mikrofon-Auswertung aus (kostet die meiste Rechenzeit)
  if (hardSave()) setMic(false);
  const wasDnd = dnd();
  dndUntil = s.nichtStoerenBis || 0;
  if (dnd()) { duck.state = 'sleep'; duck.until = now() + 1e9; duck.action = null; }
  else if (wasDnd) { lastActivity = now(); duck.until = 0; wake(); }
}

// ---------- Maus ----------
// Trefferfläche: nie kleiner als 14 px, damit man auch eine winzige Figur noch greifen kann
function overDuck(x, y) {
  const grow = Math.max(0, (14 - Math.min(DW, DH)) / 2);
  return x >= duck.x - grow && x <= duck.x + DW + grow && y >= duck.y - grow && y <= duck.y + DH + grow;
}
let passThrough = true;
function setPassThrough(v) {
  if (v === passThrough) return;
  passThrough = v;
  if (bridge) bridge.setIgnoreMouse(v);
}

// gestreichelt oder angeklickt: Traurigkeit ist sofort vorbei
function cheerUp() {
  if (duck.action === 'sad') {
    duck.action = null;
    for (let i = 0; i < 3; i++) spawn('heart', duck.x + rand(0, DW), duck.y + rand(0, DH * 0.3));
  }
  lastAttention = now();
}

// Zeiger zwei Mal um die Figur kreisen lassen: ihr wird vom Hinterherschauen schwindelig
const circle = { angle: null, sum: 0, at: 0, cooldown: 0 };
function trackCircle(x, y) {
  const t = now();
  const cx = duck.x + DW / 2;
  const cy = duck.y + DH / 2;
  const d = Math.hypot(x - cx, y - cy);
  if (d < Math.max(DW, DH) * 0.6 || d > 220 || t - circle.at > 700 || duck.dragging || dnd()) {
    circle.angle = null; circle.sum = 0; circle.at = t; return;
  }
  const a = Math.atan2(y - cy, x - cx);
  if (circle.angle !== null) {
    let da = a - circle.angle;
    if (da > Math.PI) da -= Math.PI * 2;
    if (da < -Math.PI) da += Math.PI * 2;
    circle.sum += da;
  }
  circle.angle = a;
  circle.at = t;
  if (Math.abs(circle.sum) > Math.PI * 4 && t > circle.cooldown) {
    circle.sum = 0;
    circle.cooldown = t + 15000;
    wake();
    react('dizzy', t);
  }
}

// Streicheln mit gedrückter rechter Maustaste: über die Figur fahren
let rightHeld = false;
let rightRub = 0; // wie weit seit dem Drücken über der Figur gerieben wurde
let rubHearts = 0;
function setRightHeld(down) {
  rightHeld = down;
  if (down) rightRub = 0;
}
function rubPet(dist) {
  const t = now();
  rightRub += dist;
  duck.happyUntil = t + 400; // schaut glücklich, solange gestreichelt wird
  hoverSince = 0;
  if (!duck.dragging && duck.onGround && Math.random() < 0.15) squash(1.06, 0.95, 120); // kuschelt sich an
  rubHearts += dist;
  if (rubHearts > 300) {
    rubHearts = 0;
    spawn('heart', duck.x + rand(0.15, 0.85) * DW, duck.y + rand(0, DH * 0.3));
    cheerUp();
    wake();
    moodPing('pet', 4, 20000);
    stat('gestreichelt');
    if (CHAR.cuddly && !acting(t) && Math.random() < 0.3) { startAction('nap', t); duck.until = t + ACTIONS.nap.ms; }
  }
  kick();
}

// Maus: schnell an der Figur vorbeigesaust → erschrickt (höchstens alle 2 Minuten)
const mouseFx = { at: 0, x: -1, y: -1, startleAt: 0, heartAt: 0 };
function mouseReactions(x, y) {
  const t = now();
  if (mouseReact && mouseFx.x >= 0 && !dnd() && !duck.dragging && duck.state !== 'sleep' && t > mouseFx.startleAt) {
    const dt = Math.max(1, t - mouseFx.at), dist = Math.hypot(x - mouseFx.x, y - mouseFx.y);
    const cx = duck.x + DW / 2, cy = duck.y + DH / 2;
    const near = Math.hypot(x - cx, y - cy) < Math.max(DW, DH) * 1.1 && !overDuck(x, y);
    if (near && dist / dt > 4 && dist > 60) { mouseFx.startleAt = t + 2 * 60 * 1000; react('startle', t); }
  }
  mouseFx.at = t; mouseFx.x = x; mouseFx.y = y;
}
function moveCursor(x, y) {
  mouseReactions(x, y);
  trackCircle(x, y);
  checkTickle(x, y);
  if (rightHeld && !dnd() && overDuck(x, y) && cursor.x >= 0) rubPet(Math.abs(x - cursor.x) + Math.abs(y - cursor.y));
  // Streicheln: Maus über der Figur hin und her bewegen
  if (!duck.dragging && !dnd() && overDuck(x, y) && cursor.x >= 0) {
    pet.amount += Math.abs(x - cursor.x) + Math.abs(y - cursor.y);
    if (pet.amount > 600) {
      pet.amount = 0;
      duck.happyUntil = now() + 1200;
      cheerUp();
      wake();
      for (let i = 0; i < 2; i++) spawn('heart', duck.x + rand(0, DW), duck.y + rand(0, DH * 0.3));
      moodPing('pet', 4, 20000);
      stat('gestreichelt');
      if (CHAR.cuddly && !acting(now())) { startAction('nap', now()); duck.until = now() + ACTIONS.nap.ms; }
    }
  }
  // Zeiger ruht auf der Figur (nur wenn er still steht und nichts anderes los ist)
  const still = Math.abs(x - cursor.x) + Math.abs(y - cursor.y) <= 2;
  if (overDuck(x, y) && !duck.dragging && !dnd()) {
    if (!hoverSince || !still) hoverSince = still ? (hoverSince || now()) : now();
  } else hoverSince = 0;
  if (Math.abs(x - cursor.x) + Math.abs(y - cursor.y) > 2 && !dnd()) {
    lastActivity = now();
    lastCursorMove = lastActivity;
    kick();
  }
  cursor.x = x;
  cursor.y = y;
}

// Mausposition im Arbeitsbereich (das App-Fenster bewegt sich, darum Bildschirm-Koordinaten)
const mouseX = (e) => (FOLLOW ? e.screenX - AREA.x : e.clientX);
const mouseY = (e) => (FOLLOW ? e.screenY - AREA.y : e.clientY);

window.addEventListener('mousemove', (e) => {
  const x = mouseX(e);
  const y = mouseY(e);
  if (!bridge) moveCursor(x, y);
  if ((e.buttons & 2) && !rightHeld) setRightHeld(true);
  if (ball.held) { moveHeldBall(x, y); return; }
  if (duck.dragging) {
    duck.x = x - duck.dragDX;
    duck.y = Math.min(y - duck.dragDY, bottomY());
    dragTrail.push({ x, y, t: now() });
    while (dragTrail.length > 6) dragTrail.shift();
    probeEdge();
    if (Math.abs(x - duck.downAt.x) + Math.abs(y - duck.downAt.y) > 6) duck.downAt.moved = true;
    return;
  }
  setPassThrough(!overDuck(x, y) && !overBall(x, y) && !overGift(x, y));
});

const dragTrail = []; // letzte Mauspositionen beim Ziehen (für den Wurf)
// Beim Ziehen regelmäßig nachsehen, ob die Figur gerade an einem Fensterrand ist
let edgeUnder = null;
let probing = false;
let lastProbe = 0;
function probeEdge() {
  if (!sitOnWindows || !bridge || probing || now() - lastProbe < 90) return;
  probing = true;
  lastProbe = now();
  bridge.probePerch({ x: duck.x, y: duck.y, width: DW, height: DH }).then((side) => {
    probing = false;
    const was = edgeUnder;
    edgeUnder = duck.dragging ? side : null;
    if (edgeUnder && !was) squash(1.1, 0.92, 120); // kleines „Hier!“
    kick();
  }, () => { probing = false; });
}
window.addEventListener('mousedown', (e) => {
  if (e.button !== 0) return;
  const x = mouseX(e);
  const y = mouseY(e);
  if (overGift(x, y)) { openGift(); return; } // Geschenk auspacken (hat Vorrang, liegt nie über der Figur)
  if (overBall(x, y)) { grabBall(x, y); return; } // Ball festhalten (oder Klick: hochspielen), hat Vorrang vor der Figur
  if (!overDuck(x, y)) return;
  duck.dragging = true;
  duck.onGround = false;
  duck.dragDX = x - duck.x;
  duck.dragDY = y - duck.y;
  duck.downAt = { x, y, moved: false };
  duck.action = null;
  duck.sliding = false;
  duck.vx = 0;
  dragTrail.length = 0;
  if ((perch || jumpTarget) && bridge) bridge.releasePerch();
  perch = null;
  stopWalk();
  sneak = false;
  meal = null;
  ball.carried = false;
  jumpTarget = null;
  edgeUnder = null;
  wake();
  kick();
});

// Klick: kleiner Hüpfer; Ziehen: neuer Stammplatz
window.addEventListener('mouseup', (e) => {
  if (e.button === 0 && ball.held) { releaseBall(mouseX(e)); return; }
  if (e.button !== 0 || !duck.dragging) return;
  duck.dragging = false;
  edgeUnder = null;
  duck.until = now() + rand(1500, 3000);
  if (!duck.downAt.moved) {
    const t = now();
    if (dnd()) { duck.vy = 0; return; }
    cheerUp();
    moodPing('click', 1, 30000);
    // Pausenschild: Klick = „ok, mache Pause“
    if (pauseUntil > t) { pauseUntil = 0; duck.happyUntil = t + 1500; for (let i = 0; i < 3; i++) spawn('heart', duck.x + rand(0, DW), duck.y + rand(0, DH * 0.3)); return; }
    // Wecker klingelt: Klick macht ihn aus
    if (ringing) {
      stopRing(); duck.vy = 0; duck.onGround = true; duck.happyUntil = t + 1500;
      for (let i = 0; i < 3; i++) spawn('heart', duck.x + rand(0, DW), duck.y + rand(0, DH * 0.3));
      return;
    }
    // ganz oft hintereinander geklickt: schwindelig
    clickTimes.push(t);
    while (clickTimes.length && clickTimes[0] < t - 2500) clickTimes.shift();
    if (clickTimes.length >= 5) {
      clickTimes.length = 0;
      duck.vy = 0;
      react('dizzy', t);
      return;
    }
    // Abklatschen: Zeiger ruht auf ihr (sie reckt die Arme), dann Klick
    if (hoverSince && t - hoverSince > 800 && !hanging()) {
      hoverSince = 0;
      moodPing('highfive', 5, 10000);
      stat('abgeklatscht');
      react('cheer', t);
      for (let i = 0; i < 4; i++) spawn('heart', duck.x + rand(0, DW), duck.y + rand(0, DH * 0.3));
      return;
    }
    // beim Verstecken erwischt: erschrickt und lacht
    if (duck.action === 'peek' && acting(t)) {
      react('startle', t);
      setTimeout(() => { duck.happyUntil = now() + 1500; sparkle(4); }, 700);
      return;
    }
    // Figuren mit Armen: Klick auf einen Arm → winkt mit genau diesem Arm
    if (CHAR.front && CHAR.arms) {
      const local = (duck.downAt.x - duck.x) / SCALE;
      if (local < WIDTH * 0.18 || local > WIDTH * 0.82) {
        duck.vy = 0;
        duck.onGround = true;
        startAction(local < WIDTH / 2 ? 'waveL' : 'wave', t);
        return;
      }
    }
    // mit Mund-Teil: Klick benutzt es (Zug nehmen, tröten, Blasen …)
    if (useMouthItem(t) || (!mouthItem && useBuddy(t))) { duck.vy = 0; duck.onGround = true; return; }
    duck.beakUntil = t + 220;
    duck.vy = -420;
    squash(0.88, 1.14, 160);
    duck.happyUntil = t + 600;
  } else {
    fallStartY = duck.y; // merken, wie hoch sie losgelassen wurde
    duck.vy = 0;
    duck.x = Math.min(Math.max(duck.x, EDGE()), W - DW - EDGE());
    // auf einer Fensterkante losgelassen: dort sitzen bleiben (hat Vorrang vor dem Werfen)
    if (sitOnWindows && bridge && !ball.on) {
      const edge = bridge.findPerch({ x: duck.x, y: duck.y, width: DW, height: DH });
      if (edge) {
        attachPerch(edge.rect, edge.side);
        return; // Stammplatz an der Taskleiste bleibt, wie er war
      }
    }
    // Schwung mitnehmen: schnell losgelassen = geworfen
    const first = dragTrail[0];
    const lastP = dragTrail[dragTrail.length - 1];
    const span = first && lastP ? (lastP.t - first.t) / 1000 : 0;
    if (gravity && span > 0.01 && now() - lastP.t < 80) {
      const vx = (lastP.x - first.x) / span;
      const vy = (lastP.y - first.y) / span;
      if (Math.abs(vx) > 250 || vy < -350) {
        duck.vx = Math.max(-1800, Math.min(1800, vx));
        duck.vy = Math.max(-1400, Math.min(0, vy));
        duck.thrown = true;
        duck.bounces = 0;
        stat('geworfen');
        lastAttention = now();
        return;
      }
    }
    if (!gravity) restBottom = Math.round(Math.min(duck.y, bottomY()) + DH);
    saveHome(gravity ? null : restBottom);
  }
});

// Fehlersuche „Auf Fenster setzen“: ins Fehler-Log der App schreiben
const flog = (text) => { if (bridge && bridge.log) bridge.log(text); };

// Bezugspunkt je Kante: rechts hängt sie am rechten Rand, unten am unteren Rand
const perchAnchorX = (p) => (p.side === 'right' ? p.left + p.width : p.left);
const perchAnchorY = (p) => (p.side === 'bottom' ? p.top + p.height : p.top);
const hanging = () => Boolean(perch && perch.side !== 'top');
// oben: Mitte der Figur darf ein Stück über die Ecke hinausragen
const offEdge = () => {
  const cx = duck.x + DW / 2;
  return cx < perch.left - DW * 0.2 || cx > perch.left + perch.width + DW * 0.2;
};
const clamp = (v, lo, hi) => Math.min(Math.max(v, lo), Math.max(lo, hi));
function attachPerch(rect, side) {
  const right = rect.left + rect.width;
  const bottom = rect.top + rect.height;
  let y = duck.y;
  if (side === 'top') { duck.x = clamp(duck.x, rect.left - DW * 0.6, right - DW * 0.4); y = rect.top - DH; }
  if (side === 'bottom') { duck.x = clamp(duck.x, rect.left - DW * 0.3, right - DW * 0.7); y = bottom - DH * 0.15; }
  if (side === 'left' || side === 'right') {
    duck.x = side === 'left' ? rect.left - DW * 0.75 : right - DW * 0.25;
    y = clamp(duck.y, rect.top - DH * 0.3, bottom - DH * 0.7);
    if (!CHAR.front) turnTo(side === 'left' ? 1 : -1); // zum Fenster schauen
  }
  perch = { ...rect, side, dy: 0 };
  perch.dy = y - perchAnchorY(perch);
  flog(`sitzt ${side} bei ${Math.round(duck.x)},${Math.round(y)} Fenster ${Math.round(rect.left)},${Math.round(rect.top)} ${Math.round(rect.width)}x${Math.round(rect.height)}`);
  duck.y = y;
  Object.assign(duck, { onGround: true, vx: 0, vy: 0, walkTo: null });
  fallStartY = null;
  squash(1.15, 0.88, 140);
}

// Das Fenster unter der Figur hat sich bewegt (oder ist weg)
function onPerch(rect) {
  if (jumpTarget) { jumpTarget = rect ? { ...rect, id: jumpTarget.id } : null; return; } // Fenster bewegt sich während des Sprungs
  if (!perch) return;
  if (!rect) {
    // Fenster geschlossen oder minimiert: abspringen und zurück nach Hause
    flog('Fenster weg: springt ab');
    perch = null;
    duck.onGround = false;
    duck.vy = -380;
    duck.vx = (duck.x + DW / 2 < W / 2 ? 1 : -1) * 140;
    fallStartY = null;
    spawn('bang', duck.x + DW / 2, duck.y - 4);
    duck.returnHomeAt = now() + 2500;
    return;
  }
  if (duck.dragging) return;
  const next = { ...rect, side: perch.side, dy: perch.dy, id: perch.id, sit: perch.sit };
  const dx = perchAnchorX(next) - perchAnchorX(perch);
  const dy = perchAnchorY(next) - perchAnchorY(perch);
  // Parkour: Fenster ruckartig weggeschoben, es rutscht unter ihr weg und sie fällt (bleibt, wo sie war)
  if (parkourOn && perch.side === 'top' && Math.abs(dx) > 70 && duck.onGround) {
    flog('Fenster weggeschoben: fällt');
    perch = null;
    if (bridge) bridge.releasePerch();
    duck.onGround = false; duck.vy = 0; duck.vx = 0;
    duck.parkourFall = true; fallStartY = duck.y;
    spawn('bang', duck.x + DW / 2, duck.y - 4);
    duck.returnHomeAt = now() + 4000;
    kick();
    return;
  }
  duck.x += dx; // mitfahren (auch beim Größerziehen)
  perch = next;
  // Fenster wird geschüttelt: purzelt runter; schnell verschoben: genießt die Fahrt
  const t = now();
  if (t - shake.at > 600) shake.flips = 0;
  if (Math.abs(dx) > 12) {
    if (shake.lastDx && Math.sign(dx) !== Math.sign(shake.lastDx)) shake.flips++;
    shake.lastDx = dx;
    shake.at = t;
  }
  if (shake.flips >= 4) {
    shake.flips = 0;
    flog('Fenster geschüttelt: purzelt runter');
    perch = null;
    if (bridge) bridge.releasePerch();
    duck.onGround = false;
    duck.vy = -250;
    fallStartY = duck.y - 1000; // landet schwindelig
    duck.returnHomeAt = t + 4000;
    return;
  }
  if (Math.abs(dx) + Math.abs(dy) > 30 && !hanging()) { squash(0.92, 1.08, 110); duck.happyUntil = t + 400; }
  if (duck.onGround) duck.y = groundY();
  kick();
}
const shake = { lastDx: 0, flips: 0, at: 0 };
// über die Kante hinaus gerutscht oder geschoben: runterfallen
function checkPerchEdge() {
  if (!perch || duck.dragging || hanging()) return;
  if (offEdge()) {
    flog(`über die Kante: Mitte ${Math.round(duck.x + DW / 2)}, Fenster ${Math.round(perch.left)}–${Math.round(perch.left + perch.width)}`);
    perch = null;
    if (bridge) bridge.releasePerch();
    duck.onGround = false;
    duck.parkourFall = true;
    fallStartY = duck.y;
  }
}

// Doppelklick → großer Sprung
window.addEventListener('dblclick', (e) => {
  if (!overDuck(mouseX(e), mouseY(e))) return;
  wake();
  hoverSince = 0;
  if (CHAR.fizzy && PM > 1) { crushCan(now()); return; }
  duck.onGround = false;
  duck.vy = -820;
  squash(0.82, 1.2, 200);
});

// Rechtsklick auf die Figur: dasselbe Menü wie unten rechts in der Taskleiste
window.addEventListener('contextmenu', (e) => {
  e.preventDefault();
  // nach dem Streicheln mit der rechten Taste kein Menü
  const rubbed = rightRub > 25;
  rightRub = 0;
  if (!bridge) rightHeld = false;
  if (rubbed) return;
  if (bridge && overDuck(mouseX(e), mouseY(e))) bridge.openMenu();
});
window.addEventListener('mouseup', (e) => { if (e.button === 2 && !bridge) rightHeld = false; });

// Strg + Mausrad auf der Figur: Größe stufenlos ändern
let lastSpin = 0;
window.addEventListener('wheel', (e) => {
  if (!overDuck(mouseX(e), mouseY(e))) return;
  // ohne Strg: am Mausrad drehen = Figur dreht sich einmal im Kreis
  if (!e.ctrlKey) {
    const t = now();
    if (t - lastSpin > 900 && !dnd() && !duck.dragging) { lastSpin = t; wake(); duck.rollStart = t; duck.happyUntil = t + 900; kick(); }
    return;
  }
  e.preventDefault();
  // Größe in 10er-Schritten
  const next = Math.min(MAX_SIZE, Math.max(MIN_SIZE, Math.round((SIZE + (e.deltaY < 0 ? 0.1 : -0.1)) * 10) / 10));
  if (next) setSize(next);
  if (bridge) bridge.saveSize(SIZE);
}, { passive: false });

// Größe ändern, die Figur bleibt unten an ihrem Platz
function setSize(size) {
  const centerX = duck.x + DW / 2;
  applySize(size);
  duck.x = Math.min(Math.max(centerX - DW / 2, EDGE()), W - DW - EDGE());
  duck.y = groundY();
}

if (bridge) {
  bridge.onKey(() => onKey());
  bridge.onPower((battery) => { onBattery = battery; });
  bridge.onWeather((w) => { weather = w; kick(); });
  bridge.onClaude((active) => { if (active && !claudeActive) claudeSince = now(); claudeActive = active; kick(); });
  if (bridge.onApp) bridge.onApp((cat, full) => setApp(cat, full));
  if (bridge.onAppSwitch) bridge.onAppSwitch(onAppSwitch);
  if (bridge.onSummary) bridge.onSummary((text) => { if (pcReact) { say(text, 7000); startAction(CHAR.front ? 'wave' : 'hop', now()); } });
  bridge.onCursor(({ x, y }) => moveCursor(x, y));
  bridge.onSettings((s) => {
    setMic(s.mikrofon && energyLevel(s.energiesparen) < 3);
    if (typeof s.groesse === 'number' && Math.abs(s.groesse - SIZE) > 0.001) setSize(s.groesse);
    applyAppSettings(s);
    kick();
  });
  bridge.getSettings().then((s) => { setMic(s.mikrofon && energyLevel(s.energiesparen) < 3); applyAppSettings(s); });
  bridge.onWindow(onWindowMove);
  bridge.onPerch(onPerch);
  if (bridge.onRightButton) bridge.onRightButton(setRightHeld);
  if (bridge.onFriend) bridge.onFriend(onFriend);
  if (bridge.onFriendEvent) bridge.onFriendEvent(onFriendEvent);
  bridge.onCommand((cmd) => {
    if (cmd && cmd.type === 'alarm') ring();
    if (cmd && cmd.type === 'feed') feed();
    if (cmd && cmd.type === 'ball') toggleBall();
    if (cmd && cmd.type === 'badge') celebrateBadge();
    if (cmd && cmd.type === 'download') downloadDone();
    if (cmd && cmd.type === 'desktop') desktopFile();
    if (cmd && cmd.type === 'gift') onGift(cmd);
    if (cmd && cmd.type === 'fokus') onFocus(cmd);
    if (cmd && cmd.type === 'flora') onFlora(cmd);
    if (cmd && cmd.type === 'name') nameUntil = now() + 3000;
    if (cmd === 'record') celebrateRecord();
    if (cmd === 'greet') greet();
    if (cmd && cmd.type === 'welcome') onWelcome(cmd.away);
    if (cmd && cmd.type === 'claudecode') onClaudeCode(cmd);
    if (cmd && cmd.type === 'hoop') { if (hoop.on) stopBall(); else startHoop(); }
    if (cmd && cmd.type === 'rps') playRps(cmd);
    if (cmd === 'sleep') { duck.state = 'sleep'; duck.until = now() + 60000; lastActivity = -Infinity; }
    if (cmd === 'preview-extras') { previewExtrasUntil = now() + PREVIEW_MS; nextConfetti = 0; kick(); }
    if (cmd === 'reset') {
      restBottom = null;
      Object.assign(duck, { x: defaultX(), y: bottomY() - 150, vy: 0, onGround: false, dragging: false, state: 'idle' });
      saveHome(null);
      wake();
    }
  });
} else {
  // Browser-Testmodus: Tippen = Figur tippt mit, M = Mikrofon an/aus
  window.addEventListener('keydown', (e) => {
    const testKeys = !(window.duckConfig && window.duckConfig.testKeys === false);
    if (testKeys && e.key.toLowerCase() === 'm') setMic(!mic.on);
    else onKey();
  });
  window.__duck = {
    duck, mic, cursor, onKey, moveCursor, startAction, react, setSize, canFx, popTab, stack, crushCan, say, checkFeierabend,
    setCharacter(id) {
      const bottom = duck.y + DH;
      applyCharacter(id);
      duck.y = bottom - DH;
      duck.x = Math.min(duck.x, W - DW - EDGE());
    },
    setHour(h) { window.duckConfig.hour = h; },
    ring, celebrateRecord, onWindowMove, feed, toggleBall, ball, celebrateBadge, downloadDone, onFriend,
    showPause() { work.start = 1; work.nextAt = 0; duck.lastKeyAt = performance.now(); updatePause(performance.now()); },
    setMood(v) { moodValue = v; }, pounceNow() { pounceCooldown = 0; },
    desktopFile, snow, openGift, setApp, appSwitch: onAppSwitch, work,
    onFocus, onFlora, flora, onWelcome, seasonOn, onClaudeCode, cc, walkOut, trip, pk, onPerch, get perch() { return perch; }, playDuo, duo, setFriend(f) { friend = { ...f, at: now() }; }, setParkour(on) { parkourOn = on; }, setTrait(v) { trait = v; }, personality, get focus() { return focus; }, surfaceNow: () => (surface.args ? figureSurface(...surface.args) : null), water, setSymbols(on) { symbolMode = on; }, setAutoRuhe(on) { autoRuhe = on; },
    setGold(list) { goldTeile = list.slice(); applyGold(); frameCache.clear(); },
    setGift(on, gold = false) { giftReady = on; giftGold = gold; giftX = null; },
    get giftReady() { return giftReady; }, giftBox, overGift, overDuck, get size() { return { W, H, DW, DH, SCALE, PM, VW, VH }; }, setAccessory(a) { accessory = a; }, setEffect(a) { effectItem = a; },
    startHoop, hoop, playRps,
    setMouth(a) { mouthItem = a; }, setHand(a) { handItem = a; }, setHals(a) { halsItem = a; }, setBuddy(a) { buddyItem = a; }, setEffect(a) { effectItem = a; }, setHat(a) { accessory = a; }, useBuddy: () => useBuddy(performance.now()), cig, useMouth: () => useMouthItem(performance.now()),
    setName(n) { petName = n; nameUntil = performance.now() + 3000; }, glow() { glowUntil = performance.now() + 3000; },
    setColor(v) { CONFIG.farbe = v; applyCharacter(CHAR.id); },
    setWalking(on) { walking = on; }, maybeWalk, launchTo,
    jumpOnto(rect) { jumpTarget = rect; launchTo(Math.min(Math.max(duck.x, rect.left + 8), rect.left + rect.width - DW - 8), rect.top - DH); }, jumpHome,
    sitOn(rect, side = 'top') { attachPerch(rect, side); }, onPerch,
    get perch() { return perch; },
    setIdle(minutes) { lastActivity = now() - minutes * 60 * 1000; duck.until = 0; if (!minutes) wake(); kick(); },
    setWeather(w) { weather = w; extras = { ...extras, wetter: true, temperatur: true }; },
    setExtras(e) { extras = { ...extras, ...e }; },
    previewExtras() { previewExtrasUntil = now() + PREVIEW_MS; nextConfetti = 0; },
    setClaudeActive(a) { claudeActive = a; },
    setGravity(on) { applyAppSettings({ schwerkraft: on, energiesparen: energy, extras, nichtStoerenBis: dndUntil }); },
    setEnergy(level) { applyAppSettings({ schwerkraft: gravity, energiesparen: level, extras, nichtStoerenBis: dndUntil }); },
    setDnd(minutes) { dndUntil = minutes ? Date.now() + minutes * 60000 : 0; if (minutes) { duck.state = 'sleep'; duck.until = now() + 1e9; } else { duck.until = 0; wake(); } },
  };
}
