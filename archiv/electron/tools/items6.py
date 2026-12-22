# Neue Teile (1.67): Pilzhut, Kochmütze, Rentiergeweih, Glöckchen-Halsband, Eule ✦, Schnecke, Mini-Schneemann
import sys, os, math; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gen import Art
I = {}
# Pilzhut: roter Hut mit weißen Punkten, heller Rand
a = Art(13, 7, {'A': '#e8463c', 'B': '#ff7a6a', 'C': '#b02a24', 'D': '#ffffff', 'E': '#f2e8d8'})
a.ell(6.5, 5.6, 6.0, 4.6, 'A'); a.rect(0, 5.7, 13, 7, '.')
a.clip(lambda x, y: x < 5.0 and y < 3.6, 'B', 'A'); a.clip(lambda x, y: y > 4.6, 'C', 'A')
a.ell(6.5, 5.6, 5.6, .7, 'E')
for (x, y, r) in ((3.6, 2.8, .8), (7.2, 1.9, .9), (10.0, 3.6, .7), (5.6, 4.3, .55), (8.8, 4.6, .45)):
    a.ell(x, y, r, r * .9, 'D')
I['FLYCAP'] = a
# Kochmütze: weißer Bausch, Band unten
a = Art(11, 10, {'A': '#ffffff', 'B': '#e6e6ee', 'C': '#c8c8d4', 'D': '#f4f4f8'})
a.ell(3.4, 3.4, 2.6, 2.4, 'A'); a.ell(7.6, 3.4, 2.6, 2.4, 'A'); a.ell(5.5, 2.6, 2.8, 2.4, 'A')
a.rect(2.2, 4.4, 8.8, 7.4, 'A'); a.clip(lambda x, y: x > 6.4, 'B', 'A')
a.rect(1.8, 7.0, 9.2, 9.0, 'D'); a.rect(1.8, 8.2, 9.2, 9.0, 'C')
a.line(4.2, 4.6, 4.2, 6.8, .2, 'B'); a.line(6.8, 4.6, 6.8, 6.8, .2, 'C')
I['CHEFHAT'] = a
# Rentiergeweih: zwei braune Geweihe auf einem Haarreif
a = Art(15, 8, {'A': '#9a6a3a', 'B': '#c08a50', 'C': '#6a4424', 'D': '#3a3a44', 'E': '#ff4a3a'})
for s in (1, -1):
    cx = 7.5 - s * 4.2
    a.line(cx, 7.0, cx - s * .8, 2.0, .55, 'A')
    a.line(cx - s * .5, 4.6, cx - s * 2.4, 3.0, .45, 'A'); a.line(cx - s * 2.4, 3.0, cx - s * 2.8, 1.2, .4, 'A')
    a.line(cx - s * .7, 3.2, cx + s * 1.0, 1.2, .4, 'B'); a.line(cx - s * .8, 2.0, cx - s * 1.0, .6, .35, 'B')
a.ell(7.5, 7.4, 6.8, .6, 'D'); a.ell(7.5, 7.0, 6.6, .3, 'C')
a.ell(3.3, 7.0, .5, .5, 'E'); a.ell(11.7, 7.0, .5, .5, 'E')
I['ANTLERS'] = a
# Glöckchen-Halsband: rotes Band, goldene Glocke in der Mitte
a = Art(13, 6, {'A': '#d0343a', 'B': '#ff5a5a', 'C': '#901c24', 'D': '#f2c14e', 'E': '#fff0a0', 'F': '#b8862a', 'G': '#3a2a14'})
for i in range(30):
    t = i / 29; x = 1.0 + 11.0 * t; y = 1.0 + 1.6 * math.sin(t * math.pi)
    a.ell(x, y, .7, .55, 'A'); a.ell(x, y - .3, .5, .2, 'B')
