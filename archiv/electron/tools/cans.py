# Echte Dosen-Sorten: Monster Ultra und Kong Strong Zero/Sugar Free
#   python3 tools/cans.py   → schreibt CAN_VARIANTS und CAN_SMALL in src/sprites.js
# Quelle: tools/cans_src.json (die gerenderten Dosenbilder). Jede Sorte entsteht aus einer Vorlage, indem die
# Farbtabelle umgerechnet wird (Bild bleibt Pixel für Pixel gleich); bei Kong Strong kommt die Sorte als
# Schrift aufs Etikett. Dazu etwas mehr Kontrast, damit die Dosen auf der Taskleiste besser zu sehen sind.
import json, os, colorsys, re
here = os.path.dirname(os.path.abspath(__file__))
SRC = json.load(open(os.path.join(here, 'cans_src.json')))
KEEP = set('EePmtHqvXx')  # Gesicht und Umriss bleiben

# ---------- Sorten (Schlüssel, Name in der App, Vorlage, Körperfarbe, Etikett) ----------
MONSTER = [
    ('original', 'Ultra White', 'original', None),
    ('paradise', 'Ultra Paradise', 'blau', '#8fd45a'),
    ('rosa', 'Ultra Rosá', 'rosa', None),
    ('fiesta', 'Ultra Fiesta Mango', 'blau', '#2cc4b4'),
    ('gold', 'Ultra Gold', 'gold', None),
    ('watermelon', 'Ultra Watermelon', 'blau', '#f2506a'),
    ('violet', 'Ultra Violet', 'lila', None),
    ('red', 'Ultra Red', 'blau', '#d82c36'),
    ('blue', 'Ultra Blue', 'blau', None),
    ('black', 'Ultra Black', 'mitternacht', None),
    ('peachy', 'Ultra Peachy Keen', 'blau', '#f8a878'),
    ('strawberry', 'Ultra Strawberry Dreams', 'blau', '#e4a0dc'),
    ('ruby', 'Ultra Fantasy Ruby Red', 'blau', '#9e1a32'),
    ('sunrise', 'Ultra Sunrise', 'blau', '#f6862a'),
    ('guava', 'Ultra Vice Guava', 'blau', '#86dcc0'),  # mintgrün (Guavenschale), oben pink
    ('hawaiian', 'Ultra Blue Hawaiian', 'blau', '#52bdf4'),  # hell leuchtend blau
    ('passion', 'Ultra Wild Passion', 'blau', '#b49ad8'),  # blasslila mit beige
]
KONG = [
    ('original', 'Urban Classic (Orange)', 'original', None, None),
    ('sugarfree', 'Sugar Free', 'original', '#2e8ae0', 'FREE'),
    ('colossus', 'Colossus Zero Sugar', 'mitternacht', None, None),
    ('light', 'Light', 'original', '#5cc8e8', 'LIGHT'),
    ('watermelon', 'Zero Watermelon', 'original', '#ee3e5c', 'MELON'),
    ('quitte', 'Zero Sugar Quitte', 'original', '#e8c22a', 'QUITTE'),
    ('lychee', 'Zero Sugar Lychee', 'original', '#f07aaa', 'LYCHEE'),
    ('citrus', 'Citrus Sugar Free', 'original', '#a8d42a', 'CITRUS'),
]

KONG_TINT = {'original': '#f08a24', 'colossus': '#3a3c48'}  # Sorten ohne neue Etikettfarbe

