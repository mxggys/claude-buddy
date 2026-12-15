import sys; sys.path.insert(0, '.')
from gen import Art
GOLD = {'A': '#f2c14e', 'B': '#fff0a0', 'C': '#c98a22', 'D': '#d8283a', 'E': '#ff8f9a', 'F': '#2f6fe0', 'G': '#ffffff', 'H': '#8a5a10', 'J': '#7ad0ff'}
I = {}

def crown(w, tips, h=6, gem=True, goldy=False):
    a = Art(w, h, GOLD)
    L, R, top, valley, base = 1, w-1, 1.2, 3.1, h-1
    pts = [(L, base), (L, top+0.6)]
    xs = [L + (R-L)*i/(tips-1) for i in range(tips)]
    for i in range(tips-1):
        pts.append((xs[i]+(xs[i+1]-xs[i])/2, valley))
        pts.append((xs[i+1], top+0.6 if i < tips-2 else top+0.6))
    pts += [(R, base)]
    a.poly(pts, 'A')
    for x in xs: a.ell(min(max(x, L+.55), R-.55), top+.35, .62, .62, 'A'); a.ell(min(max(x, L+.55), R-.55)-.2, top+.15, .22, .22, 'G')
    a.rect(L, base-1.7, R, base, 'C' if not goldy else 'A')
    a.rect(L, base-1.7, R, base-1.35, 'B')
    a.rect(L, base-.35, R, base, 'H')
    a.clip(lambda x, y: x < L+.45, 'B', 'A')
    if gem:
        cx = w/2
        a.ell(cx, base-.85, .75, .6, 'D'); a.ell(cx-.25, base-1.05, .25, .18, 'E')
        for gx in (L+(R-L)*.2, L+(R-L)*.8): a.ell(gx, base-.85, .42, .42, 'F'); a.ell(gx-.12, base-1, .14, .14, 'J')
    return a

I['CROWN'] = crown(9, 3)
I['GOLDCROWN'] = crown(9, 4, goldy=True)
I['SIMPLECROWN'] = crown(11, 3, gem=False)

# Goldkette: V-Kette aus Gliedern mit Anhänger
a = Art(13, 9, GOLD)
for i in range(9):
    t = i/8
    for side in (-1, 1):
        x = 6.5 + side*(5.3 - 4.3*t); y = 1.2 + 3.6*t
        a.ell(x, y, .62, .5, 'A'); a.ell(x-.15, y-.15, .22, .18, 'B')
a.poly([(6.5, 4.6), (8.2, 6.2), (6.5, 8.3), (4.8, 6.2)], 'A')
a.poly([(6.5, 5.3), (7.4, 6.2), (6.5, 7.4), (5.6, 6.2)], 'F')
a.poly([(6.5, 5.3), (6.9, 5.8), (6.3, 6.3), (6.0, 5.9)], 'J')
I['GOLDCHAIN'] = a

# Capybara (Seitenansicht, schaut nach links)
CAPY = {'A': '#3a2618', 'B': '#7a4c2c', 'C': '#a0693c', 'D': '#c08650', 'E': '#d9a46c', 'F': '#1a0f0a', 'G': '#ffffff', 'H': '#f29a3a', 'J': '#e07020', 'K': '#5ab04a'}
a = Art(14, 11, CAPY)
a.ell(8.2, 6.2, 5.0, 3.6, 'C')               # Körper
a.ell(4.0, 4.6, 3.0, 2.4, 'C')               # Kopf
a.rect(1.0, 3.6, 3.6, 6.4, 'C')               # Schnauze (eckig)
a.ell(1.6, 5.0, 1.0, 1.5, 'C')
a.ell(8.6, 7.3, 4.2, 2.3, 'B')               # Bauch-Schatten
a.ell(8.4, 4.7, 3.8, 1.6, 'D')               # Rücken-Licht
a.ell(3.6, 3.6, 1.8, 0.9, 'D')
a.ell(5.0, 2.4, .7, .6, 'B')                  # Ohr
for x in (4.4, 6.8, 9.6, 11.8): a.rect(x, 8.2, x+1.2, 10.0, 'B')  # Beine
a.ell(3.2, 4.3, .42, .42, 'F'); a.ell(3.05, 4.15, .13, .13, 'G')  # Auge
a.ell(1.2, 4.8, .35, .3, 'A')                 # Nase
a.line(1.3, 6.0, 2.6, 6.2, .25, 'B')          # Maul
a.ell(4.4, 1.6, .9, .7, 'H'); a.ell(4.2, 1.4, .3, .25, 'G'); a.ell(4.4, 1.6, .25, .25, 'J')  # Orange
a.line(4.6, 1.0, 5.2, .5, .35, 'K')
I['CAPY'] = a

