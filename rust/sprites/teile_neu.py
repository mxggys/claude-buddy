#!/usr/bin/env python3
"""Zeichnet ausgewählte Zubehör-Teile neu und schreibt sie in alle Figuren (`quelle/*/figur.json`).

Jedes Teil wird in Figur-Bildpunkten beschrieben (Kommazahlen erlaubt) und für jede Figur in ihrer Feinheit (`pm`:
2 oder 3 Zeichen je Figur-Bildpunkt) gerastert. Den Umriss (`x` oben/links, `X` unten/rechts) und Licht und
Schatten setzt das Programm selbst. Aufruf aus `rust/`:

    python3 sprites/teile_neu.py            # alle Teile neu schreiben
    python3 sprites/teile_neu.py VAPE BONG  # nur diese

Besondere Zeichen behalten ihre Bedeutung im Programm: `7`/`6` Glut, `+`/`-` Glut am Joint, `b` Leuchte der Vape,
`R` Kopf der Bong (glüht beim Ziehen), bei der Capybara `F` Auge, `G` Lichtpunkt, `B` Farbe für geschlossene Augen.
"""

import glob
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
# Zeichen, die das Programm oder die Gold-Fassung besonders behandeln, nicht automatisch vergeben
RESERVED = set("xX.bdR+-0123456789 ")
AUTO = [c for c in "ABCDEFGHIJKLMNOPQSTUVWYZacefghijklmnopqrstuvwyz" if c not in RESERVED]


class G:
    """Zeichenfläche: w × h Figur-Bildpunkte, s Zeichen je Bildpunkt"""

    def __init__(self, w, h, s):
        self.w, self.h, self.s = w, h, s
        self.W, self.H = int(round(w * s)), int(round(h * s))
        self.g = [["." for _ in range(self.W)] for _ in range(self.H)]
        self.pal = {}  # Zeichen -> Farbe
        self.by_color = {}

    # Farbe "#rrggbb" (eigenes Zeichen), "F:#rrggbb" (festes Zeichen) oder "@7" (Zeichen aus der Zubehör-Tabelle)
    def ch(self, c):
        if c.startswith("@"):
            return c[1]
        if ":" in c:
            k, v = c.split(":")
            self.pal[k] = v
            return k
        if c not in self.by_color:
            used = set(self.pal)
            k = next(a for a in AUTO if a not in used)
            self.pal[k] = c
            self.by_color[c] = k
        return self.by_color[c]

    def each(self, inside, c, bbox=None):
        k = self.ch(c)
        s = self.s
        x0, y0, x1, y1 = bbox or (0, 0, self.w, self.h)
        for j in range(max(0, int(y0 * s) - 1), min(self.H, int(math.ceil(y1 * s)) + 1)):
            for i in range(max(0, int(x0 * s) - 1), min(self.W, int(math.ceil(x1 * s)) + 1)):
                if inside((i + 0.5) / s, (j + 0.5) / s):
                    self.g[j][i] = k

    def rect(self, x0, y0, x1, y1, c):
        self.each(lambda x, y: x0 <= x < x1 and y0 <= y < y1, c, (x0, y0, x1, y1))

    def rrect(self, x0, y0, x1, y1, r, c):
        def inside(x, y):
            if not (x0 <= x < x1 and y0 <= y < y1):
                return False
            dx = max(x0 + r - x, 0, x - (x1 - r))
            dy = max(y0 + r - y, 0, y - (y1 - r))
            return dx * dx + dy * dy <= r * r

        self.each(inside, c, (x0, y0, x1, y1))

    def ellipse(self, cx, cy, rx, ry, c):
        self.each(lambda x, y: ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1.0, c, (cx - rx, cy - ry, cx + rx, cy + ry))

    def poly(self, pts, c):
        def inside(x, y):
            n, ok = len(pts), False
            for a in range(n):
                (xa, ya), (xb, yb) = pts[a], pts[(a + 1) % n]
                if (ya > y) != (yb > y) and x < (xb - xa) * (y - ya) / (yb - ya) + xa:
                    ok = not ok
            return ok

        xs, ys = [p[0] for p in pts], [p[1] for p in pts]
        self.each(inside, c, (min(xs), min(ys), max(xs), max(ys)))

    def line(self, x0, y0, x1, y1, wd, c):
        def inside(x, y):
            dx, dy = x1 - x0, y1 - y0
            L = dx * dx + dy * dy
            t = 0 if L == 0 else max(0, min(1, ((x - x0) * dx + (y - y0) * dy) / L))
            px, py = x0 + t * dx, y0 + t * dy
            return (x - px) ** 2 + (y - py) ** 2 <= (wd / 2) ** 2

        self.each(inside, c, (min(x0, x1) - wd, min(y0, y1) - wd, max(x0, x1) + wd, max(y0, y1) + wd))

    def dot(self, i, j, c):
        """einzelnes feines Zeichen (i, j in Zeichen, nicht Bildpunkten)"""
        if 0 <= j < self.H and 0 <= i < self.W:
            self.g[j][i] = self.ch(c)

    def rows(self, outline=True):
        g = self.g
        W, H = self.W, self.H
        solid = lambda i, j: 0 <= i < W and 0 <= j < H and g[j][i] not in ".xX"
        out = [row[:] for row in g]
        if outline:
            for j in range(H):
                for i in range(W):
                    if g[j][i] != ".":
                        continue
                    if solid(i, j - 1) or solid(i - 1, j):
                        out[j][i] = "X"
                    elif solid(i, j + 1) or solid(i + 1, j):
                        out[j][i] = "x"
        return ["".join(r) for r in out]


