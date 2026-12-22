// Aufruf: node archiv/electron/tools/export-sprites.js. Schreibt die Figuren für die Rust-Version: rust/sprites/figures.json (Figuren je Farbe/Sorte mit Posen, Farben,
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
  const out = await p.evaluate(([jobs, S_ORDER]) => {
    const props = {}; // Inhalt → Schlüssel (gleiche Teile nur einmal)
    const propKey = (rows, pal) => {
      const k = JSON.stringify([rows, pal || null]);
      let h = 2166136261; for (let i = 0; i < k.length; i++) { h ^= k.charCodeAt(i); h = Math.imul(h, 16777619) >>> 0; }
      const key = h.toString(36);
      props[key] = { rows, pal: pal || null };
      return key;
    };
    const hash = (data) => { let h = 2166136261; for (let i = 0; i < data.length; i++) { h ^= data[i]; h = Math.imul(h, 16777619) >>> 0; } return h; };
    const figures = [], refs = {}, scenes = {}, blend = {};
    // Szenen (Pose + Zubehör der Leerlauf-Aktionen) ohne Tageszeit, Feiertage und Wetter
    window.duckConfig.hour = 12;
    extras = { weihnachten: false, ostern: false, halloween: false, winterschnee: false, silvester: false, saison: false, laterne: false, outfits: false, geburtstag: false };
    weather = null;
    cursor.x = -1;
    const SCENES = [
      ['idle', null, 0], ['look', 'look', 300], ['idea-aus', 'idea', 130], ['idea', 'idea', 900], ['mushroom', 'mushroom', 1600],
      ['coffee', 'coffee', 200], ['coffee-sip', 'coffee', 1900], ['phone', 'phone', 400], ['newspaper', 'newspaper', 900],
      ['newspaper-tief', 'newspaper', 3000], ['selfie', 'selfie', 100], ['wave', 'wave', 230], ['sleep', 'sleep', 0], ['dizzy', 'dizzy', 50],
    ];
    const T = 100000;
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
      propsOf.HEART_ = propKey(DuckSprites.HEART, null); // Herz-Effekt
      propsOf.KEYBOARD_ = propKey(DuckSprites.KEYBOARD, null); // Mini-Tastatur (wird hochgerechnet)
      propsOf.WING_ = propKey(DuckSprites.WING, null); // Flügel beim Tippen
      propsOf.STEAM_ = propKey(upscale(lit(['&'])), null); // Kaffeedampf (ohne Licht und Schatten)
      // Zigarette je Länge (fein gezeichnet: mit Licht und Schatten, sonst ohne → Name endet auf _)
      for (let n = 1; n <= 9; n++) { const rows = cigRows(n); propsOf[PROP_ROWS.has(rows) ? `CIG${n}` : `CIG${n}_`] = propKey(rows, PROP_PAL_OF.get(rows)); }
      flags.hires = Object.keys(DuckSprites.HIRES).filter((k) => hiresOf(k));
      figures.push({ key, id: job.id, farbe: job.farbe, small: Boolean(CHAR.isSmall), width: WIDTH, height: HEIGHT, scale: CHAR.scale, pm: PM, pad: PAD,
        palette: PALETTE, propPalette: PROP_PALETTE, frames: FRAMES, eyeDy: Object.fromEntries(Object.entries(FRAMES).filter(([, f]) => f.eyeDy).map(([k, f]) => [k, f.eyeDy])), eye: EYE, anchors: ANCHORS, flags, props: propsOf });
      // Mischfarben (Glitzern, Tönung, Tropfen): Pixel mit Toleranz vergleichen, darum als Rohdaten
      const grab = (name, setup, hourOverride) => {
        duck.dir = 1; duck.state = 'idle'; duck.action = null; duck.actionUntil = 0; duck.onGround = true;
        duck.blinkUntil = 0; duck.happyUntil = 0; duck.beakUntil = 0; duck.frameT = 2; lastActivity = now();
        canFx.drops = []; canFx.tabUntil = 0; appCat = null; sweatUntil = 0; stack.keys = 0; duck.lastKeyAt = -Infinity; duck.pressedKey = null;
        window.duckConfig.hour = hourOverride ?? 12;
        const t = setup ? setup() : T;
        paintFigure(t);
        window.duckConfig.hour = 12;
        blend[`${key}|${name}`] = [sprite.width, sprite.height, (() => { const d = sctx.getImageData(0, 0, sprite.width, sprite.height).data; let b = ''; for (let i = 0; i < d.length; i++) b += String.fromCharCode(d[i]); return btoa(b); })()];
      };
      if (job.size === 1 && ['gold', 'mitternacht'].includes(job.farbe) && !CHAR.sorte) for (const ms of [130, 325, 4100]) grab(`glitzer${ms}`, () => T + ms);
      if (job.size === 1 && job.farbe === 'original') { grab('abend', null, 19.5); grab('nacht', null, 23.5); grab('morgen', null, 7); }
      if (CHAR.fizzy && PM > 1 && job.farbe === 'original') grab('tropfen', () => { canFx.drops = [{ x: 6, y: 20.4 }, { x: 15, y: 40 }]; canFx.tabUntil = T + 500; return T; });
      // Mittippen, Programme, Schweiß, Dosenturm (Name beschreibt die Szene, Rust liest sie daraus)
      if (job.size === 1 || CHAR.isSmall) {
        const typing = (wing, key) => () => { duck.lastKeyAt = T - 100; duck.wingDown = wing; duck.pressedKey = key; duck.pressedUntil = key ? T + 50 : 0; return T; };
        const cells = KEY_CELLS;
        grab('tippen:0:-', typing(false, null));
        grab(`tippen:1:${cells[3][0]},${cells[3][1]}`, typing(true, cells[3]));
        for (const cat of ['code', 'office', 'video', 'spiel', 'musik']) grab(`app:${cat}`, () => { appCat = cat; return T; });
        grab('app:chat:tippen', () => { appCat = 'chat'; duck.lastKeyAt = T - 100; duck.wingDown = false; duck.pressedKey = null; return T; });
        grab('schweiss', () => { sweatUntil = T + 1100; return T; });
        if (CHAR.fizzy && PM > 1) grab('dosenturm:5', () => { stack.day = todayKey(); stack.keys = 5 * STACK_EVERY + 3; return T; });
        appCat = null; sweatUntil = 0; stack.keys = 0; duck.lastKeyAt = -Infinity; duck.pressedKey = null;
      }
      // Zubehör (ruhig, ohne Benutzen): zub:<Platz>:<Teil>:<ms>[:schlaf|:happy] (nur Originalfarbe, sonst zu viele Bilder)
      if ((job.size === 1 || CHAR.isSmall) && job.farbe === 'original') {
        const ZUB = {
          kopf: ['CROWN', 'WIZARD', 'FLOWERCROWN', 'TIARA', 'FLYCAP', 'CHEFHAT', 'ANTLERS', 'GOLDCROWN', 'SIMPLECROWN', 'JOINTCROWN'],
          hals: ['SCARF', 'GOLDCHAIN', 'PEARLS', 'LEI', 'BELLCOLLAR'],
          hand: ['DRINK'],
          mund: ['CIGARETTE', 'JOINT', 'CIGAR', 'PIPE', 'VAPE', 'TOOTHPICK', 'CIGARILLO', 'ROLLIE', 'SLIM', 'FRUITVAPE', 'SHERLOCK', 'VAPEXXL', 'NOSESPRAY', 'HOSE',
            'NEONVAPE', 'JOINTXXL', 'GOLDJOINT', 'GOLDRINGCIGAR', 'CIGARXXL', 'DIAMONDCIG', 'GOLDPICK', 'GRILLZ'],
          begleiter: ['BUBBLETEA', 'BED', 'MINITEDDY', 'FIREPLACE', 'FRIDGE', 'XMASTREE', 'CAT', 'CAPY', 'ASHTRAY', 'SHISHA', 'BONG', 'ENERGYCAN', 'SNUSCAN', 'CIGPACK',
            'ZIPPO', 'PENGUIN', 'FROG', 'FISHBOWL', 'RUBBERDUCK', 'OWL', 'SNAIL', 'MINISNOWMAN', 'ORANGECAN', 'BLACKCAN', 'LIMECAN', 'GOLDBARS'],
        };
        const clear = () => { accessory = null; halsItem = null; handItem = null; mouthItem = null; buddyItem = null; butts = 0; cig.left = 9; };
        const set = { kopf: (v) => { accessory = v; }, hals: (v) => { halsItem = v; }, hand: (v) => { handItem = v; }, mund: (v) => { mouthItem = v; }, begleiter: (v) => { buddyItem = v; } };
        for (const [slot, items] of Object.entries(ZUB)) for (const item of items) {
          if (slot !== 'mund' && !CHAR.props[item]) continue;
          for (const ms of slot === 'begleiter' || slot === 'mund' ? [0, 2900] : [0]) {
            grab(`zub:${slot}:${item}:${ms}`, () => { clear(); set[slot](item); if (item === 'ASHTRAY') butts = 3; if (item === 'CIGARETTE') cig.left = ms ? 4 : 9; return T + ms; });
          }
          if (slot === 'begleiter') grab(`zub:${slot}:${item}:0:schlaf`, () => { clear(); set[slot](item); duck.state = 'sleep'; return T; });
          if (item === 'GRILLZ') grab(`zub:${slot}:${item}:0:happy`, () => { clear(); set[slot](item); duck.happyUntil = T + 500; return T; });
        }
        clear();
        // Rauchen, neu anzünden, Heißhunger, Gold-Umriss, Gold-Teil: rauch:<Teil>:<ms>:<Pose> usw.
        const frameName = (t) => Object.keys(FRAMES).find((k) => FRAMES[k] === currentFrame(t)) || 'idle';
        for (const item of ['CIGARETTE', 'CIGAR', 'JOINT', 'VAPE', 'NEONVAPE', 'FRUITVAPE', 'NOSESPRAY', 'TOOTHPICK', 'GRILLZ']) {
          for (const ms of [500, 1600]) {
            let fr = 'idle';
            grab(`rauch:${item}:${ms}`, () => { clear(); mouthItem = item; mouthUse = { item, start: T - ms, done: T - ms + 2200 }; if (item === 'GRILLZ') grinUntil = T + 500; return T; });
            mouthUse = null; grinUntil = 0;
          }
        }
        for (const since of [300, 1000, 1600, 2200, 2800]) {
          let fr = 'idle';
          grab(`anzuenden:${since}`, () => { clear(); mouthItem = 'CIGARETTE'; duck.action = 'relight'; duck.actionUntil = T + ACTIONS.relight.ms - since; fr = frameName(T); return T; });
          const k = `${key}|anzuenden:${since}`; blend[`${k}:${fr}`] = blend[k]; delete blend[k];
        }
        // Begleiter benutzen: beg:<Teil>:<Aktion>:<ms>:<Pose>
        for (const [item, action] of [['BONG', 'bong'], ['ENERGYCAN', 'energy'], ['ORANGECAN', 'energy'], ['BUBBLETEA', 'boba'], ['FRIDGE', 'fridge'], ['SNUSCAN', 'snus']]) {
          for (const since of [100, 800]) {
            let fr = 'idle';
            grab(`beg:${item}:${action}:${since}`, () => { clear(); buddyItem = item; duck.action = action; duck.actionUntil = T + ACTIONS[action].ms - since; fr = frameName(T); return T; });
            const k = `${key}|beg:${item}:${action}:${since}`; blend[`${k}:${fr}`] = blend[k]; delete blend[k];
          }
        }
        // Trinken (Glas Wasser) und Wecker (Glocke): akt:<Aktion>:<ms>:<Pose>
        for (const [action, sinces] of [['water', [100, 1300]], ['alarm', [100, 300]], ['sweep', [100, 700]], ['glare', [100]]]) {
          for (const since of sinces) {
            let fr = 'idle';
            grab(`akt:${action}:${since}`, () => { clear(); duck.action = action; duck.actionUntil = T + ACTIONS[action].ms - since; fr = frameName(T); return T; });
            const k = `${key}|akt:${action}:${since}`; blend[`${k}:${fr}`] = blend[k]; delete blend[k];
          }
        }
        grab('snus', () => { clear(); buddyItem = 'SNUSCAN'; snusUntil = T + 1000; return T; });
        snusUntil = 0;
        grab('zippo', () => { clear(); buddyItem = 'ZIPPO'; zippoOpenUntil = T + 1000; return T; });
        zippoOpenUntil = 0;
        // Feiertage und Saison (über „Extras kurz zeigen“): saison:<Phase>; Uhrzeit-Outfits, Laterne, Nachttischlampe:
        // zeit:<Stunde>:<o = Outfits, l = Laterne, b = Bett>; Schneehaube
        // seasonOn/rainy/sunny fragen die echte Uhr (now()): für diese Bilder auf T stellen
        const realNow = performance.now.bind(performance);
        performance.now = () => T;
        for (const phase of ['santa', 'lights', 'sparkler', 'party', 'spring', 'easter', 'summer', 'martin', 'halloween', 'rain', 'sun']) {
          const i = PREVIEW_PHASES.indexOf(phase);
          grab(`saison:${phase}`, () => { clear(); extras.laterne = true; previewExtrasUntil = T + PREVIEW_MS - i * 3000 - 1500; return T; });
          previewExtrasUntil = 0; extras.laterne = false;
        }
        for (const [hour, flags] of [[7, 'o'], [19.5, 'l'], [22.5, 'ol'], [23.5, 'l'], [23.5, 'lb']]) {
          grab(`zeit:${hour}:${flags}`, () => { clear(); extras.outfits = flags.includes('o'); extras.laterne = flags.includes('l'); if (flags.includes('b')) buddyItem = 'BED'; return T; }, hour);
          extras.outfits = false; extras.laterne = false;
        }
        grab('schneehaube', () => { clear(); snow.cap = 1; return T; });
        snow.cap = 0;
        performance.now = realNow;
        if (CHAR.props.COOKIE && ANCHORS.idea) grab('hunger', () => { clear(); munchiesUntil = T + 1000; return T; });
        munchiesUntil = 0;
        grab('goldumriss', () => { clear(); effectItem = 'GOLDOUTLINE'; return T; });
        effectItem = null;
        if (CHAR.props.CROWN) {
          goldTeile = ['CROWN', 'DRINK']; applyGold();
          grab('gold:CROWN', () => { clear(); accessory = 'CROWN'; handItem = 'DRINK'; return T; });
          goldTeile = []; applyCharacter(job.id);
        }
        clear();
      }
      // Szenen: was paintFigure ins Figurbild malt (Pose, Augen, Zubehör)
      {
        for (const [name, action, since] of SCENES) for (const flip of [false, true]) {
          duck.dir = flip ? -1 : 1;
          duck.state = action === 'sleep' ? 'sleep' : 'idle';
          duck.action = action === 'sleep' ? null : action;
          duck.actionUntil = action && action !== 'sleep' ? T + ACTIONS[action].ms - since : 0;
          duck.onGround = true; duck.dragging = false; duck.sliding = false; duck.walkTo = null;
          duck.blinkUntil = 0; duck.happyUntil = 0; duck.beakUntil = 0; duck.frameT = 2; duck.lastKeyAt = -Infinity;
          canFx.drops = []; canFx.tabUntil = 0;
          const farbe = CONFIG.farbe; CONFIG.farbe = 'original'; // Glitzern prüft refs-blend
          lastActivity = now();
          paintFigure(T);
          CONFIG.farbe = farbe;
          if (isFlipped() !== flip) continue; // Figur schaut immer nach vorn
          refs[`${key}|@${name}|${flip ? 'f' : 'n'}`] = [sprite.width, sprite.height, hash(sctx.getImageData(0, 0, sprite.width, sprite.height).data)];
        }
      }
      // Prüfsummen: jede Pose, normal und gespiegelt
      for (const [name, frame] of Object.entries(FRAMES)) for (const flip of [false, true]) {
        const c = cachedFrame(frame, flip, null);
        refs[`${key}|${name}|${flip ? 'f' : 'n'}`] = [c.width, c.height, hash(c.getContext('2d').getImageData(0, 0, c.width, c.height).data)];
      }
    }
    const catalog = S_ORDER.map((id) => ({ id, name: DuckSprites.CHARACTERS[id].name, sorten: (DuckSprites.CHARACTERS[id].sorten || null) }));
    return { figures, props, refs, catalog, blend };
  }, [jobs, S.ORDER]);
  await b.close();
  // figures.bin: „BUDDYFIG1“, Anzahl, dann je Figur Schlüssel, Länge und ein mit Deflate gepacktes JSON (Figur samt ihren
  // Teilen). Die Rust-Version entpackt beim Start nur die gewählte Figur.
  const dir = path.join(R, '../../rust/sprites'); // Exporter liegt jetzt in archiv/electron/tools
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
  // Mischfarben-Bilder als Rohpixel (gepackt), Vergleich mit kleiner Toleranz
  fs.writeFileSync(path.join(dir, 'refs-blend.bin'), zlib.deflateRawSync(Buffer.from(JSON.stringify(out.blend)), { level: 9 }));
  fs.rmSync(path.join(dir, 'refs-blend.json'), { force: true });
  // Figuren und Farben fürs Menü (Reihenfolge wie in der App)
  const LABELS = { original: 'Original', blau: 'Blau', gruen: 'Grün', lila: 'Lila', rosa: 'Rosa', gold: 'Gold', mitternacht: 'Mitternacht' };
  const catalog = out.catalog.map((c) => ({ id: c.id, name: c.name, farben: (c.sorten || COLORS.map(([k]) => [k, LABELS[k]])).map(([k, l]) => [k, l || LABELS[k] || k]) }));
  fs.writeFileSync(path.join(dir, 'catalog.json'), JSON.stringify(catalog, null, 1));
  for (const old of ['figures.json']) fs.rmSync(path.join(dir, old), { force: true });
  console.log(`${out.figures.length} Figuren, ${Object.keys(out.props).length} Teile, ${Object.keys(out.refs).length} Posen`);
})();