# Katze (sitzend, orange getigert)
CAT = {'A': '#2b2b33', 'B': '#ff8b9b', 'C': '#f29a3a', 'D': '#ffbf6a', 'E': '#c86a1a', 'F': '#fff1dc', 'G': '#ffffff', 'H': '#7ac85a'}
a = Art(13, 10, CAT)
a.ell(6.0, 7.3, 4.6, 2.4, 'C')                # Körper
a.ell(5.6, 4.6, 4.2, 3.0, 'C')                # Kopf
a.poly([(1.6, 3.6), (2.0, .8), (4.2, 2.4)], 'C'); a.poly([(9.6, 3.6), (9.2, .8), (7.0, 2.4)], 'C')
a.poly([(2.2, 3.0), (2.3, 1.6), (3.5, 2.5)], 'B'); a.poly([(9.0, 3.0), (8.9, 1.6), (7.7, 2.5)], 'B')
a.line(10.0, 8.6, 12.2, 6.8, .9, 'C'); a.ell(12.0, 6.6, .6, .6, 'E')  # Schwanz
a.ell(5.6, 6.0, 2.0, 1.2, 'F')                # Schnauze hell
for x in (3.0, 5.6, 8.2): a.line(x, 2.2, x+.2, 3.4, .45, 'E')  # Streifen
a.ell(3.7, 4.4, .65, .75, 'H'); a.ell(7.5, 4.4, .65, .75, 'H')
a.rect(3.55, 3.75, 3.85, 5.1, 'A'); a.rect(7.35, 3.75, 7.65, 5.1, 'A')
a.ell(3.45, 4.0, .18, .18, 'G'); a.ell(7.25, 4.0, .18, .18, 'G')
a.poly([(5.1, 5.4), (6.1, 5.4), (5.6, 6.0)], 'B')
for x in (3.4, 5.0, 6.6): a.ell(x, 9.2, .8, .55, 'D')  # Pfoten
I['CAT'] = a

# Drink mit Eis, Orangenscheibe und Strohhalm
DR = {'A': '#eaf4f8', 'B': '#b8cbd6', 'C': '#7a1018', 'D': '#a8201e', 'E': '#d8402a', 'F': '#ff9a3a', 'G': '#d0ecff', 'H': '#ffffff', 'J': '#f6c640', 'K': '#3aa0e0'}
a = Art(17, 18, DR)
a.poly([(3.0, 4.0), (15.6, 4.0), (14.6, 16.4), (4.0, 16.4)], 'A')          # Glas
a.poly([(3.8, 5.6), (14.8, 5.6), (14.0, 15.4), (4.6, 15.4)], 'D')          # Getränk
a.clip(lambda x, y: y > 11.5, 'C', 'D')
a.clip(lambda x, y: y < 7.2, 'E', 'D')
for (x, y) in ((6.6, 6.8), (10.4, 7.6), (8.2, 10.0)): a.rect(x, y, x+2.2, y+2.0, 'G'); a.rect(x+.3, y+.3, x+.9, y+.8, 'H')  # Eis
a.rect(3.0, 4.0, 15.6, 4.6, 'H')                                           # Glasrand
a.rect(4.0, 15.4, 14.6, 16.4, 'B')                                         # Boden
a.line(3.7, 5.0, 4.5, 15.0, .5, 'H')                                       # Glanz
a.line(14.0, 5.5, 13.4, 15.0, .6, 'B')
a.ell(3.4, 3.4, 2.6, 2.6, 'J'); a.ell(3.4, 3.4, 2.0, 2.0, 'F'); a.ell(3.4, 3.4, .45, .45, 'J')  # Orangenscheibe
for ang in range(0, 360, 60):
    import math; a.line(3.4, 3.4, 3.4+1.9*math.cos(math.radians(ang)), 3.4+1.9*math.sin(math.radians(ang)), .22, 'J')
a.line(11.0, 13.0, 13.6, .8, .7, 'K')                                      # Strohhalm
I['DRINK'] = a