# ---------------------------------------------------------------- Teile

METAL = ["#eef1f4", "#c9ced6", "#9aa3ad", "#6a7480"]


def vape(neon):
    def draw(g):
        # Mundstück: schmal, leicht konisch, dunkel
        g.poly([(0.3, 1.9), (3.6, 1.2), (3.6, 4.8), (0.3, 4.1)], "#2a2a33" if not neon else "#3a3550")
        g.rect(0.3, 2.3, 3.4, 2.8, "#55556a" if not neon else "#6a6290")
        g.rect(0.3, 2.9, 0.9, 3.1, "#121218")
        # Gehäuse: abgerundet
        body = "#c9ced6" if not neon else "#1c1a26"
        g.rrect(3.2, 0.5, 17.6, 5.5, 1.4, body)
        if neon:
            # Neonstreifen schräg
            for k, col in ((0, "#ff3fa4"), (3.2, "#38e8ff"), (6.4, "#ff3fa4")):
                g.poly([(6.0 + k, 0.5), (7.0 + k, 0.5), (5.2 + k, 5.5), (4.2 + k, 5.5)], col)
            g.rrect(3.2, 0.5, 17.6, 1.1, 0.5, "#4a4466")
        else:
            g.rrect(3.4, 0.7, 17.4, 1.3, 0.4, "#eef1f4")
            g.rect(3.4, 4.4, 17.4, 5.3, "#8a94a0")
        # Sichtfenster mit Liquid
        win, liq = ("#bfe9f8", "#3aa8e0") if not neon else ("#3a3550", "#c45cff")
        g.rrect(9.4, 1.9, 14.2, 3.9, 0.6, win)
        g.rect(9.6, 2.9, 14.0, 3.8, liq)
        g.rect(9.8, 2.1, 11.0, 2.5, "#ffffff")
        # Leuchte
        g.rrect(15.3, 2.4, 16.5, 3.5, 0.3, "@b")
    return 18, 6, draw