# 3×5-Pixelschrift fürs Etikett (wie die vorhandene)
FONT = {
    'A': ['.#.', '#.#', '###', '#.#', '#.#'], 'B': ['##.', '#.#', '##.', '#.#', '##.'], 'C': ['.##', '#..', '#..', '#..', '.##'],
    'D': ['##.', '#.#', '#.#', '#.#', '##.'], 'E': ['###', '#..', '##.', '#..', '###'], 'F': ['###', '#..', '##.', '#..', '#..'],
    'G': ['.##', '#..', '#.#', '#.#', '.##'], 'H': ['#.#', '#.#', '###', '#.#', '#.#'], 'I': ['###', '.#.', '.#.', '.#.', '###'],
    'L': ['#..', '#..', '#..', '#..', '###'], 'M': ['#...#', '##.##', '#.#.#', '#...#', '#...#'], 'N': ['##.', '#.#', '#.#', '#.#', '#.#'],
    'O': ['.#.', '#.#', '#.#', '#.#', '.#.'], 'Q': ['.#.', '#.#', '#.#', '##.', '.##'], 'R': ['##.', '#.#', '##.', '#.#', '#.#'],
    'S': ['.##', '#..', '.#.', '..#', '##.'], 'T': ['###', '.#.', '.#.', '.#.', '.#.'], 'U': ['#.#', '#.#', '#.#', '#.#', '###'],
    'Y': ['#.#', '#.#', '.#.', '.#.', '.#.'], 'Z': ['###', '..#', '.#.', '#..', '###'], 'K': ['#.#', '#.#', '##.', '#.#', '#.#'],
}

def rgb(h): return tuple(int(h[i:i + 2], 16) / 255 for i in (1, 3, 5))
def hexc(c): return '#' + ''.join('%02x' % max(0, min(255, round(v * 255))) for v in c)
def hls(h): r, g, b = rgb(h); return colorsys.rgb_to_hls(r, g, b)

def accent(h):  # bunte Farbe (Etikett, Dosenkörper)
    l, s = hls(h)[1], hls(h)[2]
    return s > 0.28 and 0.08 < l < 0.95

def recolor(pal, target):
    """bunte Farben der Vorlage auf die Zielfarbe drehen, Helligkeit relativ zur mittleren Akzentfarbe"""
    acc = [k for k, v in pal.items() if k not in KEEP and accent(v)]
    if not acc or not target: return dict(pal)
    lref = sum(hls(pal[k])[1] for k in acc) / len(acc)
    sref = sum(hls(pal[k])[2] for k in acc) / len(acc)
    th, tl, ts = hls(target)
    out = dict(pal)
    for k in acc:
        h, l, s = hls(pal[k])
        nl = max(0.04, min(0.97, tl + (l - lref) * 0.9))
        ns = max(0, min(1, ts * (s / sref if sref else 1)))
        out[k] = hexc(colorsys.hls_to_rgb(th, nl, ns))
    return out

def contrast(pal, k=1.12):
    """etwas mehr Kontrast bei den grauen Alu-Tönen: dunkle dunkler, helle heller"""
    out = dict(pal)
    for key, v in pal.items():
        if key in KEEP or accent(v): continue
        h, l, s = hls(v)
        nl = max(0, min(1, 0.5 + (l - 0.5) * k))
        out[key] = hexc(colorsys.hls_to_rgb(h, nl, s))
    return out

def tint(pal, color, k):
    """graue Alu-Töne leicht in Sortenfarbe einfärben: auf der Taskleiste sofort erkennbar"""
    if not color: return dict(pal)
    tr, tg, tb = rgb(color); out = dict(pal)
    for key, v in pal.items():
        if key in KEEP or accent(v): continue
        r, g, b = rgb(v); l = hls(v)[1]
        a = k * (1 - abs(l - 0.55) * 1.2)  # Mitteltöne am stärksten, Glanz und Schatten bleiben
        if a <= 0: continue
        out[key] = hexc((r + (tr * l * 1.3 - r) * a, g + (tg * l * 1.3 - g) * a, b + (tb * l * 1.3 - b) * a))
    return out

