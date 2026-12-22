import sys, math; sys.path.insert(0, '.')
from gen import Art
I = {}
def bands(a, fn, y0, y1, cols):  # waagrechte Bänder (oben hell → unten dunkel) innerhalb fn
    n = len(cols)
    for i, c in enumerate(cols):
        lo, hi = y0 + (y1-y0)*i/n, y0 + (y1-y0)*(i+1)/n
        a.clip(lambda x, y, lo=lo, hi=hi: lo <= y <= hi, c, 'Z')
def rbar(a, x0, y0, x1, y1, c):  # Stab mit runden Enden
    r = (y1-y0)/2; a.rect(x0+r, y0, x1-r, y1, c); a.ell(x0+r, y0+r, r, r, c); a.ell(x1-r, y0+r, r, r, c)
def ember(a, x0, x1, y0, y1):    # Asche + Glut am rechten Ende (Glut-Zeichen wie bisher: 7 hell, 6 dunkel)
    a.rect(x0, y0, x1, y1, '5'); a.rect(x0, y0, x1, y0+(y1-y0)*.4, '4')
    a.rect(x1-(x1-x0)*.35, y0, x1, y1, '7'); a.rect(x1-(x1-x0)*.35, y1-(y1-y0)*.3, x1, y1, '6')

def cigar(w, h, ring=False, gem=False):
    a = Art(w, h, {'A': '#b07a48', 'B': '#7a4a28', 'C': '#4a2a16', 'D': '#f2c14e', 'E': '#fff0a0', 'F': '#d8283a', 'G': '#ffffff', 'H': '#c98a22'})
    y0, y1, ex = .8, h-.8, w-5.0
    rbar(a, .7, y0, ex+1, y1, 'Z'); bands(a, None, y0, y1, ['A', 'B', 'B', 'C'])
    for x in range(2, int(ex), 3): a.line(x, y0+.3, x+1.2, y1-.3, .18, 'C')  # Blattstruktur
    rx = w*.3; rw = 2.6 if ring else 1.6
    a.rect(rx, y0, rx+rw, y1, 'D'); a.rect(rx, y0, rx+rw, y0+.5, 'E'); a.rect(rx, y1-.4, rx+rw, y1, 'H')
    if gem: a.ell(rx+rw/2, (y0+y1)/2, .55, .55, 'F'); a.ell(rx+rw/2-.15, (y0+y1)/2-.15, .17, .17, 'G')
    ember(a, ex+1, w-.7, y0+.1, y1-.1)
    return a
I['CIGAR'] = cigar(22, 5)
I['GOLDRINGCIGAR'] = cigar(22, 5, ring=True, gem=True)
I['CIGARXXL'] = cigar(28, 6, ring=True)

def stick(w, h, paper, filt, ex_len=2.6, diamond=False, rolled=False):
    a = Art(w, h, {'A': paper[0], 'B': paper[1], 'C': filt[0], 'D': filt[1], 'E': '#8ad8ff', 'F': '#ffffff', 'G': '#3a8ad0'})
    y0, y1 = (.7, h-.7) if not diamond else (h/2-1.1, h/2+1.1)
    fl = w*.28
    a.rect(.7, y0, w-.7-ex_len, y1, 'Z'); bands(a, None, y0, y1, ['A', 'A', 'B'])
    a.rect(.7, y0, fl, y1, 'C'); a.rect(.7, y1-(y1-y0)*.35, fl, y1, 'D')
    for x in (1.6, 3.0, 4.4):
        if x < fl - .3: a.ell(x, (y0+y1)/2-.2, .25, .2, 'D')
    a.rect(fl-.35, y0, fl, y1, 'B')
    if diamond:
        cx, cy = fl/2+.3, (y0+y1)/2
        a.poly([(cx, cy-2.6), (cx+1.8, cy), (cx, cy+2.6), (cx-1.8, cy)], 'E'); a.poly([(cx, cy-2.6), (cx+1.8, cy), (cx, cy)], 'F'); a.poly([(cx, cy), (cx-1.8, cy), (cx, cy+2.6)], 'G')
    ember(a, w-.7-ex_len, w-.7, y0, y1)
    return a