def joint(gold):
    """großer Kegel-Joint schräg nach unten, Filter am Mund, Glut am Ende"""
    def draw(g):
        a = math.radians(32)
        ux, uy = math.cos(a), math.sin(a)
        nx, ny = -uy, ux
        x0, y0 = 1.0, 1.4
        L = 14.2

        def P(t, o):
            return (x0 + ux * t + nx * o, y0 + uy * t + ny * o)

        paper = "#fbf6ea" if not gold else "#f2cf63"
        seam = "#ddd2b8" if not gold else "#c9962e"
        tip = "#e8d0a0" if not gold else "#fff1b0"
        # Papier (Kegel)
        g.poly([P(2.4, -0.95), P(L - 1.6, -2.15), P(L - 1.6, 2.15), P(2.4, 0.95)], paper)
        # Drehung: schräge Nähte
        for t in (4.6, 7.0, 9.4, 11.6):
            w = 0.95 + (t - 2.4) / (L - 4.0) * 1.2
            g.line(*P(t, -w * 0.9), *P(t + 1.2, w * 0.9), 0.32, seam)
        # Filter (Pappe)
        g.poly([P(0, -1.0), P(2.6, -1.0), P(2.6, 1.0), P(0, 1.0)], tip)
        g.line(*P(0.7, -0.9), *P(0.7, 0.9), 0.3, "#b8985e" if not gold else "#d9a830")
        g.line(*P(1.6, -0.9), *P(1.6, 0.9), 0.3, "#b8985e" if not gold else "#d9a830")
        # gedrehtes Ende mit Glut
        g.poly([P(L - 1.7, -2.2), P(L, -1.6), P(L + 0.4, 0), P(L, 1.6), P(L - 1.7, 2.2)], "@-")
        g.ellipse(*P(L - 0.4, 0.0), 1.15, 1.15, "@+")
        g.line(*P(L - 2.0, -2.15), *P(L - 2.0, 2.15), 0.45, "#8a8580")
        if gold:
            for t, o in ((5.5, -0.4), (8.6, 0.6), (11.0, -0.7)):
                cx, cy = P(t, o)
                g.rect(cx - 0.25, cy - 0.25, cx + 0.25, cy + 0.25, "#fffbe8")
    return 14, 11, draw


def crown_gold():
    def draw(g):
        gold, dark, light = "#f2c440", "#b8862b", "#fff1a8"
        # Samt innen
        g.poly([(1.6, 3.2), (9.4, 3.2), (9.4, 4.6), (1.6, 4.6)], "#a3202b")
        # fünf Zacken mit Perlen
        tips = [(1.0, 1.6), (3.0, 0.9), (5.5, 0.4), (8.0, 0.9), (10.0, 1.6)]
        for k, (tx, ty) in enumerate(tips):
            g.poly([(tx - 1.05, 4.6), (tx, ty + 0.9), (tx + 1.05, 4.6)], gold)
            g.ellipse(tx, ty + 0.45, 0.5, 0.5, "#fffaf0")
        g.poly([(5.5, 0.0), (6.0, 0.6), (5.5, 1.2), (5.0, 0.6)], "#d8323c")
        # Band
        g.rrect(0.2, 4.4, 10.8, 7.0, 0.5, gold)
        g.rect(0.4, 4.5, 10.6, 5.0, light)
        g.rect(0.4, 6.4, 10.6, 6.9, dark)
        for k, col in enumerate(["#d8323c", "#2f6fbd", "#4caf50", "#2f6fbd", "#d8323c"]):
            cx = 1.6 + k * 1.95
            g.ellipse(cx, 5.7, 0.62 if k != 2 else 0.8, 0.55 if k != 2 else 0.68, col)
            g.rect(cx - 0.3, 5.3, cx, 5.55, "#ffffff")
    return 11, 7, draw


