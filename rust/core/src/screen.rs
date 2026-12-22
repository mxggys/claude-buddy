//! Fensterbild: Schatten, Figur (gestaucht, gedreht, gekippelt), Schlaf-„z“, Schwindel-Sterne und Effekte.
//! Das Fenster wandert mit der Figur (wie in Electron `updateView`). Gemalt wird in echten Bildschirmpixeln.

use crate::canvas::Canvas;
use crate::pet::{Kind, Pet};
use crate::scene::{js_round, paint_figure};
use crate::sprites::hex;

/// Fensterbild mit Vorgabe-Größe (DIP) und Skalierung
pub struct Screen {
    /// Fenstergröße in DIP
    pub vw: f64,
    pub vh: f64,
    pub dpr: f64,
    /// linke obere Ecke des Fensters im Arbeitsbereich (DIP)
    pub view: (f64, f64),
    /// Bild in echten Pixeln, RGBA nicht vormultipliert
    pub img: Canvas,
}

/// Fenstergröße wie in Electron (300 × 200, ab 100 % mit der Figur größer)
pub fn window_size(size: f64) -> (f64, f64) {
    let k = size.max(1.0);
    (js_round(300.0 * k), js_round(200.0 * k))
}

impl Screen {
    pub fn new(size: f64, dpr: f64) -> Screen {
        let (vw, vh) = window_size(size);
        let img = Canvas::new((vw * dpr).round() as usize, (vh * dpr).round() as usize);
        Screen { vw, vh, dpr, view: (f64::NAN, f64::NAN), img }
    }

    /// Fenster mit der Figur mitführen; `true`, wenn es sich bewegt hat
    pub fn follow(&mut self, pet: &Pet) -> bool {
        let x = js_round((pet.x + pet.dw / 2.0 - self.vw / 2.0).min(pet.area_w - self.vw).max(0.0));
        let y = js_round((pet.y + pet.dh - self.vh).min(pet.area_h - self.vh).max(0.0));
        let moved = x != self.view.0 || y != self.view.1;
        self.view = (x, y);
        moved
    }

    /// DIP im Arbeitsbereich → Pixel im Fenster
    fn px(&self, x: f64, y: f64) -> (f64, f64) {
        ((x - self.view.0) * self.dpr, (y - self.view.1) * self.dpr)
    }

    pub fn render(&mut self, pet: &mut Pet, t: f64) {
        self.img.data.fill(0);
        // Schatten
        let (sx, sy, rx, ry, a) = pet.shadow();
        self.ellipse(sx, sy, rx, ry, [20, 10, 15], a);
        // Figur
        let (scene, _) = pet.scene(t);
        let sprite = paint_figure(&pet.fig, &scene);
        let pose = pet.pose(t);
        self.blit(&sprite, &pose);
        let fx = js_round(2.0 * pet.opt.size.min(1.5)).max(1.0);
        if pet.sleeping_now(t) {
            self.zzz(pet, t);
        }
        if pet.dizzy_now(t) {
            let (cx, cy) = (pet.x + pet.dw * if pet.front() { 0.5 } else { 0.6 }, pet.y + pet.dh * 0.08);
            if let Some(star) = pet.fig.props.get("STAR").map(|p| p.rows.clone()) {
                for i in 0..3 {
                    let a = t / 220.0 + i as f64 * std::f64::consts::TAU / 3.0;
                    self.small(pet, &star, cx + a.cos() * pet.dw * 0.3, cy + a.sin() * 5.0 * pet.opt.size, fx, 1.0);
                }
            }
        }
        self.particles(pet, fx);
    }