# Bubble-Tea
BT = {'A': '#ecc89c', 'B': '#d8b888', 'C': '#ffffff', 'D': '#e88ab0', 'E': '#3a2418', 'F': '#6a4a38', 'G': '#cfe8ff'}
a = Art(8, 10, BT)
a.ell(4.0, 3.3, 3.2, 1.4, 'G'); a.rect(.9, 3.3, 7.1, 3.9, 'C')            # Deckel
a.poly([(1.0, 3.9), (7.0, 3.9), (6.3, 9.0), (1.7, 9.0)], 'A')             # Becher
a.clip(lambda x, y: y < 5.0, 'B', 'A')
for (x, y) in ((2.4, 8.3), (3.4, 8.4), (4.4, 8.4), (5.4, 8.3), (2.9, 7.6), (3.9, 7.6), (4.9, 7.6)): a.ell(x, y, .46, .42, 'E'); a.ell(x-.15, y-.12, .13, .11, 'F')
a.line(1.8, 4.4, 2.2, 8.6, .35, 'C')
a.line(4.6, 3.6, 3.0, .3, .8, 'D')                                         # Strohhalm
I['BUBBLETEA'] = a

# Mini-Teddy
TD = {'A': '#b07040', 'B': '#d89a62', 'C': '#f2d0a8', 'D': '#2a160c', 'E': '#ffffff', 'F': '#e05a6a'}
a = Art(7, 8, TD)
a.ell(1.5, 1.5, .9, .9, 'A'); a.ell(5.5, 1.5, .9, .9, 'A'); a.ell(1.5, 1.5, .4, .4, 'C'); a.ell(5.5, 1.5, .4, .4, 'C')
a.ell(3.5, 5.8, 2.3, 1.8, 'A'); a.ell(3.5, 6.0, 1.2, 1.1, 'C')
a.ell(3.5, 3.0, 2.4, 1.9, 'A'); a.ell(3.0, 2.3, 1.2, .7, 'B')
a.ell(3.5, 3.6, 1.0, .7, 'C'); a.ell(3.5, 3.4, .35, .25, 'D')
a.ell(2.4, 2.8, .28, .3, 'D'); a.ell(4.6, 2.8, .28, .3, 'D'); a.ell(2.3, 2.7, .1, .1, 'E'); a.ell(4.5, 2.7, .1, .1, 'E')
a.poly([(2.6, 4.6), (3.5, 5.0), (2.6, 5.4)], 'F'); a.poly([(4.4, 4.6), (3.5, 5.0), (4.4, 5.4)], 'F')
a.ell(1.7, 7.2, .7, .5, 'A'); a.ell(5.3, 7.2, .7, .5, 'A')
I['MINITEDDY'] = a

# Geschenk (rot mit Goldschleife) und goldenes Geschenk
def gift(body, light, dark, band, bandl):
    a = Art(8, 8, {'A': body, 'B': light, 'C': dark, 'D': band, 'E': bandl, 'G': '#ffffff'})
    a.rect(1.2, 3.2, 6.8, 6.8, 'A'); a.rect(1.0, 2.6, 7.0, 3.8, 'B')          # Kiste + Deckel
    a.rect(1.2, 5.8, 6.8, 6.8, 'C')
    a.rect(3.4, 2.6, 4.6, 6.8, 'D'); a.rect(3.4, 2.6, 3.8, 6.8, 'E')        # Band
    a.ell(2.8, 1.7, 1.2, .8, 'D'); a.ell(5.2, 1.7, 1.2, .8, 'D'); a.ell(4.0, 2.2, .6, .5, 'E')  # Schleife
    a.ell(2.6, 1.5, .35, .25, 'E'); a.ell(5.0, 1.5, .35, .25, 'E')
    a.ell(1.9, 3.1, .25, .2, 'G')
    return a
I['GIFT'] = gift('#d8323e', '#f05a5a', '#a01e2a', '#f2c14e', '#fff0a0')
I['GIFTGOLD'] = gift('#f2c14e', '#ffe680', '#c98a22', '#d8323e', '#ff8a94')

if __name__ == '__main__':
    import json
    out = {}
    for k, art in I.items():
        out[k] = {'pal': art.pal, '2': art.render(2), '3': art.render(3)}
    json.dump(out, open(sys.argv[1], 'w'))