I['SLIM'] = stick(19, 3, ('#ffffff', '#d8d8d8'), ('#f2f2f2', '#c8c8c8'))
I['CIGARILLO'] = stick(17, 4, ('#7a4a28', '#4a2a16'), ('#c8a070', '#9a7048'))
I['DIAMONDCIG'] = stick(20, 7, ('#ffffff', '#d8d8d8'), ('#e89a40', '#b86a20'), diamond=True)

# Selbstgedrehte: krumm, Papier knittrig
a = Art(13, 6, {'A': '#fbf6ea', 'B': '#d8cfb8', 'C': '#b8ab90'})
a.poly([(.8, 1.6), (4.0, 1.4), (9.0, 2.2), (9.4, 4.6), (4.0, 4.2), (1.6, 3.0)], 'A')
a.poly([(1.0, 2.6), (4.0, 3.6), (9.2, 4.0), (9.4, 4.6), (4.0, 4.4), (1.4, 3.0)], 'B')
for x in (3.0, 5.4, 7.6): a.line(x, 2.0, x+.6, 3.8, .2, 'C')
ember(a, 9.0, 12.3, 2.2, 4.6)
I['ROLLIE'] = a

def joint(w, h, paper, crutch, gold=False):
    a = Art(w, h, {'A': paper[0], 'B': paper[1], 'C': crutch[0], 'D': crutch[1], 'E': '#6aa84a', 'F': '#fff8d0'})
    L = (1.0, 1.0); R = (w-3.2, h-3.4)
    dx, dy = R[0]-L[0], R[1]-L[1]; n = math.hypot(dx, dy); nx, ny = -dy/n, dx/n
    def cone(t0, t1, r0, r1, c):
        p = lambda t, r, s: (L[0]+dx*t+nx*r*s, L[1]+dy*t+ny*r*s)
        a.poly([p(t0, r0, 1), p(t1, r1, 1), p(t1, r1, -1), p(t0, r0, -1)], c)
    cone(0, 1, .7, 1.7, 'A'); cone(0, 1, .2, 1.7, 'B') if False else None
    a.clip(lambda x, y: (x-L[0])*nx+(y-L[1])*ny > .35, 'B', 'A')
    cone(0, .2, .75, .95, 'C'); a.clip(lambda x, y: (x-L[0])*nx+(y-L[1])*ny > .2, 'D', 'C')
    for t in (.35, .55, .75): a.ell(L[0]+dx*t-nx*.3, L[1]+dy*t-ny*.3, .25, .25, 'E' if not gold else 'F')
    ex, ey = R[0]+.9, R[1]+.9
    a.ell(ex, ey, 1.9, 1.7, '-'); a.ell(ex-.2, ey-.2, 1.2, 1.0, '+')
    return a
I['JOINT'] = joint(12, 11, ('#fbf6ea', '#d8cfb8'), ('#e8d0a0', '#b8985e'))
I['JOINTXXL'] = joint(14, 11, ('#fbf6ea', '#d8cfb8'), ('#e8d0a0', '#b8985e'))
I['GOLDJOINT'] = joint(12, 11, ('#f6d464', '#c8962a'), ('#e8d0a0', '#b8985e'), gold=True)

def pipe(w, h, sher=False):
    a = Art(w, h, {'A': '#9a5a2a', 'B': '#6a3a18', 'C': '#c8844a', 'D': '#2a1a12', 'E': '#4a3a30', 'F': '#f2c14e'})
    if not sher:
        rbar(a, .7, 2.6, 12.5, 4.6, 'D'); a.rect(1.2, 2.7, 12, 3.1, 'E')
        a.poly([(10.6, 1.0), (16.8, 1.0), (16.6, 5.4), (14.6, 7.2), (12.4, 6.6), (11.0, 4.6)], 'A')
        a.clip(lambda x, y: x > 15.0 or y > 5.6, 'B', 'A'); a.clip(lambda x, y: x < 12.2 and y < 3.4, 'C', 'A')
        a.rect(11.6, .9, 16.2, 1.9, '6'); a.rect(12.2, .9, 15.4, 1.5, '7')
        a.rect(10.2, 2.4, 10.9, 4.8, 'F')
    else:
        for i in range(12):
            t = i/11; x = 1.2 + 11*t; y = 5.2 + 2.0*math.sin(t*math.pi*.9)
            a.ell(x, y, .9, .9, 'D')
        a.ell(1.4, 5.2, .9, .9, 'E')
        a.poly([(13.4, 1.2), (19.6, 1.2), (19.4, 4.6), (17.4, 7.2), (14.6, 7.8), (12.0, 7.4), (13.6, 4.4)], 'A')
        a.clip(lambda x, y: x > 18.0 or y > 6.6, 'B', 'A'); a.clip(lambda x, y: x < 15.0 and y < 4.0, 'C', 'A')
        a.rect(14.2, 1.1, 19.0, 2.1, '6'); a.rect(14.8, 1.1, 18.2, 1.7, '7')
        a.ell(12.4, 7.2, .9, .9, 'F')
    return a
