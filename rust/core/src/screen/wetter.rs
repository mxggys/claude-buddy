//! Wetter-Spiel zeichnen: Feld um die Figur (nur Rahmen, kein Hintergrund), Mischpult-Regler, Schnee am Boden, Pfütze,
//! Regenbogen, Blitz und Windstriche.

use super::{Screen, hsl, js_round};
use crate::pet::Pet;
use crate::pet::wetterspiel::WetterLayout;

const ICONS: [[&str; 7]; 4] = [
    ["...w...", ".w.w.w.", "..www..", "wwwwwww", "..www..", ".w.w.w.", "...w..."],
    ["...b...", "..bbb..", ".bbbbb.", ".bbbbb.", "bbbbbbb", ".bbbbb.", "..bbb.."],
    ["wwwwww.", "......w", "wwwww..", ".......", "wwwwwww", "......w", "wwwww.."],
    ["...y...", ".y...y.", "..yyy..", "y.yyy.y", "..yyy..", ".y...y.", "...y..."],
];
const COLORS: [[u8; 3]; 4] = [[214, 236, 255], [74, 163, 240], [150, 220, 205], [255, 208, 74]];

impl Screen {
    /// abgerundetes Rechteck in DIP, weiche Kanten
    fn rrect(&mut self, b: (f64, f64, f64, f64), r: f64, rgb: [u8; 3], a: f64) {
        let (x0, y0, x1, y1) = b;
        let (px0, py0) = self.px(x0, y0);
        let (px1, py1) = self.px(x1, y1);
        let pr = r * self.dpr;
        for y in py0.floor() as i32..py1.ceil() as i32 {
            for x in px0.floor() as i32..px1.ceil() as i32 {
                let mut n = 0;
                for s in 0..4 {
                    let (sx, sy) = (x as f64 + 0.25 + (s % 2) as f64 * 0.5, y as f64 + 0.25 + (s / 2) as f64 * 0.5);
                    if sx < px0 || sx > px1 || sy < py0 || sy > py1 {
                        continue;
                    }
                    let dx = (px0 + pr - sx).max(0.0).max(sx - (px1 - pr));
                    let dy = (py0 + pr - sy).max(0.0).max(sy - (py1 - pr));
                    if dx * dx + dy * dy <= pr * pr {
                        n += 1;
                    }
                }
                if n > 0 {
                    self.img.blend(x, y, rgb, a * n as f64 / 4.0);
                }
            }
        }
    }

    /// Rahmen eines abgerundeten Rechtecks
    fn rframe(&mut self, b: (f64, f64, f64, f64), r: f64, lw: f64, rgb: [u8; 3], a: f64) {
        let (x0, y0, x1, y1) = b;
        let (px0, py0) = self.px(x0, y0);
        let (px1, py1) = self.px(x1, y1);
        let (pr, half) = (r * self.dpr, lw * self.dpr / 2.0);
        for y in (py0 - half - 1.0).floor() as i32..(py1 + half + 1.0).ceil() as i32 {
            for x in (px0 - half - 1.0).floor() as i32..(px1 + half + 1.0).ceil() as i32 {
                let (sx, sy) = (x as f64 + 0.5, y as f64 + 0.5);
                // Abstand zum Rand der abgerundeten Form
                let qx = (px0 + pr - sx).max(sx - (px1 - pr));
                let qy = (py0 + pr - sy).max(sy - (py1 - pr));
                let outside = qx.max(0.0).hypot(qy.max(0.0));
                let d = outside + qx.max(qy).min(0.0) - pr;
                let cover = (half + 0.5 - d.abs()).clamp(0.0, 1.0);
                if cover > 0.0 {
                    self.img.blend(x, y, rgb, a * cover);
                }
            }
        }
    }

    fn icon7(&mut self, rows: &[&str; 7], x: f64, y: f64, q: f64, rgb: [u8; 3]) {
        for (r, line) in rows.iter().enumerate() {
            for (c, ch) in line.chars().enumerate() {
                if ch != '.' {
                    self.rect(x + c as f64 * q, y + r as f64 * q, q, q, rgb, 1.0);
                }
            }
        }
    }

