/* global DuckSprites */
// Figur, Teil 2 von 11: Zeichnen der Figur, Partikel, Mini-Claude denkt mit.
// Alle Teile laufen als normale Skripte nacheinander im selben Fenster (gemeinsame Variablen), Reihenfolge siehe index.html.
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
  drawBroom(t, flip);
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
