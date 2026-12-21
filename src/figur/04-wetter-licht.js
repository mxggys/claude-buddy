/* global DuckSprites */
// Figur, Teil 4 von 11: Wetter, Mikrofon, Programme und Zeit am PC, Tageszeit-Licht, Tippen.
// Alle Teile laufen als normale Skripte nacheinander im selben Fenster (gemeinsame Variablen), Reihenfolge siehe index.html.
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