    /// hinter der Figur: Feld, Regenbogen, Wind, Schnee am Boden, Pfütze
    pub(super) fn wetter_back(&mut self, pet: &Pet, t: f64) {
        let Some(w) = pet.spiel.wetter.as_ref() else { return };
        let l = pet.wetter_layout();
        let (x0, y0, x1, y1) = l.field;
        let k = l.k;
        // leichte Tönung: kalt bläulich, Sonne warm
        let tint = if w.sun() > w.cold { ([255, 214, 140], 0.07 * w.sun()) } else { ([170, 205, 255], 0.08 * w.cold) };
        self.rrect((x0, y0, x1, y1), 14.0 * k, tint.0, 0.035 + tint.1);
        if w.bolt_until > t {
            self.rrect((x0, y0, x1, y1), 14.0 * k, [255, 255, 240], 0.22);
        }
        // Regenbogen hinter der Figur
        let bow = w.rainbow();
        if bow > 0.0 {
            let (cx, cy) = ((x0 + x1) / 2.0, y1);
            let r0 = (x1 - x0) * 0.44;
            let band = 3.2 * k;
            let (pcx, pcy) = self.px(cx, cy);
            let (pr0, pb) = (r0 * self.dpr, band * self.dpr);
            let (px0, py0) = self.px(x0 + 2.0, y0 + 2.0);
            let (px1, py1) = self.px(x1 - 2.0, y1 - 2.0);
            for y in py0.max(pcy - pr0 - 1.0).floor() as i32..py1.ceil() as i32 {
                for x in px0.floor() as i32..px1.ceil() as i32 {
                    let d = (x as f64 + 0.5 - pcx).hypot(y as f64 + 0.5 - pcy);
                    let i = (pr0 - d) / pb;
                    if (0.0..6.0).contains(&i) {
                        self.img.blend(x, y, hsl(i.floor() * 52.0, 0.9, 0.6), 0.5 * bow);
                    }
                }
            }
        }
        // Windstriche ziehen durchs Feld
        let wind = w.wind();
        if wind > 0.2 {
            let (fw, fh) = (x1 - x0, y1 - y0);
            for i in 0..(4.0 + wind * 8.0) as i32 {
                let speed = 90.0 + wind * 160.0 + (i % 3) as f64 * 30.0;
                let x = x0 + (t / 1000.0 * speed + i as f64 * 97.0) % (fw + 40.0 * k) - 20.0 * k;
                let y = y0 + 10.0 * k + (i as f64 * 37.0) % (fh - 30.0 * k).max(1.0);
                let len = (12.0 + wind * 14.0) * k;
                let (a, b) = (x.max(x0 + 2.0), (x + len).min(x1 - 2.0));
                if b > a {
                    self.rect(a, y, b - a, (k * 1.2).max(1.0 / self.dpr), [235, 245, 255], 0.18 + 0.2 * wind);
                }
            }
        }
        // Pfütze unter der Figur
        if w.puddle > 0.02 {
            let (cx, cy) = (pet.x + pet.dw / 2.0, pet.ground_y() + pet.dh);
            let rx = pet.dw * (0.35 + 0.5 * w.puddle);
            self.ellipse(cx, cy, rx, 3.2 * k, [70, 130, 210], 0.55 * w.puddle.min(1.0) + 0.2);
            self.ellipse(cx - rx * 0.3, cy - 0.8 * k, rx * 0.35, 0.9 * k, [200, 230, 255], 0.5);
        }
        // Schnee am Feldboden, leicht gewellt
        if w.pile > 0.01 {
            let floor = y1 - 4.0 * k;
            let step = 1.0 / self.dpr;
            let mut x = x0 + 4.0 * k;
            while x < x1 - 4.0 * k {
                let h = w.pile * 14.0 * k * (0.75 + 0.25 * (x * 0.18).sin() + 0.1 * (x * 0.53).sin());
                self.rect(x, floor - h, step, h, [244, 248, 255], 1.0);
                self.rect(x, floor - h, step, (1.2 * k).min(h), [255, 255, 255], 1.0);
                self.rect(x, floor - (h * 0.3), step, h * 0.3, [214, 228, 246], 1.0);
                x += step;
            }
        }
    }

