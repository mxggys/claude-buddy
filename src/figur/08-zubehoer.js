/* global DuckSprites */
// Figur, Teil 8 von 11: Begleiter, DesktopFlora, Mund-Zubehör.
// Alle Teile laufen als normale Skripte nacheinander im selben Fenster (gemeinsame Variablen), Reihenfolge siehe index.html.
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
      const burning = since > 1900;
      paint(rows, m[0], m[1] + offY - PM, flip, burning ? { 7: '8' } : { 7: '4', 6: '4', 5: '4' });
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
