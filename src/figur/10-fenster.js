/* global DuckSprites */
// Figur, Teil 10 von 11: Auf Fenster springen, Fenster-Parkour.
// Alle Teile laufen als normale Skripte nacheinander im selben Fenster (gemeinsame Variablen), Reihenfolge siehe index.html.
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
    // hoch oben: an der freien Seite des Fensters hochklettern statt riesig zu springen
    const climb = s.p.top < groundY() - 240 * k && climbTo(s, t);
    if (climb || jumpToPlatform(s, t)) { pk.leaveAt = t + rand(2, 5) * 60 * 1000; if (!climb) say('Hopp! 🧗', 1500); }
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
// Klettern: an die Seitenkante springen (so tief wie möglich), festhalten, hochziehen, oben drauf
function climbTo(s, t) {
  const p = s.p, right = p.left + p.width;
  const sides = [];
  if (Math.abs(s.a - Math.max(p.left, EDGE())) < 2 && p.left - DW * 0.75 >= 0) sides.push('left');
  if (Math.abs(s.b - Math.min(right, W - EDGE())) < 2 && right + DW * 0.25 <= W) sides.push('right');
  if (!sides.length) return false;
  const side = sides.sort((u, v) => Math.abs((u === 'left' ? p.left : right) - duck.x) - Math.abs((v === 'left' ? p.left : right) - duck.x))[0];
  if (bridge && bridge.adoptPerch && !bridge.adoptPerch(p.id)) return false;
  const x = side === 'left' ? p.left - DW * 0.75 : right - DW * 0.25;
  const y = clamp(groundY() - DH * 0.6, p.top + DH * 0.1, p.top + p.height - DH * 0.7);
  pk.climb = { id: p.id, side, rect: { left: p.left, top: p.top, width: p.width, height: p.height }, x, y, at: t };
  launchTo(x, y);
  return true;
}
// im Flug: Seitenkante erreicht → festhalten; danach Stück für Stück hochziehen
function catchClimb(t) {
  const c = pk.climb;
  if (c && t - c.at > 4000) pk.climb = null; // Sprung abgebrochen (z. B. hochgehoben)
  if (!pk.climb || duck.vy <= 0 || duck.y < c.y) return false;
  perch = { ...c.rect, id: c.id, side: c.side, dy: 0, climbing: true };
  perch.dy = c.y - perchAnchorY(perch);
  duck.x = c.x; duck.y = c.y; duck.vx = 0; duck.vy = 0; duck.onGround = true; fallStartY = null;
  pk.climb = null;
  if (!CHAR.front) turnTo(c.side === 'left' ? 1 : -1);
  squash(1.1, 0.92, 140);
  return true;
}
function updateClimb(dt, t) {
  if (!perch || !perch.climbing || duck.dragging) return;
  perch.dy -= 95 * Math.max(0.6, SIZE) * dt * (Math.floor(t / 300) % 2 ? 1.4 : 0.4); // ruckweise, wie Hand über Hand
  if (perch.dy > -DH * 0.55) return;
  // oben angekommen: hochziehen und auf die Kante stellen
  const right = perch.left + perch.width;
  perch = { left: perch.left, top: perch.top, width: perch.width, height: perch.height, id: perch.id, side: 'top', dy: 0 };
  duck.x = duck.x < perch.left ? perch.left - DW * 0.1 : Math.min(duck.x, right - DW * 0.9);
  duck.y = groundY();
  squash(0.86, 1.16, 180);
  duck.happyUntil = t + 900;
  pk.stepAt = t + rand(1500, 3000);
}
// fällt (vom Fenster gerutscht, geworfen): landet auf einer Fensterkante darunter, wenn eine da ist
function landOnPlatform(t, prevY) {
  if (catchClimb(t)) return true;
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
