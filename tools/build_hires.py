# Baut alle fein gezeichneten Teile und schreibt sie als HIRES in src/sprites.js
#   python3 tools/build_hires.py
import json, os, sys, importlib
here = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, here)
d = {}
for m in ('items', 'items2', 'items3', 'items4'):
    for k, art in importlib.import_module(m).I.items():
        d[k] = {'pal': art.pal, '2': art.render(2), '3': art.render(3)}
d['CIGARETTE'] = d['CIG9']
p = os.path.join(here, '..', 'src', 'sprites.js'); s = open(p).read()
a = s.index('  const HIRES = '); b = s.index('\n  const api = { HIRES,')
body = '{\n' + ',\n'.join(f"    {k}: {{ pal: {json.dumps(v['pal'])},\n      2: {json.dumps(v['2'])},\n      3: {json.dumps(v['3'])} }}" for k, v in d.items()) + ',\n  }'
open(p, 'w').write(s[:a] + '  const HIRES = ' + body + ';\n' + s[b:])
print(len(d), 'Teile')
