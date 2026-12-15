# Hochauflösende Zubehör-Teile aus Formen (Einheiten = Zubehör-Pixel), gerastert in Faktor s
import json, math, sys
SS = 4  # Unterabtastung je Bildpunkt
class Art:
    def __init__(s, w, h, pal): s.w, s.h, s.pal, s.ops = w, h, pal, []
    def ell(s, cx, cy, rx, ry, c): s.ops.append(lambda x, y: ((x-cx)/rx)**2 + ((y-cy)/ry)**2 <= 1 and c)
    def rect(s, x0, y0, x1, y1, c): s.ops.append(lambda x, y: x0 <= x <= x1 and y0 <= y <= y1 and c)
    def poly(s, pts, c):
        def f(x, y):
            inside = False; n = len(pts)
            for i in range(n):
                (ax, ay), (bx, by) = pts[i], pts[(i+1) % n]
                if (ay > y) != (by > y) and x < (bx-ax)*(y-ay)/(by-ay)+ax: inside = not inside
            return inside and c
        s.ops.append(f)
    def line(s, x0, y0, x1, y1, wd, c):
        def f(x, y):
            dx, dy = x1-x0, y1-y0; L = dx*dx+dy*dy or 1
            t = max(0, min(1, ((x-x0)*dx+(y-y0)*dy)/L)); px, py = x0+t*dx, y0+t*dy
            return (x-px)**2+(y-py)**2 <= (wd/2)**2 and c
        s.ops.append(f)
    def clip(s, fn, c, mask):  # Farbe c nur dort, wo bereits mask-Farben liegen (fn = Bereich)
        s.ops.append(('clip', fn, c, mask))
    def render(s, k):
        W, H = round(s.w*k), round(s.h*k)
        g = [['.']*W for _ in range(H)]
        for py in range(H):
            for px in range(W):
                votes = {}
                for sy in range(SS):
                    for sx in range(SS):
                        x = (px + (sx+.5)/SS)/k; y = (py + (sy+.5)/SS)/k
                        col = '.'
                        for op in s.ops:
                            if isinstance(op, tuple):
                                _, fn, c, mask = op
                                if col in mask and fn(x, y): col = c
                            else:
                                r = op(x, y)
                                if r: col = r
                        votes[col] = votes.get(col, 0) + 1
                best = max(votes.items(), key=lambda kv: kv[1])
                # Rand: erst ab knapp der Hälfte gefüllt
                filled = sum(v for c, v in votes.items() if c != '.')
                g[py][px] = '.' if filled < SS*SS*0.45 else max(((c, v) for c, v in votes.items() if c != '.'), key=lambda kv: kv[1])[0]
        t = 1 if k < 3 else 2
        return reoutline([''.join(r) for r in g], t)
def reoutline(rows, t):
    g = [list(r) for r in rows]; H, W = len(g), len(g[0])
    src = [r[:] for r in g]
    for y in range(H):
        for x in range(W):
            if src[y][x] != '.': continue
            for d in range(1, t+1):
                hit = None
                for dx, dy in ((0, d), (d, 0), (0, -d), (-d, 0)):
                    X, Y = x+dx, y+dy
                    if 0 <= X < W and 0 <= Y < H and src[Y][X] not in '.xX':
                        hit = hit or (dx, dy)
                if hit: g[y][x] = 'x' if (hit[0] > 0 or hit[1] > 0) else 'X'; break
    return [''.join(r) for r in g]