    /// vor der Figur: Blitz, Rahmen, Regler
    pub(super) fn wetter_front(&mut self, pet: &Pet, t: f64) {
        let Some(w) = pet.spiel.wetter.as_ref() else { return };
        let l = pet.wetter_layout();
        let (x0, y0, x1, y1) = l.field;
        let k = l.k;
        if w.bolt_until > t {
            // Zickzack von oben bis fast zum Boden
            let mut x = x0 + (x1 - x0) * w.bolt_x;
            let mut y = y0 + 4.0 * k;
            let seed = (w.bolt_until / 7.0).floor();
            let mut i = 0.0;
            while y < y1 - 18.0 * k {
                let nx = (x + ((seed + i * 3.7).sin() * 9.0) * k).clamp(x0 + 6.0, x1 - 6.0);
                let ny = y + (9.0 + ((seed + i).cos() + 1.0) * 4.0) * k;
                let n = ((ny - y) * self.dpr).ceil().max(1.0) as i32;
                for s in 0..=n {
                    let f = s as f64 / n as f64;
                    let (px, py) = (x + (nx - x) * f, y + (ny - y) * f);
                    self.rect(px - 1.6 * k, py, 3.2 * k, 1.0 / self.dpr, [255, 240, 150], 0.35);
                    self.rect(px - 0.7 * k, py, 1.4 * k, 1.0 / self.dpr, [255, 255, 235], 1.0);
                }
                x = nx;
                y = ny;
                i += 1.0;
            }
        }
        self.rframe((x0, y0, x1, y1), 14.0 * k, 1.6 * k, [235, 242, 255], 0.55);
        self.wetter_panel(&l, w.level, t);
    }

    /// Mischpult: vier senkrechte Regler mit Symbol oben, darunter das ×
    fn wetter_panel(&mut self, l: &WetterLayout, level: [f64; 4], _t: f64) {
        let k = l.k;
        for (i, tr) in l.tracks.iter().enumerate() {
            let (x, top, low) = *tr;
            let q = js_round(1.6 * k * self.dpr).max(1.0) / self.dpr;
            self.icon7(&ICONS[i], x - 3.5 * q, l.icon_y - 3.5 * q, q, COLORS[i]);
            let half = 3.0 * k;
            self.rrect((x - half, top, x + half, low), half, [255, 255, 255], 0.2);
            let v = level[i];
            let ky = low - (low - top) * v;
            if v > 0.0 {
                self.rrect((x - half, ky, x + half, low), half, COLORS[i], 0.95);
            }
            // Griff: weißes Plättchen mit Farbstrich
            self.rrect((x - 9.5 * k, ky - 5.0 * k, x + 9.5 * k, ky + 5.0 * k), 3.0 * k, [40, 44, 56], 0.35);
            self.rrect((x - 9.0 * k, ky - 5.0 * k, x + 9.0 * k, ky + 4.5 * k), 3.0 * k, [255, 255, 255], 1.0);
            self.rect(x - 6.0 * k, ky - 1.0 * k, 12.0 * k, 2.0 * k, COLORS[i], 1.0);
        }
        // Schließen
        let (cx, cy, r) = l.close;
        self.ellipse(cx, cy, r, r, [20, 22, 30], 0.35);
        let n = (r * 0.6 * self.dpr).ceil() as i32;
        let q = (1.4 * k).max(1.0 / self.dpr);
        for s in -n..=n {
            let d = s as f64 / self.dpr;
            self.rect(cx + d - q / 2.0, cy + d - q / 2.0, q, q, [255, 250, 240], 0.9);
            self.rect(cx + d - q / 2.0, cy - d - q / 2.0, q, q, [255, 250, 240], 0.9);
        }
    }
}