I['PIPE'] = pipe(18, 8)
I['SHERLOCK'] = pipe(21, 9, sher=True)

def vape(w, h, cols, box=False):
    a = Art(w, h, {'A': cols[0], 'B': cols[1], 'C': cols[2], 'D': '#2a2a33', 'E': '#5a5a66', 'F': '#ffffff', 'G': cols[3] if len(cols) > 3 else cols[1]})
    y0, y1 = .7, h-.7
    a.rect(.7, y0+(.6 if box else .3), 3.0, y1-(.6 if box else .3), 'D'); a.rect(.7, y0+(.6 if box else .3), 3.0, y0+(1.0 if box else .7), 'E')
    a.rect(3.0, y0, w-.7, y1, 'Z')
    if len(cols) > 3:
        seg = (w-3.7)/4
        for i, c in enumerate(['A', 'B', 'C', 'G']): a.rect(3.0+seg*i, y0, 3.0+seg*(i+1), y1, c)
    else:
        bands(a, None, y0, y1, ['A', 'B', 'B', 'C'])
    a.rect(3.2, y0+.25, w-1.2, y0+.55, 'F')
    a.rect(w-2.0, y0+.6, w-1.1, y1-.6, 'b')     # LED (Zeichen b wie bisher)
    if box: a.rect(5.0, y1-2.4, 9.0, y1-1.0, 'E'); a.rect(5.4, y1-2.1, 8.6, y1-1.3, 'F')
    return a
I['VAPE'] = vape(18, 5, ['#9aa3ad', '#6a7480', '#3a4450'])
I['FRUITVAPE'] = vape(18, 4, ['#f6a3bd', '#ffd36a', '#8ad8ff', '#a8f0a0'])
I['VAPEXXL'] = vape(20, 7, ['#4a4a58', '#2e2e3a', '#1a1a22'], box=True)

def pick(gold):
    a = Art(8, 3, {'A': '#f2c14e' if gold else '#e8c890', 'B': '#c98a22' if gold else '#b89060', 'C': '#fff0a0' if gold else '#fff0d0'})
    a.poly([(.6, 1.5), (7.4, .9), (7.4, 2.1)], 'A'); a.clip(lambda x, y: y > 1.6, 'B', 'A'); a.clip(lambda x, y: y < 1.3 and x > 3, 'C', 'A')
    return a
I['TOOTHPICK'] = pick(False); I['GOLDPICK'] = pick(True)

a = Art(5, 8, {'A': '#ffffff', 'B': '#4aa3f0', 'C': '#2a6ab0', 'D': '#d8e8f8'})
a.rect(1.9, .6, 3.1, 3.0, 'A'); a.ell(2.5, .9, .6, .4, 'A')
a.rect(.8, 3.0, 4.2, 7.3, 'B'); a.rect(.8, 3.0, 4.2, 3.6, 'D'); a.rect(3.4, 3.6, 4.2, 7.3, 'C'); a.rect(1.4, 4.6, 3.4, 5.8, 'A')
I['NOSESPRAY'] = a

