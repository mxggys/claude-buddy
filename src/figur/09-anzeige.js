/* global DuckSprites */
// Figur, Teil 9 von 11: Lichtschein, Namensschild, Schnee, Geschenk, Pausen, Abzeichen.
// Alle Teile laufen als normale Skripte nacheinander im selben Fenster (gemeinsame Variablen), Reihenfolge siehe index.html.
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

// ---------- Desktop voll: fegen, dann vorwurfsvoll gucken ----------
const broomCache = new Map();
const BROOM = ['..u..', '..u..', '..u..', '..u..', '..u..', '..u..', '.yUy.', 'yUyUy', 'UyUyU', 'yUyUy'];
function onMessy(n) {
  const t = now();
  if (dnd() || calmNow() || duck.state === 'sleep' || duck.dragging || hanging() || acting(t) || !duck.onGround) return;
  stopWalk();
  startAction('sweep', t);
  setTimeout(() => {
    if (duck.dragging || (acting(now()) && ACTIONS[duck.action].priority)) return;
    startAction('glare', now());
    if (cursor.x >= 0) duck.lookTarget = { x: cursor.x, y: cursor.y, until: now() + 2000 };
    say(`${n} Sachen auf dem Desktop… 🧹`, 2800);
    kick();
  }, ACTIONS.sweep.ms + 100);
  kick();
}
function drawBroom(t, flip) {
  if (duck.action !== 'sweep' || !acting(t)) return;
  // Besen etwa halb so hoch wie die Figur
  const f = Math.max(1, Math.round(HEIGHT * 0.55 / (BROOM.length * PM)));
  const key = BROOM.join('|') + ':' + f;
  let big = broomCache.get(key);
  if (!big) { big = lit(BROOM.flatMap((r) => Array(f).fill([...r].map((c) => c.repeat(f)).join('')))); broomCache.set(key, big); }
  const rows = upscale(big);
  const swing = Math.round(Math.sin(t / 160) * 2) * PM;
  const [hx] = handSpot(rows[0].length, rows.length);
  paint(rows, hx + swing, HEIGHT - rows.length + 1, flip);
  if (Math.random() < 0.3 && !hardSave()) {
    const g = gridPoint(flip ? WIDTH - 1 - (hx + swing) : hx + swing, HEIGHT);
    particles.push({ type: 'dust', x: g.x, y: g.y - 2, vx: rand(-50, 50), vy: rand(-25, -5), life: 0.8 });
  }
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