def crown_simple():
    def draw(g):
        gold, dark, light = "#f2c440", "#b8862b", "#fff1a8"
        g.poly([(0.4, 5.4), (0.4, 1.2), (3.0, 3.4), (5.5, 0.4), (8.0, 3.4), (10.6, 1.2), (10.6, 5.4)], gold)
        g.poly([(5.5, 1.3), (6.2, 3.0), (4.8, 3.0)], light)
        g.rect(0.4, 4.2, 10.6, 6.6, gold)
        g.rect(0.6, 4.3, 10.4, 4.75, light)
        g.rect(0.6, 6.1, 10.4, 6.55, dark)
        g.ellipse(5.5, 5.35, 0.75, 0.6, "#d8323c")
        g.rect(5.1, 5.0, 5.45, 5.25, "#ffffff")
        for cx in (0.4, 5.5, 10.6):
            g.ellipse(cx, 1.1 if cx != 5.5 else 0.45, 0.55, 0.55, light)
    return 11, 7, draw


def crown_joint():
    def draw(g):
        gold, dark, light = "#f2c440", "#b8862b", "#fff1a8"
        # drei schlanke Joints, aufrecht im Kronenreif, oben glühend
        for cx, top, tilt in ((2.6, 1.6, -0.6), (6.5, 0.4, 0.0), (10.4, 1.6, 0.6)):
            t = cx + tilt
            g.poly([(cx - 0.6, 5.2), (t - 0.95, top + 1.0), (t + 0.95, top + 1.0), (cx + 0.6, 5.2)], "#fbf6ea")
            g.line(cx - 0.2, 4.6, t + 0.35, top + 2.0, 0.26, "#d6ccb0")
            g.rect(t - 0.95, top + 0.55, t + 0.95, top + 1.05, "#8a8580")
            g.rrect(t - 0.85, top - 0.2, t + 0.85, top + 0.65, 0.3, "@-")
            g.rect(t - 0.45, top - 0.05, t + 0.45, top + 0.45, "@+")
        g.rrect(0.3, 4.6, 12.7, 7.4, 0.5, gold)
        g.rect(0.5, 4.7, 12.5, 5.15, light)
        g.rect(0.5, 6.8, 12.5, 7.3, dark)
        for k in range(4):
            cx = 2.0 + k * 3.0
            g.poly([(cx, 5.4), (cx + 0.7, 6.0), (cx, 6.6), (cx - 0.7, 6.0)], "#4caf50")
            g.rect(cx - 0.2, 5.55, cx + 0.05, 5.8, "#d6ffd0")
    return 13, 8, draw


def capy():
    def draw(g):
        dark, mid, base, light, belly = "#5a3a22", "#8a5a34", "#a8703f", "#c48a52", "#b98250"
        # Körper (Fass), Kopf links
        g.rrect(4.0, 3.2, 14.4, 10.0, 3.0, base)
        g.rrect(4.6, 7.4, 13.8, 10.0, 1.6, mid)
        # Beine
        for lx in (5.0, 7.3, 10.8, 12.6):
            g.rrect(lx, 8.6, lx + 1.3, 11.0, 0.4, mid)
            g.rect(lx, 10.4, lx + 1.3, 11.0, dark)
        # Kopf: kastig mit großer Schnauze
        g.rrect(0.2, 2.2, 7.0, 7.6, 1.6, base)
        g.rrect(0.0, 3.8, 3.2, 7.4, 1.0, light)
        g.rect(0.5, 4.6, 1.0, 5.2, "#2a1a10")  # Nasenloch
        g.line(0.4, 6.4, 2.4, 6.4, 0.3, dark)  # Maul
        # Ohr
        g.ellipse(5.6, 2.3, 0.8, 0.7, mid)
        g.ellipse(5.6, 2.4, 0.4, 0.35, dark)
        # Auge
        g.rect(3.4, 3.6, 4.4, 4.6, "F:#1a0f0a")
        g.rect(3.9, 3.6, 4.4, 4.0, "G:#ffffff")
        g.pal["B"] = mid
        # Fell-Striche
        for x, y in ((8.5, 4.6), (11.2, 5.0), (9.8, 6.4), (12.6, 6.6)):
            g.line(x, y, x + 0.8, y + 0.4, 0.28, light)
    return 15, 11, draw


