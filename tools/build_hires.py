# Baut alle fein gezeichneten Teile und schreibt sie als HIRES in src/sprites.js
#   python3 tools/build_hires.py
import json, os, sys, importlib
here = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, here)
d = {}
for m in ('items', 'items2', 'items3', 'items4', 'items5', 'items6'):
    for k, art in importlib.import_module(m).I.items():
        d[k] = {'pal': art.pal, '2': art.render(2), '3': art.render(3)}
        if m in ('items5', 'items6'): d[k]['1'] = art.render(1)  # neue Teile: auch das grobe Grundbild (1-fach) kommt von hier
d['CIGARETTE'] = d['CIG9']
p = os.path.join(here, '..', 'src', 'sprites.js'); s = open(p).read()
a = s.index('  const HIRES = '); b = s.index('\n  const api = { HIRES,')
# Lauflängen-Kodierung: jede Strecke = Zeichen + Längen-Zeichen (chr(64 + Länge)), Zeilen mit | getrennt
def rle(rows):
    out = []
    for r in rows:
        enc, i = '', 0
        while i < len(r):
            j = i
            while j < len(r) and r[j] == r[i] and j - i < 59: j += 1  # höchstens 59, damit das Längen-Zeichen nie „|“ (Zeilentrenner) ist
            enc += r[i] + chr(64 + j - i); i = j
        out.append(enc)
    return '|'.join(out)
body = '{\n' + ',\n'.join(f"    {k}: [{json.dumps(v['pal'])}, {json.dumps(rle(v['2']))}, {json.dumps(rle(v['3']))}" + (f", {json.dumps(rle(v['1']))}" if '1' in v else '') + "]" for k, v in d.items()) + ',\n  }'
open(p, 'w').write(s[:a] + '  const HIRES = unpackHires(' + body + ');\n' + s[b:])
print(len(d), 'Teile')
