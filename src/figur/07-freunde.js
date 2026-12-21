/* global DuckSprites */
// Figur, Teil 7 von 11: Zwei Figuren, zusammen spielen, Laune, Kaffeepause.
// Alle Teile laufen als normale Skripte nacheinander im selben Fenster (gemeinsame Variablen), Reihenfolge siehe index.html.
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