def ashtray():
    def draw(g):
        g.ellipse(6.0, 3.6, 5.9, 1.9, "#3a3d44")      # Fuß/Schatten
        g.ellipse(6.0, 2.6, 5.9, 2.0, "#9fb7c2")      # Glas außen
        g.ellipse(6.0, 2.3, 5.2, 1.5, "#d6e7ee")      # Rand oben
        g.ellipse(6.0, 2.5, 4.2, 1.05, "#6b6b70")     # Mulde
        g.ellipse(6.0, 2.75, 3.4, 0.7, "#8e8e94")     # Asche
        for x in (1.4, 10.6):                          # Ablagen
            g.rect(x - 0.45, 1.6, x + 0.45, 2.6, "#7d9aa6")
        g.rect(6.0 - 0.45, 0.7, 6.0 + 0.45, 1.3, "#7d9aa6")
        g.rect(2.2, 1.2, 3.6, 1.5, "#ffffff")
    return 12, 5, draw


def shisha():
    def draw(g):
        glass, water, deep = "#7ac8f0", "#3a8ad0", "#2a5a9a"
        brass, brassd, brassl = "#f2c14e", "#c98a22", "#ffe08a"
        # Glasbauch: rund mit Hals
        g.ellipse(5.5, 13.8, 4.4, 3.2, glass)
        g.rect(4.2, 9.8, 6.8, 11.4, glass)
        g.ellipse(5.5, 14.6, 4.2, 2.4, water)
        g.ellipse(5.5, 15.7, 3.2, 1.2, deep)
        g.rect(2.4, 12.6, 3.0, 14.4, "#e6f7ff")
        g.rect(3.2, 11.9, 3.7, 12.4, "#e6f7ff")
        g.ellipse(5.5, 9.9, 1.6, 0.55, brassd)
        # Rohr bis ins Wasser
        g.rect(5.1, 4.6, 5.9, 15.2, brass)
        g.rect(5.1, 4.6, 5.4, 15.2, brassl)
        g.rrect(4.5, 7.4, 6.5, 8.2, 0.3, brassd)
        g.ellipse(5.5, 6.2, 1.1, 0.7, brass)
        # Teller (flach, breit)
        g.ellipse(5.5, 4.75, 3.9, 0.7, brassd)
        g.ellipse(5.5, 4.55, 3.5, 0.45, brassl)
        # Kopf (Ton), Folie, Kohlen
        g.poly([(3.8, 1.9), (7.2, 1.9), (6.5, 4.3), (4.5, 4.3)], "#9a4a2c")
        g.rect(4.2, 3.0, 6.8, 3.35, "#c46a40")
        g.ellipse(5.5, 1.9, 2.0, 0.5, "#c8d0d8")
        g.rrect(3.9, 0.4, 5.4, 1.7, 0.35, "@6")
        g.rrect(5.6, 0.4, 7.1, 1.7, 0.35, "@6")
        g.rect(4.3, 0.7, 5.0, 1.2, "@7")
        g.rect(6.0, 0.8, 6.7, 1.3, "@7")
        # Anschluss für den Schlauch
        g.rect(5.9, 5.7, 8.5, 6.3, brass)
        g.ellipse(8.5, 6.0, 0.45, 0.55, brassd)
    return 11, 17, draw