    /// Figurbild per Rückwärts-Abbildung: hart vergrößern, weich verkleinern
    fn blit(&mut self, sprite: &Canvas, pose: &crate::pet::Pose) {
        if pose.w < 0.5 || pose.h < 0.5 {
            return;
        }
        let (w, h) = (js_round(pose.w), js_round(pose.h));
        let (ox, oy) = (pose.foot_x, pose.foot_y - pose.pivot_up);
        let left = js_round(-w / 2.0 + if pose.angle == 0.0 { ox } else { 0.0 }) - if pose.angle == 0.0 { ox } else { 0.0 };
        let top = js_round(pose.top + if pose.angle == 0.0 { oy } else { 0.0 }) - if pose.angle == 0.0 { oy } else { 0.0 };
        let (sw, sh) = (sprite.width as f64, sprite.height as f64);
        let (cos, sin) = (pose.angle.cos(), pose.angle.sin());
        // Umriss im Fenster
        let corners = [(left, top), (left + w, top), (left, top + h), (left + w, top + h)];
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for (lx, ly) in corners {
            let (px, py) = self.px(ox + lx * cos - ly * sin, oy + lx * sin + ly * cos);
            x0 = x0.min(px);
            y0 = y0.min(py);
            x1 = x1.max(px);
            y1 = y1.max(py);
        }
        let (iw, ih) = (self.img.width as i64, self.img.height as i64);
        let (x0, y0) = ((x0.floor() as i64).max(0), (y0.floor() as i64).max(0));
        let (x1, y1) = ((x1.ceil() as i64).min(iw), (y1.ceil() as i64).min(ih));
        // Pixel des Bilds je Bildschirmpixel
        let step = sw / (w * self.dpr);
        let down = step > 1.02;
        for py in y0..y1 {
            for px in x0..x1 {
                let dx = (px as f64 + 0.5) / self.dpr + self.view.0 - ox;
                let dy = (py as f64 + 0.5) / self.dpr + self.view.1 - oy;
                let lx = dx * cos + dy * sin - left;
                let ly = -dx * sin + dy * cos - top;
                if lx < 0.0 || ly < 0.0 || lx >= w || ly >= h {
                    continue;
                }
                let (u, v) = (lx / w * sw, ly / h * sh);
                let c = if down { sprite.average(u, v, step, sh / (h * self.dpr)) } else { sprite.get(u as i32, v as i32) };
                if c[3] > 0 {
                    self.img.blend(px as i32, py as i32, [c[0], c[1], c[2]], c[3] as f64 / 255.0);
                }
            }
        }
    }

