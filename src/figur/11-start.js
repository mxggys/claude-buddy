/* global DuckSprites */
// Figur, Teil 11 von 11: Bildrate, Füttern, Maus, Fenster-Kanten, Verbindung zum Hauptprogramm, Start.
// Alle Teile laufen als normale Skripte nacheinander im selben Fenster (gemeinsame Variablen), Reihenfolge siehe index.html.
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
  const next = { ...rect, side: perch.side, dy: perch.dy, id: perch.id, sit: perch.sit, climbing: perch.climbing };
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
    if (cmd && cmd.type === 'messy') onMessy(cmd.n);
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
    onFocus, onFlora, flora, onWelcome, seasonOn, onClaudeCode, cc, walkOut, trip, pk, onPerch, onMessy, get perch() { return perch; }, playDuo, duo, setFriend(f) { friend = { ...f, at: now() }; }, setParkour(on) { parkourOn = on; }, setTrait(v) { trait = v; }, personality, get focus() { return focus; }, surfaceNow: () => (surface.args ? figureSurface(...surface.args) : null), water, setSymbols(on) { symbolMode = on; }, setAutoRuhe(on) { autoRuhe = on; },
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
