/* global DuckSprites */
// Figur, Teil 5 von 11: Verhalten, Claude-Code-Begleiter, Wiedersehen, Persönlichkeit, Hauptschleife update().
// Alle Teile laufen als normale Skripte nacheinander im selben Fenster (gemeinsame Variablen), Reihenfolge siehe index.html.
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
  if (cc.state === 'question' && was !== 'question') { cc.nextTap = t + 400; cc.taps = 0; }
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
  // Claude wartet auf dich: winken und ein „?“, alle 30 s wieder (höchstens dreimal, dann nur still warten)
  if (cc.state === 'question' && t > cc.nextTap && cc.taps < 3 && !dnd() && !duck.dragging) {
    cc.nextTap = t + 30000;
    cc.taps++;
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
  updateClimb(dt, t);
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