    fn ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, rgb: [u8; 3], a: f64) {
        let (pcx, pcy) = self.px(cx, cy);
        let (prx, pry) = (rx * self.dpr, ry * self.dpr);
        if prx < 0.3 || pry < 0.3 {
            return;
        }
        let (x0, x1) = ((pcx - prx - 1.0).floor() as i32, (pcx + prx + 1.0).ceil() as i32);
        let (y0, y1) = ((pcy - pry - 1.0).floor() as i32, (pcy + pry + 1.0).ceil() as i32);
        for y in y0..y1 {
            for x in x0..x1 {
                // 4 × 4 Abtastpunkte für weiche Kanten
                let mut n = 0;
                for sy in 0..4 {
                    for sx in 0..4 {
                        let dx = (x as f64 + (sx as f64 + 0.5) / 4.0 - pcx) / prx;
                        let dy = (y as f64 + (sy as f64 + 0.5) / 4.0 - pcy) / pry;
                        if dx * dx + dy * dy <= 1.0 {
                            n += 1;
                        }
                    }
                }
                if n > 0 {
                    self.img.blend(x, y, rgb, a * n as f64 / 16.0);
                }
            }
        }
    }

    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, rgb: [u8; 3], a: f64) {
        let (px, py) = self.px(x, y);
        let (x0, y0) = (px.round() as i32, py.round() as i32);
        let (x1, y1) = ((px + w * self.dpr).round() as i32, (py + h * self.dpr).round() as i32);
        for yy in y0..y1.max(y0 + 1) {
            for xx in x0..x1.max(x0 + 1) {
                self.img.blend(xx, yy, rgb, a);
            }
        }
    }

    /// kleines Bild aus Zeichen in Zubehör-Farben (wie `drawSmall`)
    fn small(&mut self, pet: &Pet, rows: &[String], x: f64, y: f64, px: f64, a: f64) {
        for (r, line) in rows.iter().enumerate() {
            for (c, ch) in line.chars().enumerate() {
                let mut buf = [0u8; 4];
                let Some(rgb) = pet.fig.prop_palette.get(ch.encode_utf8(&mut buf) as &str).and_then(|h| hex(h)) else { continue };
                self.rect(js_round(x + c as f64 * px), js_round(y + r as f64 * px), px, px, rgb, a);
            }
        }
    }

    /// Schlaf: drei „z“ steigen nacheinander auf (Pixelschrift mit dunklem Rand)
    fn zzz(&mut self, pet: &Pet, t: f64) {
        let size = js_round(13.0 * pet.opt.size.min(1.5)).max(7.0);
        let phase = (t / 1000.0) % 3.0;
        const Z: [&str; 5] = ["zzzz", "..z.", ".z..", "z...", "zzzz"];
        let q = (size / 6.0).max(1.0);
        for i in 0..3 {
            if phase < i as f64 {
                continue;
            }
            let zx = pet.x + pet.dw * 0.72 + i as f64 * size * 0.7;
            let zy = pet.y - 2.0 - i as f64 * size * 0.85 - 5.0 * q;
            for pass in 0..2 {
                for (r, line) in Z.iter().enumerate() {
                    for (c, ch) in line.chars().enumerate() {
                        if ch != 'z' {
                            continue;
                        }
                        let (x, y) = (zx + c as f64 * q, zy + r as f64 * q);
                        if pass == 0 {
                            self.rect(x - q * 0.5, y - q * 0.5, q * 2.0, q * 2.0, [0x2b, 0x26, 0x22], 1.0);
                        } else {
                            self.rect(x, y, q, q, [255, 255, 255], 1.0);
                        }
                    }
                }
            }
        }
    }

    fn particles(&mut self, pet: &Pet, px: f64) {
        let heart = pet.fig.props.get("HEART_").map(|p| p.rows.clone()).unwrap_or_default();
        let star = pet.fig.props.get("STAR").map(|p| p.rows.clone()).unwrap_or_default();
        let twinkle: Vec<String> = ["i.i", ".I.", "i.i"].iter().map(|s| s.to_string()).collect();
        for p in pet.particles.clone() {
            let alpha = (p.life * 1.5).clamp(0.0, 1.0);
            match p.kind {
                Kind::Heart => {
                    let pop = if p.life > 0.9 {
                        0.5 + (1.0 - p.life) * 5.0
                    } else if p.life > 0.8 {
                        1.0 + (p.life - 0.8) * 2.0
                    } else {
                        1.0
                    };
                    self.small(pet, &heart, p.x, p.y, js_round(px * pop).max(1.0), (p.life * 2.0).clamp(0.0, 1.0));
                }
                Kind::Star => {
                    let on = (p.life * 14.0 + p.seed).floor() as i64 % 2 == 1;
                    self.small(pet, if on { &star } else { &twinkle }, p.x, p.y, px, alpha);
                }
                Kind::Dust => {
                    let size = js_round((2.0 + (1.0 - p.life) * 4.0) * (pet.opt.size + 0.3).min(1.0));
                    self.rect(js_round(p.x), js_round(p.y), size, size, [0xe9, 0xdc, 0xc6], alpha);
                }
                Kind::Cloud => {
                    let (cx, cy) = self.px(p.x, p.y);
                    let r = p.r * self.dpr;
                    let tc = if p.green { [150, 205, 90] } else { [240, 242, 248] };
                    for y in (cy - r).floor() as i32..(cy + r).ceil() as i32 {
                        for x in (cx - r).floor() as i32..(cx + r).ceil() as i32 {
                            let d = ((x as f64 + 0.5 - cx).hypot(y as f64 + 0.5 - cy)) / r.max(0.1);
                            if d < 1.0 {
                                self.img.blend(x, y, tc, 0.55 * p.life * (1.0 - d) * alpha);
                            }
                        }
                    }
                }
                Kind::Bang => {
                    // „!“ in Rot mit weißem Rand, springt kurz groß auf
                    let pop = if p.life > 0.85 { 1.4 - (1.0 - p.life) * 2.6 } else { 1.0 };
                    let size = js_round(18.0 * pet.opt.size.min(1.5) * pop).max(9.0);
                    let q = (size / 7.0).max(1.0);
                    let (x, y) = (p.x - q, p.y - size);
                    self.rect(x - q * 0.6, y - q * 0.6, q * 2.2, q * 5.2, [255, 255, 255], alpha);
                    self.rect(x - q * 0.6, y + q * 5.4, q * 2.2, q * 2.2, [255, 255, 255], alpha);
                    self.rect(x, y, q, q * 4.0, [0xd4, 0x47, 0x1c], alpha);
                    self.rect(x, y + q * 6.0, q, q, [0xd4, 0x47, 0x1c], alpha);
                }
                Kind::Drop => self.rect(js_round(p.x), js_round(p.y), px, px + 1.0, [0x8f, 0xd0, 0xff], alpha),
            }
        }
    }
}