# Kamin: Ziegel, Sims, Öffnung (Flammen malt die App darüber), Herdplatte
a = Art(13, 11, {'A': '#b8503a', 'B': '#8a3424', 'C': '#d87a5a', 'D': '#e8e0d0', 'E': '#b8ae9c', 'F': '#1a1214', 'G': '#3a2a2a', 'H': '#7a7064'})
a.rect(.7, 1.0, 12.3, 10.3, 'A')
for r in range(9):
    y = 1.8 + r*.95; a.rect(.7, y, 12.3, y+.18, 'B')
    off = 0 if r % 2 else 1.3
    for x in range(0, 13, 3): a.rect(.7+x+off, y-.8, .7+x+off+.18, y, 'B')
a.rect(.3, .7, 12.7, 1.9, 'D'); a.rect(.3, 1.5, 12.7, 1.9, 'E')
a.rect(3.0, 4.0, 10.0, 9.2, 'F'); a.ell(6.5, 4.0, 3.5, 1.0, 'F'); a.rect(3.0, 8.4, 10.0, 9.2, 'G')
a.rect(.5, 9.2, 12.5, 10.3, 'H')
I['FIREPLACE'] = a

def fridge(open_):
    a = Art(9, 11, {'A': '#f4f6f8', 'B': '#c8d0d8', 'C': '#9aa4ae', 'D': '#e0f4ff', 'E': '#f6a628', 'F': '#5ab04a', 'G': '#d8283a', 'H': '#4aa3f0'})
    a.rect(.7, .7, 8.3, 9.4, 'A'); a.rect(7.4, .7, 8.3, 9.4, 'B'); a.rect(.7, 3.7, 8.3, 4.2, 'C')
    a.rect(1.2, 9.4, 2.0, 10.3, 'C'); a.rect(7.0, 9.4, 7.8, 10.3, 'C')
    if open_:
        a.rect(1.5, 1.3, 7.0, 3.4, 'D'); a.rect(1.5, 4.6, 7.0, 8.8, 'D')
        a.rect(1.5, 6.6, 7.0, 6.8, 'B')
        a.rect(2.0, 2.0, 2.9, 3.4, 'H'); a.ell(4.2, 2.9, .6, .5, 'E'); a.rect(5.4, 1.8, 6.2, 3.4, 'F')
        a.rect(2.0, 5.2, 3.4, 6.6, 'G'); a.ell(5.0, 6.1, .7, .5, 'F'); a.rect(2.4, 7.4, 5.6, 8.6, 'E')
    else:
        a.rect(6.2, 1.6, 6.7, 3.2, 'C'); a.rect(6.2, 4.8, 6.7, 7.8, 'C')
        a.ell(2.4, 2.0, .5, .5, 'G'); a.rect(3.4, 5.6, 4.6, 6.8, 'E')
    return a
I['FRIDGE'] = fridge(False); I['FRIDGE_OPEN'] = fridge(True)

a = Art(9, 12, {'A': '#2f8a3a', 'B': '#1f6a2a', 'C': '#4ab050', 'D': '#8a5a2a', 'E': '#f2c14e', 'F': '#d8283a', 'G': '#4aa3f0', 'H': '#fff0a0', 'J': '#c84a20'})
for (cy, hw) in ((7.6, 3.9), (5.2, 3.0), (3.0, 2.0)):
    a.poly([(4.5, cy-2.8), (4.5+hw, cy+1.6), (4.5-hw, cy+1.6)], 'A')
    a.poly([(4.5, cy-2.8), (4.5-hw, cy+1.6), (4.5-hw+1.2, cy+1.6)], 'C')
    a.rect(4.5-hw, cy+1.2, 4.5+hw, cy+1.6, 'B')
a.rect(3.8, 9.2, 5.2, 10.4, 'D'); a.rect(3.0, 10.2, 6.0, 11.3, 'J')
# Lichterkette mit den gemeinsamen Zeichen d, b, i: die App lässt sie abwechselnd blinken
for (x, y, c) in ((3.4, 4.4, 'd'), (5.6, 6.0, 'b'), (3.0, 7.8, 'i'), (6.2, 8.4, 'd'), (4.6, 7.0, 'b')): a.ell(x, y, .42, .42, c)
a.poly([(4.5, .2), (5.2, 1.3), (4.5, 2.2), (3.8, 1.3)], 'E'); a.ell(4.4, 1.0, .2, .2, 'H')
I['XMASTREE'] = a