a.clip(lambda x, y: y > 2.6, 'C', 'A')
a.ell(6.5, 4.2, 1.5, 1.4, 'D'); a.ell(6.0, 3.7, .5, .4, 'E'); a.clip(lambda x, y: x > 7.0, 'F', 'D')
a.line(5.4, 4.8, 7.6, 4.8, .2, 'F'); a.ell(6.5, 5.4, .35, .3, 'G')
I['BELLCOLLAR'] = a
# Eule ✦: braun-beige, große runde Augen, kleine Ohrbüschel
a = Art(10, 11, {'A': '#8a5a34', 'B': '#b07a4a', 'C': '#e8d2a8', 'D': '#ffffff', 'E': '#1a1214', 'F': '#f6a628', 'G': '#6a4024', 'H': '#f2c14e'})
a.ell(5.0, 6.6, 3.8, 4.0, 'A'); a.ell(5.0, 3.6, 3.4, 2.6, 'A')
a.poly([(1.8, 2.4), (1.6, .4), (3.2, 1.6)], 'A'); a.poly([(8.2, 2.4), (8.4, .4), (6.8, 1.6)], 'A')
a.ell(5.0, 7.4, 2.4, 2.6, 'C')
for (x, y) in ((4.2, 6.6), (5.8, 6.6), (5.0, 7.8), (4.2, 9.0), (5.8, 9.0)): a.ell(x, y, .45, .3, 'B')
a.ell(3.5, 3.6, 1.3, 1.3, 'D'); a.ell(6.5, 3.6, 1.3, 1.3, 'D')
a.ell(3.6, 3.7, .7, .75, 'E'); a.ell(6.4, 3.7, .7, .75, 'E'); a.ell(3.4, 3.4, .22, .22, 'D'); a.ell(6.2, 3.4, .22, .22, 'D')
a.poly([(4.5, 4.6), (5.5, 4.6), (5.0, 5.6)], 'F')
a.ell(1.4, 6.8, .9, 2.4, 'G'); a.ell(8.6, 6.8, .9, 2.4, 'G')
a.ell(3.8, 10.4, .8, .4, 'H'); a.ell(6.2, 10.4, .8, .4, 'H')
I['OWL'] = a
# Schnecke: Spiralhaus, weicher Körper, Fühler
a = Art(12, 8, {'A': '#c88a4a', 'B': '#e8b070', 'C': '#8a5a2a', 'D': '#b8d890', 'E': '#d8f0b0', 'F': '#1a1214', 'G': '#ff8bb0'})
a.ell(6.0, 7.0, 5.4, .9, 'D'); a.ell(2.2, 5.6, 1.4, 1.6, 'D'); a.ell(6.0, 6.8, 5.0, .4, 'E')
a.line(1.6, 4.4, 1.0, 1.6, .25, 'D'); a.line(2.6, 4.4, 3.0, 1.6, .25, 'D')
a.ell(1.0, 1.4, .45, .45, 'F'); a.ell(3.0, 1.4, .45, .45, 'F'); a.ell(1.7, 6.0, .4, .25, 'G')
a.ell(7.0, 4.0, 3.4, 3.2, 'A'); a.clip(lambda x, y: x < 6.0 and y < 3.4, 'B', 'A')
for i in range(40):
    t = i / 39 * 2.2 * math.pi; r = .3 + 2.4 * (i / 39)
    a.ell(7.0 + r * math.cos(t), 4.0 + r * math.sin(t), .28, .28, 'C')
I['SNAIL'] = a
# Mini-Schneemann: zwei Kugeln, Möhrennase, Schal, Knöpfe
a = Art(9, 12, {'A': '#ffffff', 'B': '#dbe8f4', 'C': '#1a1214', 'D': '#f6862a', 'E': '#d0343a', 'F': '#ff6a6a', 'G': '#3a3a44'})
a.ell(4.5, 8.4, 3.4, 3.2, 'A'); a.ell(4.5, 3.8, 2.4, 2.3, 'A')
a.clip(lambda x, y: x > 5.6, 'B', 'A')
a.rect(2.4, .4, 6.6, 1.8, 'G'); a.rect(1.6, 1.6, 7.4, 2.2, 'G')
a.ell(3.7, 3.5, .32, .36, 'C'); a.ell(5.3, 3.5, .32, .36, 'C')
a.poly([(4.4, 4.2), (4.6, 4.6), (7.0, 4.6)], 'D')
a.ell(4.5, 6.0, 2.6, .55, 'E'); a.rect(5.4, 6.0, 6.2, 8.2, 'E'); a.ell(3.6, 5.8, .6, .2, 'F')
for y in (7.8, 9.2): a.ell(4.5, y, .35, .35, 'C')
I['MINISNOWMAN'] = a
