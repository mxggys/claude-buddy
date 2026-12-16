import sys; sys.path.insert(0, '.')
from gen import Art
I = {}
def can(w, h, body, band, mark):
    a = Art(w, h, {'A': body[0], 'B': body[1], 'C': body[2], 'D': body[3], 'E': band[0], 'F': band[1], 'G': band[2], 'H': '#ffffff', 'J': '#c8d0d8', 'K': '#8a94a0', 'L': mark[0], 'M': mark[1]})
    L, R = 1.0, w-1.0
    a.rect(L+.6, .8, R-.6, 2.2, 'K'); a.ell(w/2, 1.4, (R-L)/2-.6, .7, 'J'); a.rect(w/2-1.2, .9, w/2+.8, 1.5, 'K')   # Deckel + Lasche
    a.rect(L, 2.2, R, h-2.0, 'A')
    a.rect(L, 2.2, R, 3.2, 'J'); a.rect(L, h-3.0, R, h-2.0, 'J'); a.rect(L+.6, h-2.0, R-.6, h-.9, 'K')            # Ränder
    a.clip(lambda x, y: x > R-2.2, 'C', 'A'); a.clip(lambda x, y: x < L+1.0, 'B', 'A'); a.clip(lambda x, y: R-1.0 < x, 'D', 'C')
    a.rect(L+1.4, 3.6, L+1.9, h-3.4, 'H')                                                                       # Glanzstreifen
    return a
def band(a, y0, y1, w, c):
    a.rect(1.0, y0, w-1.0, y1, c[0]); a.rect(1.0, y0, w-1.0, y0+.5, c[1]); a.rect(w-3.2, y0, w-1.0, y1, c[2])
# Orangen-Dose: Silber mit orangem Band und Orange
a = can(14, 30, ['#e8ecf0', '#ffffff', '#a8b0b8', '#7a848e'], ['#f29a3a', '#ffc070', '#c86a1a'], ['#f29a3a', '#5ab04a'])
band(a, 4.6, 8.6, 14, ['E', 'F', 'G'])
a.ell(7.0, 15.0, 3.0, 3.0, 'E'); a.ell(6.2, 14.2, 1.0, .8, 'F'); a.ell(7.0, 15.0, .5, .5, 'G'); a.ell(8.4, 11.8, 1.1, .6, 'M')
for i in range(4): a.rect(3.0, 20.5+i*1.6, 10.0-i*1.2, 21.2+i*1.6, 'G')
I['ORANGECAN'] = a
# Limetten-Dose: Silber mit grünem Band und Limettenscheibe
a = can(14, 30, ['#e8ecf0', '#ffffff', '#a8b0b8', '#7a848e'], ['#7ad04a', '#b8f080', '#3a8a2a'], ['#9ae05a', '#3a8a2a'])
a.pal.update({'N': '#e8f8c0'})
band(a, 4.6, 8.6, 14, ['E', 'F', 'G'])
a.ell(7.0, 15.0, 3.0, 3.0, 'G'); a.ell(7.0, 15.0, 2.5, 2.5, 'L'); a.ell(7.0, 15.0, .5, .5, 'N')
import math
for ang in range(0, 360, 45): a.line(7.0, 15.0, 7.0+2.3*math.cos(math.radians(ang)), 15.0+2.3*math.sin(math.radians(ang)), .25, 'N')
for i in range(4): a.rect(3.0, 20.5+i*1.6, 10.0-i*1.2, 21.2+i*1.6, 'G')
I['LIMECAN'] = a
# Schwarze Energydose: schwarz matt mit grünem Blitz und Silberrand
a = can(14, 26, ['#1e1e22', '#3a3a42', '#121214', '#08080a'], ['#2a2a30', '#4a4a52', '#141418'], ['#7ae04a', '#c8ff9a'])
a.poly([(8.4, 4.6), (4.2, 12.2), (7.0, 12.2), (5.4, 18.4), (10.0, 9.6), (7.2, 9.6), (9.2, 4.6)], 'L')
a.poly([(8.4, 4.6), (9.2, 4.6), (7.6, 8.0), (7.0, 8.0)], 'M')
a.rect(3.0, 19.6, 11.0, 20.4, 'K'); a.rect(4.0, 21.0, 10.0, 21.6, 'K')
I['BLACKCAN'] = a
# Bett (für Album und Vorschau): Holzpfosten, Kissen, Matratze, Laken mit Karo, Rahmen, Füße
a = Art(46, 7, {'A': '#b8913f', 'B': '#efd27c', 'C': '#8a6a2a', 'D': '#f7f3ee', 'E': '#d9d3c7', 'F': '#3d5aa8', 'G': '#2b3f80'})
a.rect(.7, .7, 2.6, 6.3, 'A'); a.rect(43.4, 1.8, 45.3, 6.3, 'A'); a.rect(.7, .7, 1.2, 6.3, 'B'); a.rect(43.4, 1.8, 43.9, 6.3, 'B')
a.rect(2.6, 2.2, 43.4, 3.0, 'D'); a.rect(2.6, 3.0, 43.4, 4.6, 'F')
for i in range(14): a.rect(3.0 + i*3.0, 3.0, 4.5 + i*3.0, 4.6, 'G') if i % 2 else None
a.ell(6.0, 1.8, 3.0, 1.0, 'D'); a.ell(6.4, 2.2, 2.4, .5, 'E')
a.rect(2.6, 4.6, 43.4, 5.6, 'A'); a.rect(2.6, 4.6, 43.4, 4.9, 'B'); a.rect(2.6, 5.4, 43.4, 5.6, 'C')
I['BED'] = a
if __name__ == '__main__':
    import json
    json.dump({k: {'pal': v.pal, '2': v.render(2), '3': v.render(3)} for k, v in I.items()}, open(sys.argv[1], 'w'))