a = Art(12, 5, {'A': '#c8d0d8', 'B': '#8a94a0', 'C': '#eef2f6', 'D': '#4a4a52', 'E': '#ffffff', 'F': '#e89a40'})
a.ell(6.0, 2.0, 5.4, 1.3, 'C'); a.poly([(.7, 2.0), (11.3, 2.0), (10.0, 4.3), (2.0, 4.3)], 'A')
a.ell(6.0, 2.0, 4.0, .8, 'D'); a.clip(lambda x, y: y > 3.4, 'B', 'A')
a.rect(6.4, 1.3, 9.0, 2.0, 'E'); a.rect(5.6, 1.3, 6.4, 2.0, 'F')
I['ASHTRAY'] = a

a = Art(11, 17, {'A': '#c8d0d8', 'B': '#8a94a0', 'C': '#f2c14e', 'D': '#c98a22', 'E': '#3a8ad0', 'F': '#7ac8f0', 'G': '#2a5a9a', 'H': '#4a4a52', 'J': '#ffffff'})
a.ell(5.5, 1.6, 1.6, .8, '6'); a.ell(5.5, 1.4, 1.0, .45, '7')         # Kohle
a.poly([(3.0, 2.2), (8.0, 2.2), (6.6, 3.8), (4.4, 3.8)], 'H')        # Kopf
a.rect(5.0, 3.6, 6.0, 9.4, 'C'); a.rect(5.0, 3.6, 5.3, 9.4, 'J')      # Rauchsäule
a.ell(5.5, 5.8, 3.0, .7, 'D'); a.ell(5.5, 5.6, 2.8, .45, 'C')        # Teller
a.line(6.0, 7.2, 9.4, 8.4, .5, 'H')                                  # Schlauchansatz
a.ell(5.5, 12.6, 4.4, 3.8, 'E'); a.rect(4.0, 8.8, 7.0, 10.0, 'E')   # Glasbauch
a.clip(lambda x, y: y < 11.4, 'F', 'E'); a.clip(lambda x, y: y > 14.6, 'G', 'E')
a.ell(3.4, 11.6, .6, 1.4, 'J')
I['SHISHA'] = a

a = Art(9, 14, {'A': '#cfeaf6', 'B': '#9ac8dc', 'C': '#ffffff', 'D': '#5ab04a', 'E': '#3a8a30', 'F': '#4a4a52'})
a.rect(2.8, .8, 6.2, 9.0, 'A'); a.rect(2.6, .7, 6.4, 1.3, 'B')
a.ell(4.5, 11.0, 3.8, 2.4, 'A'); a.clip(lambda x, y: y > 10.4, 'D', 'A'); a.clip(lambda x, y: y > 12.4, 'E', 'D')
a.rect(3.2, 1.4, 3.7, 9.6, 'C'); a.ell(2.4, 10.6, .4, .8, 'C')
a.line(5.8, 9.0, 7.6, 7.2, .7, 'F'); a.rect(6.8, 6.4, 8.3, 7.4, '6'); a.rect(7.0, 6.4, 8.1, 6.8, 'R')
I['BONG'] = a

a = Art(7, 10, {'A': '#2a2a33', 'B': '#1a1a20', 'C': '#c8d0d8', 'D': '#8a94a0', 'E': '#7ae04a', 'F': '#ffffff'})
a.rect(.8, 1.4, 6.2, 8.8, 'A'); a.ell(3.5, 1.4, 2.7, .7, 'C'); a.ell(3.5, 8.8, 2.7, .7, 'D'); a.rect(.8, 1.4, 6.2, 2.0, 'C'); a.rect(.8, 8.2, 6.2, 8.8, 'D')
a.rect(5.2, 2.0, 6.2, 8.2, 'B'); a.rect(1.4, 2.4, 1.8, 7.8, 'F')
a.line(2.4, 3.2, 2.8, 7.0, .45, 'E'); a.line(3.5, 3.0, 3.5, 7.2, .45, 'E'); a.line(4.6, 3.2, 4.2, 7.0, .45, 'E')
I['ENERGYCAN'] = a

