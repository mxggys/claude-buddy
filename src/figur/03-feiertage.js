/* global DuckSprites */
// Figur, Teil 3 von 11: Feiertage, Saison-Teile, Uhrzeit-Outfits, Dosen-Extras.
// Alle Teile laufen als normale Skripte nacheinander im selben Fenster (gemeinsame Variablen), Reihenfolge siehe index.html.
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
