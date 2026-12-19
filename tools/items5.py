# Neue Teile (1.64): Zauberhut, Blumenkranz, Diadem ✦, Perlenkette, Blumenkette, Pinguin, Frosch, Goldfisch-Glas, Quietscheente
import sys, os, math; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gen import Art
I = {}
# Zauberhut: spitz, leicht geknickt, mit Sternen und Krempe
a = Art(11, 10, {'A': '#5a3aa8', 'B': '#7a5ad0', 'C': '#3a2478', 'D': '#f2c14e', 'E': '#fff0a0'})
a.poly([(1.0, 8.4), (10.0, 8.4), (6.6, 3.6), (8.6, 1.0), (5.0, 2.8), (3.6, 4.6)], 'A')
a.poly([(3.6, 4.6), (5.0, 2.8), (8.6, 1.0), (5.6, 3.6), (4.6, 5.6)], 'B')
a.ell(5.5, 8.4, 5.0, 1.0, 'C'); a.ell(5.5, 8.1, 4.6, .6, 'A')
for (x, y, r) in ((4.6, 6.4, .55), (7.0, 5.2, .4), (6.0, 7.2, .3)):
    a.poly([(x, y - r * 1.6), (x + r * .5, y - r * .5), (x + r * 1.6, y), (x + r * .5, y + r * .5), (x, y + r * 1.6), (x - r * .5, y + r * .5), (x - r * 1.6, y), (x - r * .5, y - r * .5)], 'D')
a.ell(8.6, 1.1, .5, .5, 'E')
I['WIZARD'] = a
# Blumenkranz: grüner Kranz mit bunten Blüten
a = Art(13, 5, {'A': '#5ab04a', 'B': '#3a8a30', 'C': '#ff8bb0', 'D': '#ffe680', 'E': '#ffffff', 'F': '#8ac8ff', 'G': '#f6a628'})
a.ell(6.5, 3.2, 5.6, 1.2, 'A'); a.ell(6.5, 3.6, 5.4, .7, 'B')
for (x, c) in ((2.0, 'C'), (4.3, 'E'), (6.5, 'F'), (8.7, 'C'), (11.0, 'E')):
    for ang in range(0, 360, 72):
        a.ell(x + .75 * math.cos(math.radians(ang)), 2.4 + .75 * math.sin(math.radians(ang)), .55, .55, c)
    a.ell(x, 2.4, .45, .45, 'D' if c != 'D' else 'G')
I['FLOWERCROWN'] = a
# Diadem ✦: zarter Silberbogen mit Diamant in der Mitte
a = Art(11, 6, {'A': '#dfe6ee', 'B': '#ffffff', 'C': '#9aa6b4', 'D': '#8ad8ff', 'E': '#3a8ad0', 'F': '#ff8bc8'})
a.poly([(1.0, 5.2), (3.0, 3.6), (5.5, 1.0), (8.0, 3.6), (10.0, 5.2), (9.0, 5.2), (7.4, 4.2), (5.5, 2.8), (3.6, 4.2), (2.0, 5.2)], 'A')
a.line(1.4, 5.0, 5.5, 1.6, .25, 'B'); a.line(9.6, 5.0, 7.6, 3.4, .25, 'C')
a.poly([(5.5, .6), (6.5, 2.0), (5.5, 3.5), (4.5, 2.0)], 'D'); a.poly([(5.5, .6), (6.5, 2.0), (5.5, 2.0)], 'B'); a.poly([(5.5, 2.0), (4.5, 2.0), (5.5, 3.5)], 'E')
for x in (3.2, 7.8): a.ell(x, 4.0, .4, .4, 'F')
I['TIARA'] = a
# Perlenkette: Bogen aus Perlen mit Glanzpunkt
a = Art(13, 7, {'A': '#f4efe6', 'B': '#ffffff', 'C': '#cfc6b4', 'D': '#f2c14e'})
for i in range(11):
    t = i / 10; x = 1.6 + 9.8 * t; y = 1.4 + 4.0 * math.sin(t * math.pi)
    a.ell(x, y, .62, .62, 'A'); a.ell(x - .2, y - .2, .2, .2, 'B'); a.ell(x + .2, y + .25, .25, .2, 'C')
a.ell(6.5, 6.1, .45, .45, 'D')
I['PEARLS'] = a
# Blumenkette (Lei): bunte Blüten im Bogen
a = Art(15, 6, {'A': '#ff6a8a', 'B': '#ffd36a', 'C': '#ff9a3a', 'D': '#c86ad8', 'E': '#fff6d0', 'F': '#5ab04a'})
cols = ['A', 'B', 'C', 'D']
for i in range(9):
    t = i / 8; x = 1.8 + 11.4 * t; y = 1.5 + 3.0 * math.sin(t * math.pi)
    a.ell(x, y, .95, .85, cols[i % 4]); a.ell(x, y, .3, .3, 'E')