def snus(open_):
    a = Art(10, 8, {'A': '#ffffff', 'B': '#c8d0d8', 'C': '#2f6fd6', 'D': '#1d4a96', 'E': '#e8e0d0', 'F': '#b8ae9c'})
    a.rect(.8, 3.4, 9.2, 7.0, 'A'); a.rect(.8, 6.2, 9.2, 7.0, 'B')
    a.rect(.8, 4.2, 9.2, 5.0, 'C'); a.rect(1.8, 5.4, 2.6, 6.0, 'C'); a.rect(7.4, 5.4, 8.2, 6.0, 'C')
    if open_:
        a.rect(.8, 2.4, 9.2, 3.4, 'E'); [a.ell(x, 2.9, .6, .4, 'F') for x in (2.4, 4.4, 6.4, 8.0)]
        a.rect(1.6, .6, 8.4, 1.6, 'D')
    else:
        a.rect(.6, 2.0, 9.4, 3.4, 'C'); a.rect(.6, 2.0, 9.4, 2.4, 'A'); a.rect(.6, 3.0, 9.4, 3.4, 'D')
    return a
I['SNUSCAN'] = snus(False); I['SNUSCAN_OPEN'] = snus(True)

def pack(open_):
    a = Art(8, 9, {'A': '#ffffff', 'B': '#d8d8d8', 'C': '#d8283a', 'D': '#a01e2a', 'E': '#f2c14e', 'F': '#e89a40'})
    a.rect(.8, 2.2, 7.2, 8.2, 'A'); a.rect(.8, 3.4, 7.2, 8.2, 'C'); a.rect(6.2, 2.2, 7.2, 8.2, 'D'); a.rect(.8, 7.4, 7.2, 8.2, 'D')
    a.rect(2.0, 4.4, 5.6, 5.6, 'A'); a.rect(2.4, 4.8, 5.2, 5.2, 'E')
    if open_:
        for x in (2.0, 3.6): a.rect(x, .6, x+1.0, 2.4, 'A'); a.rect(x, .6, x+1.0, 1.2, 'F')
    else:
        a.rect(.8, 2.2, 7.2, 3.0, 'B')
    return a
I['CIGPACK'] = pack(False); I['CIGPACK_OPEN'] = pack(True)

def zippo(open_):
    a = Art(8, 9, {'A': '#d8dee4', 'B': '#9aa4ae', 'C': '#ffffff', 'D': '#6a7480', 'E': '#f2c14e'})
    a.rect(.8, 4.0 if open_ else 2.4, 7.2, 8.2, 'A'); a.rect(6.0, 2.4, 7.2, 8.2, 'B'); a.rect(1.4, 3.0, 1.9, 7.6, 'C')
    a.rect(.8, 4.6, 7.2, 5.0, 'D'); a.ell(4.0, 6.6, .9, .7, 'E')
    if open_:
        a.rect(.8, .8, 3.0, 4.0, 'A'); a.rect(2.6, .8, 3.0, 4.0, 'B')
        a.rect(3.8, 2.6, 6.0, 4.0, 'D'); a.ell(4.9, 1.8, .9, 1.3, '7'); a.ell(4.9, 2.1, .5, .8, '8')
    return a
I['ZIPPO'] = zippo(False); I['ZIPPO_OPEN'] = zippo(True)

# Goldbarren: Gold mit den gemeinsamen Zeichen i/I, damit das Funkeln der App (i → I) wirkt
a = Art(11, 7, {'C': '#c98a22', 'D': '#8a5a10'})
def bar(x0, y0, x1, y1):
    a.poly([(x0+.6, y0), (x1-.6, y0), (x1, y1), (x0, y1)], 'i'); a.rect(x0+.6, y0, x1-.6, y0+.35, 'I'); a.rect(x0, y1-.4, x1, y1, 'C'); a.line(x0+1.5, y0+.8, x1-1.5, y0+.8, .2, 'D')
bar(.7, 3.6, 5.7, 6.3); bar(5.3, 3.6, 10.3, 6.3); bar(3.0, .8, 8.0, 3.5)
I['GOLDBARS'] = a

if __name__ == '__main__':
    import json
    json.dump({k: {'pal': v.pal, '2': v.render(2), '3': v.render(3)} for k, v in I.items()}, open(sys.argv[1], 'w'))
