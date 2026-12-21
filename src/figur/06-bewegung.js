/* global DuckSprites */
// Figur, Teil 6 von 11: Herumlaufen, Ausflug auf den Nachbar-Bildschirm, Anschleichen, Ball.
// Alle Teile laufen als normale Skripte nacheinander im selben Fenster (gemeinsame Variablen), Reihenfolge siehe index.html.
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