a.ell(4.0, 4.6, .5, .3, 'F'); a.ell(11.0, 4.6, .5, .3, 'F')
I['LEI'] = a
# Pinguin: schwarzer Rücken, weißer Bauch, orange Füße und Schnabel
a = Art(9, 11, {'A': '#2a2e38', 'B': '#4a5060', 'C': '#ffffff', 'D': '#e8e6e0', 'E': '#f6a628', 'F': '#1a1214', 'G': '#ff8bb0'})
a.ell(4.5, 6.4, 3.4, 3.8, 'A'); a.ell(4.5, 3.4, 2.8, 2.5, 'A')
a.ell(4.5, 7.0, 2.4, 3.0, 'C'); a.ell(4.5, 4.2, 1.9, 1.6, 'C'); a.clip(lambda x, y: x > 5.6, 'D', 'C')
a.ell(3.6, 3.4, .38, .45, 'F'); a.ell(5.4, 3.4, .38, .45, 'F'); a.ell(3.5, 3.25, .12, .12, 'C'); a.ell(5.3, 3.25, .12, .12, 'C')
a.poly([(4.0, 4.3), (5.0, 4.3), (4.5, 5.1)], 'E'); a.ell(3.0, 4.6, .4, .25, 'G'); a.ell(6.0, 4.6, .4, .25, 'G')
a.ell(1.4, 6.8, .7, 1.8, 'A'); a.ell(7.6, 6.8, .7, 1.8, 'A'); a.ell(1.3, 6.4, .25, .9, 'B')
a.ell(3.2, 10.1, 1.0, .45, 'E'); a.ell(5.8, 10.1, 1.0, .45, 'E')
I['PENGUIN'] = a
# Frosch: grün, große Augen, rosa Bäckchen
a = Art(11, 8, {'A': '#5ab04a', 'B': '#8ad870', 'C': '#3a8a30', 'D': '#f6f2c8', 'E': '#1a1214', 'F': '#ffffff', 'G': '#ff8bb0'})
a.ell(5.5, 5.4, 4.4, 2.3, 'A'); a.ell(5.5, 6.0, 3.0, 1.4, 'D')
a.ell(3.2, 2.6, 1.5, 1.5, 'A'); a.ell(7.8, 2.6, 1.5, 1.5, 'A')
a.ell(3.2, 2.5, .95, .95, 'F'); a.ell(7.8, 2.5, .95, .95, 'F'); a.ell(3.4, 2.6, .5, .55, 'E'); a.ell(7.6, 2.6, .5, .55, 'E')
a.ell(3.2, 2.2, .18, .18, 'F'); a.ell(7.4, 2.2, .18, .18, 'F')
a.line(4.2, 4.7, 6.8, 4.7, .25, 'C'); a.ell(2.4, 4.6, .55, .3, 'G'); a.ell(8.6, 4.6, .55, .3, 'G')
a.ell(1.6, 7.2, 1.2, .5, 'C'); a.ell(9.4, 7.2, 1.2, .5, 'C'); a.ell(2.6, 1.6, .5, .4, 'B')
I['FROG'] = a
# Goldfisch im Glas: rundes Glas, Wasser, Fisch, Kies, Pflanze
a = Art(11, 10, {'A': '#d8f0ff', 'B': '#8ac8f0', 'C': '#5aa8e0', 'D': '#ffffff', 'E': '#f6862a', 'F': '#ffc070', 'G': '#c8a070', 'H': '#5ab04a', 'J': '#1a1214'})
a.ell(5.5, 5.6, 4.5, 3.9, 'A'); a.rect(2.6, 1.0, 8.4, 2.4, '.')
a.rect(3.0, 1.4, 8.0, 2.4, 'A'); a.ell(5.5, 1.6, 2.6, .5, 'D')
a.clip(lambda x, y: y > 3.4, 'B', 'A'); a.clip(lambda x, y: y > 7.0, 'C', 'B')
a.ell(5.5, 8.7, 3.3, .7, 'G'); a.line(8.0, 8.4, 7.6, 5.6, .4, 'H'); a.line(7.6, 5.6, 8.2, 4.4, .35, 'H')
a.ell(5.0, 5.6, 1.4, .9, 'E'); a.poly([(6.2, 5.6), (7.4, 4.8), (7.4, 6.4)], 'E'); a.ell(4.6, 5.3, .5, .3, 'F'); a.ell(4.2, 5.4, .18, .18, 'J')
a.line(2.0, 4.2, 2.4, 7.4, .3, 'D'); a.ell(4.0, 3.9, .25, .25, 'D'); a.ell(3.6, 3.2, .18, .18, 'D')
I['FISHBOWL'] = a
# Quietscheente: gelb, oranger Schnabel, Glanz
a = Art(10, 8, {'A': '#ffd84a', 'B': '#fff2a0', 'C': '#e8a820', 'D': '#f6862a', 'E': '#1a1214', 'F': '#ffffff'})
a.ell(5.6, 5.6, 3.6, 1.9, 'A'); a.ell(3.6, 3.0, 2.0, 1.9, 'A'); a.poly([(8.4, 4.6), (9.3, 3.4), (9.0, 5.4)], 'A')
a.ell(6.2, 5.0, 2.0, .9, 'C'); a.ell(5.4, 6.8, 2.8, .5, 'C'); a.ell(3.0, 2.2, .9, .6, 'B')
a.poly([(1.6, 3.2), (.6, 3.6), (1.7, 4.1)], 'D'); a.ell(1.4, 3.6, .7, .35, 'D')
a.ell(3.0, 2.8, .32, .36, 'E'); a.ell(2.9, 2.65, .1, .1, 'F')
I['RUBBERDUCK'] = a