def bong():
    def draw(g):
        glass, glass2, shine = "#cfeaf6", "#a6d4e6", "#ffffff"
        water, water2 = "#5ab04a", "#3a8a30"
        # Rohr mit Mundstück-Lippe
        g.rrect(2.8, 0.2, 6.2, 1.1, 0.4, glass2)
        g.rect(3.1, 0.8, 5.9, 9.6, glass)
        g.rect(3.1, 4.2, 5.9, 4.7, glass2)  # Eiskerben
        g.rect(3.1, 5.2, 5.9, 5.6, glass2)
        g.rect(3.5, 1.2, 3.95, 9.0, shine)
        # Kolben
        g.poly([(3.1, 9.0), (5.9, 9.0), (8.8, 13.2), (0.2, 13.2)], glass)
        g.rrect(0.2, 12.4, 8.8, 14.0, 0.6, glass)
        g.poly([(2.0, 11.2), (7.0, 11.2), (8.6, 13.6), (0.4, 13.6)], water)
        g.rrect(0.4, 12.8, 8.6, 13.8, 0.5, water2)
        g.rect(1.6, 11.4, 2.1, 12.8, "#bff0b0")
        # Kopf seitlich
        g.line(6.0, 11.0, 7.9, 8.4, 0.75, "#8fb9c9")
        g.poly([(6.9, 7.2), (9.0, 7.2), (8.6, 8.6), (7.3, 8.6)], glass2)
        g.rect(7.2, 7.0, 8.7, 7.6, "@R")
        g.rect(7.5, 7.0, 8.2, 7.3, "@6")
    return 9, 14, draw


def can(w, h, top, body, band, art, ring="#c8d0d8"):
    """stehende Dose: Deckel mit Lasche, Körper mit Etikett, Boden"""
    def draw(g):
        g.rrect(0.2, 0.9, w - 0.2, h - 0.2, 1.2, body)
        # Deckel
        g.ellipse(w / 2, 1.1, w / 2 - 0.4, 0.95, ring)
        g.ellipse(w / 2, 1.2, w / 2 - 1.2, 0.55, "#e6ebf0")
        g.rrect(w / 2 - 1.2, 0.8, w / 2 + 0.6, 1.4, 0.3, "#9aa3ad")
        g.rect(0.3, 1.9, w - 0.3, 2.4, "#9aa3ad")
        if band:
            g.rect(0.3, 2.4, w - 0.3, 2.4 + band[1], band[0])
        # Boden
        g.rect(0.3, h - 1.4, w - 0.3, h - 0.9, "#9aa3ad")
        g.rrect(0.6, h - 0.9, w - 0.6, h - 0.2, 0.4, ring)
        art(g)
        # Glanzstreifen
        g.rect(1.2, 2.6, 1.7, h - 1.8, "#ffffff")
    return w, h, draw


def bolt(g, cx, cy, s, col, glow=None):
    pts = [(0.4, -1.0), (-0.5, 0.15), (0.05, 0.15), (-0.4, 1.0), (0.55, -0.2), (0.0, -0.2), (0.4, -1.0)]
    pts = [(cx + x * s, cy + y * s * 1.6) for x, y in pts]
    if glow:
        g.poly([(x + 0.25, y + 0.25) for x, y in pts], glow)
    g.poly(pts, col)


def fruit(g, cx, cy, r, col, dark, leaf, cut=False):
    g.ellipse(cx, cy, r, r, col)
    if cut:
        g.ellipse(cx, cy, r * 0.72, r * 0.72, "#e8f8c0")
        for k in range(6):
            a = k * math.pi / 3
            g.line(cx, cy, cx + math.cos(a) * r * 0.7, cy + math.sin(a) * r * 0.7, 0.3, col)
    else:
        g.ellipse(cx + r * 0.3, cy + r * 0.3, r * 0.55, r * 0.55, dark)
        g.ellipse(cx, cy, r * 0.8, r * 0.8, col)
        g.rect(cx - r * 0.5, cy - r * 0.5, cx - r * 0.2, cy - r * 0.2, "#ffffff")
    g.poly([(cx, cy - r), (cx + r * 0.9, cy - r * 1.6), (cx + r * 0.3, cy - r * 0.85)], leaf)


