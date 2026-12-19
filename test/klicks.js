// Fehler-Test in echter Darstellung (Chromium): Größen, Fenster, Geschenk anklicken, Figur greifen.
//   npm run test:app
const path = require('path');
const { pathToFileURL } = require('url');
let chromium;
try { ({ chromium } = require('playwright')); } catch (e) { console.log('Playwright fehlt – übersprungen.'); process.exit(0); }
const S = require('../src/sprites.js');
const SIZES = [0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1, 1.2, 1.5, 2, 2.5, 3];
(async () => {
  const b = await chromium.launch();
  let fails = 0, checks = 0;
  const fail = (m) => { fails++; console.log('✗ ' + m); };
  for (const id of S.ORDER) for (const z of SIZES) for (const gold of [false, true]) {
    const k = Math.max(1, z);
    const p = await b.newPage({ viewport: { width: Math.round(300 * k), height: Math.round(200 * k) } }); // wie das App-Fenster
    const errs = []; p.on('pageerror', (e) => errs.push(e.message));
    await p.clock.install({ time: new Date('2026-06-15T14:00:00') });
    await p.goto(pathToFileURL(path.join(__dirname, 'bilder', 'seite.html')).href); // auch unter Windows (C:\…) gültig
    await p.clock.runFor(300);
    const tag = `${id} ${Math.round(z * 100)} %${gold ? ' gold' : ''}`;
    const r = await p.evaluate(([id, z, gold]) => {
      __duck.setCharacter(id); __duck.setSize(z); __duck.say('', 0);
      const d = __duck.duck; d.action = null; d.state = 'idle'; d.until = performance.now() + 1e7;
      __duck.setGift(true, gold);
      return true;
    }, [id, z, gold]);
    await p.clock.runFor(500);
    const st = await p.evaluate(() => { const d = __duck.duck; return { ...__duck.size, x: d.x, y: d.y, g: __duck.giftBox() }; });
    checks++;
    // Figur ganz im Fenster
    if (st.x < -0.5 || st.x + st.DW > st.W + 0.5 || st.y + st.DH > st.H + 0.5 || st.y < -0.5) fail(`${tag}: Figur ragt aus dem Fenster (x ${st.x.toFixed(0)}, Breite ${st.DW.toFixed(0)}, Fenster ${st.W})`);
    // Geschenk da, im Fenster, nicht über der Figur
    if (!st.g) { fail(`${tag}: kein Geschenk sichtbar`); await p.close(); continue; }
    const g = st.g;
    if (g.x < 0 || g.x + g.w > st.W || g.y < 0 || g.y + g.h > st.H + 0.5) fail(`${tag}: Geschenk außerhalb des Fensters (${g.x.toFixed(0)}–${(g.x + g.w).toFixed(0)} von ${st.W})`);
    if (g.x < st.x + st.DW && g.x + g.w > st.x) fail(`${tag}: Geschenk liegt über der Figur`);
    if (g.w < 6 || g.h < 6) fail(`${tag}: Geschenk winzig (${g.w.toFixed(1)} px)`);
    // Figur greifbar
    const over = await p.evaluate(([x, y]) => __duck.overDuck(x, y), [st.x + st.DW / 2, st.y + st.DH / 2]);
    if (!over) fail(`${tag}: Figurmitte nicht greifbar`);
    // echter Klick auf das Geschenk
    await p.mouse.click(g.x + g.w / 2, g.y + g.h / 2);
    await p.clock.runFor(100);
    const still = await p.evaluate(() => __duck.giftReady);
    if (still) fail(`${tag}: Klick auf das Geschenk öffnet es nicht`);
    // Figur läuft nach dem Hinlegen weg (an beide Ränder): Geschenk muss mitkommen und anklickbar bleiben
    for (const side of ['links', 'rechts']) {
      await p.evaluate((side) => { __duck.setGift(true); const d = __duck.duck, s = __duck.size; d.x = side === 'links' ? 0 : s.W - s.DW; }, side);
      await p.clock.runFor(300);
      const q = await p.evaluate(() => { const d = __duck.duck; return { ...__duck.size, x: d.x, g: __duck.giftBox() }; });
      if (!q.g) { fail(`${tag}, Figur ${side}: kein Geschenk`); continue; }
      if (q.g.x < 0 || q.g.x + q.g.w > q.W) fail(`${tag}, Figur ${side}: Geschenk außerhalb (${q.g.x.toFixed(0)}–${(q.g.x + q.g.w).toFixed(0)} von ${q.W})`);
      if (q.g.x < q.x + q.DW && q.g.x + q.g.w > q.x) fail(`${tag}, Figur ${side}: Geschenk über der Figur`);
      await p.mouse.click(q.g.x + q.g.w / 2, q.g.y + q.g.h / 2);
      await p.clock.runFor(100);
      if (await p.evaluate(() => __duck.giftReady)) fail(`${tag}, Figur ${side}: Klick öffnet das Geschenk nicht`);
    }
    if (errs.length) fail(`${tag}: Fehler auf der Seite: ${errs[0]}`);
    await p.close();
  }
  await b.close();
  console.log(`${checks - fails >= 0 ? checks : 0} Fälle geprüft, ${fails} Fehler`);
  process.exit(fails ? 1 : 0);
})();