def relabel(rows, pal, text):
    """Kong Strong: alte Sorten-Schrift (weiße Pixel im Etikett) entfernen und neue mittig schreiben"""
    rows = [list(r) for r in rows]
    white = [k for k, v in pal.items() if k not in KEEP and hls(v)[1] > 0.93]
    # Etikett = Zeilen, in denen viele bunte Pixel liegen
    band = [y for y, r in enumerate(rows) if sum(1 for ch in r if ch in pal and ch not in KEEP and accent(pal[ch])) >= len(r) * 0.35]
    if not band: return [''.join(r) for r in rows]
    y0, y1 = band[0], band[-1]
    # Textzeilen: weiße Pixel zwischen bunten innerhalb des Etiketts
    txt = [(x, y) for y in range(y0, y1 + 1) for x, ch in enumerate(rows[y]) if ch in white and 0 < x < len(rows[y]) - 1]
    if not txt: return [''.join(r) for r in rows]
    ty0 = min(y for _, y in txt); xs = [x for x, _ in txt]; cx = (min(xs) + max(xs)) / 2
    # Textzeilen neu füllen: Muster der Zeile darüber (Schattierung bleibt), helle Glanzstreifen durch die
    # Grundfarbe ersetzt, damit die neue Schrift gut lesbar ist
    cnt = {}
    for ch in rows[ty0 - 1]:
        if ch in pal and ch not in KEEP and accent(pal[ch]): cnt[ch] = cnt.get(ch, 0) + 1
    fill = max(cnt, key=cnt.get)
    tx0, tx1 = min(xs), max(xs)
    for y in range(ty0, ty0 + 5):
        for x in range(tx0, tx1 + 1):
            ch = rows[ty0 - 1][x]
            rows[y][x] = fill if (ch not in pal or hls(pal[ch])[1] > 0.7 or not accent(pal[ch])) else ch
    if text:
        w = sum(len(FONT[c][0]) + 1 for c in text) - 1
        x = round(cx - (w - 1) / 2)
        for letter in text:
            for dy, line in enumerate(FONT[letter]):
                for dx, c in enumerate(line):
                    if c == '#': rows[ty0 + dy][x + dx] = white[0]
            x += len(FONT[letter][0]) + 1
    return [''.join(r) for r in rows]

def build():
    V, SM, base = SRC['V'], SRC['SM'], SRC['base']
    big = lambda id, tpl: base[id] if tpl == 'original' else V[id][tpl]
    small = lambda id, tpl: SM[id][tpl]
    outV, outS, names = {'orangi': {}, 'monsti': {}}, {'orangi': {}, 'monsti': {}}, {'orangi': [], 'monsti': []}
    for key, name, tpl, color in MONSTER:
        for out, src in ((outV, big('monsti', tpl)), (outS, small('monsti', tpl))):
            out['monsti'][key] = {'rows': src['rows'], 'palette': contrast(recolor(src['palette'], color), 1.06), 'mug': src['mug']}
        names['monsti'].append([key, name])
    for key, name, tpl, color, label in KONG:
        for out, src in ((outV, big('orangi', tpl)), (outS, small('orangi', tpl))):
            pal = tint(contrast(recolor(src['palette'], color), 1.22), color or KONG_TINT.get(key), 0.32)
            rows = relabel(src['rows'], src['palette'], label) if label else src['rows']
            out['orangi'][key] = {'rows': rows, 'palette': pal, 'mug': src['mug']}
        names['orangi'].append([key, name])
    return outV, outS, names

if __name__ == '__main__':
    outV, outS, names = build()
    p = os.path.join(here, '..', 'src', 'sprites.js'); s = open(p).read()
    s = re.sub(r'  const CAN_VARIANTS = .*;\n', lambda m: '  const CAN_VARIANTS = ' + json.dumps(outV, ensure_ascii=False) + ';\n', s, count=1)
    s = re.sub(r'  const CAN_SMALL = .*;\n', lambda m: '  const CAN_SMALL = ' + json.dumps(outS, ensure_ascii=False) + ';\n', s, count=1)
    s = re.sub(r'  const CAN_SORTEN = .*\n', '', s)
    s = s.replace('  const CAN_VARIANTS = ', '  const CAN_SORTEN = ' + json.dumps(names, ensure_ascii=False) + '; // Sorten je Dose: [Schlüssel, Name]\n  const CAN_VARIANTS = ', 1)
    open(p, 'w').write(s)
    print({k: len(v) for k, v in outV.items()})
