import sys; sys.path.insert(0, '.')
from gen import Art
I = {}
# Zigarette in 9 Längen (wird beim Rauchen kürzer): Filter, Papier, Asche, Glut – Glut-Zeichen wie bisher
for n in range(1, 10):
    L = n + 9; h = 3 + (L - 1) // 7
    a = Art(L + 2, h + 2, {'A': '#fbfaf6', 'B': '#dcd8cc', 'C': '#e89a40', 'D': '#b86a20', 'E': '#ffd9a0'})
    yc = lambda x: 2.5 + (x - 1) / 7
    def seg(x0, x1, c, t0=-1.45, t1=1.45):
        a.poly([(x0, yc(x0) + t0), (x1, yc(x1) + t0), (x1, yc(x1) + t1), (x0, yc(x0) + t1)], c)
    seg(1, 6, 'C'); seg(1, 6, 'D', .5, 1.45); seg(1, 6, 'E', -1.45, -.95)
    for x in (2.0, 3.6, 5.0): a.ell(x, yc(x) - .1, .3, .25, 'D')
    seg(5.7, 6.0, 'E')
    seg(6, 6 + n, 'A'); seg(6, 6 + n, 'B', .6, 1.45)
    seg(6 + n, 7 + n, '5'); seg(6 + n, 7 + n, '4', -1.45, -.5)
    seg(7 + n, 8 + n, '7'); seg(7 + n, 8 + n, '6', .8, 1.45)
    x0 = 8 + n; a.poly([(x0, yc(x0) - 1.3), (x0 + 1.4, yc(x0 + 1.4) - .5), (x0 + 1.6, yc(x0 + 1.6) + .3), (x0 + 1.0, yc(x0 + 1.0) + 1.3), (x0, yc(x0) + 1.3)], '6')
    a.ell(x0 + .6, yc(x0 + .6), .45, .45, '5')
    I['CIG%d' % n] = a
# Joint-Krone: drei Joints, unten von einem Goldband gehalten
a = Art(13, 7, {'A': '#fbf6ea', 'B': '#d8cfb8', 'C': '#e8d0a0', 'D': '#f2c14e', 'E': '#fff0a0', 'F': '#c98a22'})
for cx in (2.6, 6.5, 10.4):
    a.poly([(cx - .7, 5.6), (cx + .7, 5.6), (cx + 1.15, 1.6), (cx - 1.15, 1.6)], 'A')
    a.poly([(cx + .2, 5.6), (cx + .7, 5.6), (cx + 1.15, 1.6), (cx + .4, 1.6)], 'B')
    a.ell(cx, 1.4, 1.15, .75, '-'); a.ell(cx - .15, 1.25, .65, .4, '+')
a.rect(.9, 4.2, 12.1, 6.2, 'D'); a.rect(.9, 4.2, 12.1, 4.6, 'E'); a.rect(.9, 5.8, 12.1, 6.2, 'F')
for cx in (4.5, 8.5): a.ell(cx, 5.2, .45, .45, 'C')
I['JOINTCROWN'] = a
# Grillz: vier Goldzähne mit Fugen (Funkeln tauscht weiter i und I)
a = Art(4, 1, {'C': '#a8741a'})
a.rect(0, 0, 4, 1, 'C')
for x in range(4): a.rect(x + .12, 0, x + .88, .85, 'i'); a.rect(x + .2, 0, x + .5, .35, 'I')
I['GRILLZ'] = a
# Schal: gestrickt, Streifen im 4er-Takt (passt sich der Körperbreite an), Ende mit Fransen
a = Art(12, 9, {'A': '#d62f3a', 'B': '#f2e6d8', 'C': '#a01e2a', 'D': '#cbbca8'})
a.rect(1, 1, 11, 4, 'A')
for i in range(3): a.rect(1 + 4 * i + 1, 1, 1 + 4 * i + 3, 4, 'B')
a.clip(lambda x, y: y > 3.3, 'C', 'A'); a.clip(lambda x, y: y > 3.3, 'D', 'B')
a.rect(7.6, 3.6, 10.4, 7.6, 'A')
a.rect(7.6, 4.8, 10.4, 5.6, 'B'); a.rect(7.6, 6.4, 10.4, 7.2, 'B'); a.rect(9.8, 3.6, 10.4, 7.6, 'C')
for x in (8.0, 8.8, 9.6): a.rect(x, 7.6, x + .4, 8.2, 'A')
I['SCARF'] = a
if __name__ == '__main__':
    import json
    json.dump({k: {'pal': v.pal, '2': v.render(2), '3': v.render(3)} for k, v in I.items()}, open(sys.argv[1], 'w'))