def text_lines(g, x0, y, w, col, n=3):
    for k in range(n):
        g.rect(x0, y + k * 1.1, x0 + w * (1.0 - 0.18 * k), y + k * 1.1 + 0.45, col)


def orange_can():
    def art(g):
        fruit(g, 7.0, 12.0, 3.4, "#f08a24", "#c45f16", "#4f8a3a")
        text_lines(g, 3.0, 19.0, 8.0, "#e06a10")
        g.rect(3.0, 23.6, 11.0, 24.2, "#f2c6a0")
    return can(14, 30, None, "#fbfaf6", ("#f08a24", 4.0), art)


def lime_can():
    def art(g):
        fruit(g, 7.0, 12.0, 3.4, "#8fd14f", "#5a9a2a", "#3a7a2a", cut=True)
        text_lines(g, 3.0, 19.0, 8.0, "#5aa02c")
        g.rect(3.0, 23.6, 11.0, 24.2, "#cfeab0")
    return can(14, 30, None, "#fbfaf6", ("#7fc843", 4.0), art)


def black_can():
    def art(g):
        bolt(g, 7.0, 11.0, 5.0, "#9dff3a", "#2f6a10")
        g.rect(2.6, 17.6, 11.4, 18.2, "#9dff3a")
        text_lines(g, 3.0, 19.4, 8.0, "#6a7480", 2)
        g.rect(0.3, 22.4, 13.7, 23.0, "#2a2a33")
    return can(14, 26, None, "#17161c", ("#2a2a33", 1.0), art)


def energy_can():
    def art(g):
        bolt(g, 3.6, 6.0, 2.6, "#ffd04a", "#b8862b")
        g.rect(0.3, 2.4, 6.7, 3.0, "#d8323c")
    return can(7, 10, None, "#2f6fbd", None, art)


def snus(opened):
    """flache runde Dose, schräg von oben"""
    def draw(g):
        side, sided, lid, lidl = "#2b3f80", "#1d2a55", "#3d5aa8", "#6a88d8"
        g.ellipse(5.0, 6.2, 4.8, 1.6, sided)
        g.rect(0.2, 4.4, 9.8, 6.2, side)
        g.rect(0.2, 5.0, 9.8, 5.4, "#c8d0d8")
        if opened:
            g.ellipse(5.0, 1.9, 4.6, 1.5, lid)          # Deckel hinten aufgestellt
            g.ellipse(5.0, 1.8, 3.4, 0.9, lidl)
            g.ellipse(5.0, 4.4, 4.8, 1.6, "#13183a")    # offen: innen dunkel
            for px, py in ((2.9, 4.0), (5.0, 3.7), (7.1, 4.0), (4.0, 5.0), (6.1, 5.0)):
                g.rrect(px - 0.95, py - 0.5, px + 0.95, py + 0.5, 0.4, "#f2efe6")
                g.rect(px - 0.6, py + 0.1, px + 0.6, py + 0.5, "#d6d0c0")
        else:
            g.ellipse(5.0, 4.4, 4.8, 1.6, lid)
            g.ellipse(5.0, 4.3, 3.7, 1.1, lidl)
            g.ellipse(5.0, 4.3, 2.0, 0.6, "#e4eef4")
            g.rect(4.2, 4.15, 5.8, 4.45, "#3d5aa8")
    return 10, 8, draw


