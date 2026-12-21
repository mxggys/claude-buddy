// Schreibt die Figuren für die Rust-Version: rust/sprites/figures.json (Figuren je Farbe/Sorte mit Posen, Farben,
// Ankern, Zubehör) und rust/sprites/refs.json (Prüfsummen der Posen, so wie Electron sie malt).
// Läuft die echte Figur in Chromium (Playwright), damit genau dieselben Daten herauskommen.  Start: node tools/export-sprites.js
const path = require('path');
const fs = require('fs');
const { pathToFileURL } = require('url');
const zlib = require('zlib');
const { chromium } = require('playwright');
const u32 = (n) => { const b = Buffer.alloc(4); b.writeUInt32LE(n); return b; };
const S = require('../src/sprites.js');
const R = path.join(__dirname, '..');
const COLORS = [['original'], ['blau'], ['gruen'], ['lila'], ['rosa'], ['gold'], ['mitternacht']];

(async () => {
  const b = await chromium.launch();
  const p = await b.newPage({ viewport: { width: 400, height: 300 } });
  p.on('pageerror', (e) => { console.error('FEHLER', e.message); process.exitCode = 1; });
  await p.goto(pathToFileURL(path.join(R, 'test/bilder/seite.html')).href);
  const jobs = [];
  for (const id of S.ORDER) {
    const colors = (S.CHARACTERS[id].sorten || COLORS).map(([k]) => k);
    for (const farbe of colors) {
      jobs.push({ id, farbe, size: 1 });
      if (S.CHARACTERS[id].small) jobs.push({ id, farbe, size: 0.7 });
    }
  }
  const out = await p.evaluate((jobs) => {
    const props = {}; // Inhalt → Schlüssel (gleiche Teile nur einmal)
    const propKey = (rows, pal) => {
      const k = JSON.stringify([rows, pal || null]);
      let h = 2166136261; for (let i = 0; i < k.length; i++) { h ^= k.charCodeAt(i); h = Math.imul(h, 16777619) >>> 0; }
      const key = h.toString(36);
      props[key] = { rows, pal: pal || null };
      return key;
    };
    const hash = (data) => { let h = 2166136261; for (let i = 0; i < data.length; i++) { h ^= data[i]; h = Math.imul(h, 16777619) >>> 0; } return h; };
    const figures = [], refs = {};
    for (const job of jobs) {
      CONFIG.farbe = job.farbe;
      SIZE = job.size;
      applyCharacter(job.id);
      const key = `${job.id}:${job.farbe}${CHAR.isSmall ? ':klein' : ''}`;
      if (figures.some((f) => f.key === key)) continue;
      const flags = {};
      for (const [k, v] of Object.entries(CHAR)) if (['boolean', 'number', 'string'].includes(typeof v) || (Array.isArray(v) && v.every((x) => typeof x !== 'object'))) flags[k] = v;
      const propsOf = {};
      for (const [name, rows] of Object.entries(CHAR.props)) if (Array.isArray(rows) && typeof rows[0] === 'string') propsOf[name] = propKey(rows, PROP_PAL_OF.get(rows));
      figures.push({ key, id: job.id, farbe: job.farbe, small: Boolean(CHAR.isSmall), width: WIDTH, height: HEIGHT, scale: CHAR.scale, pm: PM, pad: PAD,
        palette: PALETTE, propPalette: PROP_PALETTE, frames: FRAMES, eye: EYE, anchors: ANCHORS, flags, props: propsOf });
      // Prüfsummen: jede Pose, normal und gespiegelt
      for (const [name, frame] of Object.entries(FRAMES)) for (const flip of [false, true]) {
        const c = cachedFrame(frame, flip, null);
        refs[`${key}|${name}|${flip ? 'f' : 'n'}`] = [c.width, c.height, hash(c.getContext('2d').getImageData(0, 0, c.width, c.height).data)];
      }
    }
    return { figures, props, refs };
  }, jobs);
  await b.close();
  // figures.bin: „BUDDYFIG1“, Anzahl, dann je Figur Schlüssel, Länge und ein mit Deflate gepacktes JSON (Figur samt ihren
  // Teilen). Die Rust-Version entpackt beim Start nur die gewählte Figur.
  const dir = path.join(R, 'rust/sprites');
  fs.mkdirSync(dir, { recursive: true });
  const parts = [Buffer.from('BUDDYFIG1'), u32(out.figures.length)];
  for (const f of out.figures) {
    const props = Object.fromEntries(Object.entries(f.props).map(([name, k]) => [name, out.props[k]]));
    const packed = zlib.deflateRawSync(Buffer.from(JSON.stringify({ ...f, props })), { level: 9 });
    const key = Buffer.from(f.key);
    parts.push(u32(key.length), key, u32(packed.length), packed);
  }
  fs.writeFileSync(path.join(dir, 'figures.bin'), Buffer.concat(parts));
  fs.writeFileSync(path.join(dir, 'refs.json'), JSON.stringify(out.refs));
  for (const old of ['figures.json']) fs.rmSync(path.join(dir, old), { force: true });
  console.log(`${out.figures.length} Figuren, ${Object.keys(out.props).length} Teile, ${Object.keys(out.refs).length} Posen`);
})();