def cigpack(opened):
    def draw(g):
        white, red, redd, gold = "#f6f5f0", "#d8323c", "#a3202b", "#e2b84a"
        g.rect(0.3, 1.8, 7.7, 9.0, white)
        g.poly([(0.3, 4.8), (4.0, 7.0), (7.7, 4.8), (7.7, 9.0), (0.3, 9.0)], red)
        g.poly([(0.3, 5.8), (4.0, 8.0), (7.7, 5.8), (7.7, 6.3), (4.0, 8.5), (0.3, 6.3)], redd)
        g.ellipse(4.0, 4.0, 1.1, 0.9, gold)
        g.ellipse(4.0, 4.0, 0.55, 0.45, red)
        if opened:
            # Klappe nach hinten, Filter und Folie sichtbar
            g.rect(0.3, 0.0, 7.7, 1.0, "#e8e6de")
            g.rect(0.3, 1.0, 7.7, 2.2, "#c8c8c8")
            for k in range(4):
                g.rrect(0.9 + k * 1.6, 0.6, 2.2 + k * 1.6, 2.4, 0.3, "#e8a066")
                g.rect(1.2 + k * 1.6, 0.9, 1.6 + k * 1.6, 1.3, "#f6d0a8")
            g.rect(0.3, 2.2, 7.7, 2.6, gold)
        else:
            g.rect(0.3, 0.8, 7.7, 2.4, white)
            g.rect(0.3, 2.2, 7.7, 2.6, gold)
            g.poly([(0.3, 0.8), (7.7, 0.8), (7.7, 1.6), (4.0, 2.1), (0.3, 1.6)], red)
    return 8, 9, draw


ITEMS = {
    "VAPE": lambda: vape(False),
    "NEONVAPE": lambda: vape(True),
    "JOINTXXL": lambda: joint(False),
    "GOLDJOINT": lambda: joint(True),
    "GOLDCROWN": crown_gold,
    "SIMPLECROWN": crown_simple,
    "JOINTCROWN": crown_joint,
    "CAPY": capy,
    "ASHTRAY": ashtray,
    "SHISHA": shisha,
    "BONG": bong,
    "ORANGECAN": orange_can,
    "LIMECAN": lime_can,
    "BLACKCAN": black_can,
    "ENERGYCAN": energy_can,
    "SNUSCAN": lambda: snus(False),
    "SNUSCAN_OPEN": lambda: snus(True),
    "CIGPACK": lambda: cigpack(False),
    "CIGPACK_OPEN": lambda: cigpack(True),
}


def render(name, s):
    w, h, draw = ITEMS[name]()
    g = G(w, h, s)
    draw(g)
    # ein Zeichen Rand ringsum, dann Umriss
    raw = [["."] * (g.W + 2)] + [["."] + r + ["."] for r in g.g] + [["."] * (g.W + 2)]
    g.g, g.W, g.H = raw, g.W + 2, g.H + 2
    return g.rows(), dict(sorted(g.pal.items()))


def main():
    names = sys.argv[1:] or list(ITEMS)
    for f in sorted(glob.glob(os.path.join(HERE, "quelle", "*", "figur.json"))):
        raw = open(f, encoding="utf-8").read()
        d = json.loads(raw)
        s = d["pm"]
        for n in names:
            rows, pal = render(n, s)
            d["props"][n] = {"rows": rows, "pal": pal}
        d["props"] = dict(sorted(d["props"].items()))
        hires = d["flags"].setdefault("hires", [])
        for n in names:
            if n not in hires:
                hires.append(n)
        indent = 1 if raw.startswith('{\n "') else 2
        open(f, "w", encoding="utf-8").write(json.dumps(d, ensure_ascii=False, indent=indent) + ("\n" if raw.endswith("\n") else ""))
    # Sorten mit eigener „hires“-Liste
    for f in sorted(glob.glob(os.path.join(HERE, "quelle", "*", "*.json"))):
        if f.endswith("figur.json"):
            continue
        raw = open(f, encoding="utf-8").read()
        d = json.loads(raw)
        hires = d.get("flags", {}).get("hires")
        if hires is None:
            continue
        changed = False
        for n in names:
            if n not in hires:
                hires.append(n)
                changed = True
        if changed:
            indent = 1 if raw.startswith('{\n "') else 2
            open(f, "w", encoding="utf-8").write(json.dumps(d, ensure_ascii=False, indent=indent) + ("\n" if raw.endswith("\n") else ""))
    print("neu:", ", ".join(names))


if __name__ == "__main__":
    main()
