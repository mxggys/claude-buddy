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
    /// eigene Farben der Figur (für kleine, fein gezeichnete Figuren)
    colors: (String, Vec<[u8; 3]>),
    /// breiter Streifen (Ballspiel)
    pub wide: bool,
}

/// Ballspiel: breiter Streifen über die ganze Breite des Arbeitsbereichs (wie `windowSize` mit `wide`)
pub fn wide_size(size: f64, area_w: f64) -> (f64, f64) {
    (area_w, window_size(size).1 + js_round(340.0 * size.max(1.0)))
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
        Screen { vw, vh, dpr, view: (f64::NAN, f64::NAN), img, colors: (String::new(), Vec::new()), wide: false }
    }

    /// breites Fenster fürs Ballspiel
    pub fn new_wide(size: f64, dpr: f64, area_w: f64) -> Screen {
        let (vw, vh) = wide_size(size, area_w);
        let img = Canvas::new((vw * dpr).round() as usize, (vh * dpr).round() as usize);
        Screen { vw, vh, dpr, view: (f64::NAN, f64::NAN), img, colors: (String::new(), Vec::new()), wide: true }
    }

    /// Fenster mit der Figur mitführen; `true`, wenn es sich bewegt hat
    pub fn follow(&mut self, pet: &Pet) -> bool {
        let x = js_round((pet.x + pet.dw / 2.0 - self.vw / 2.0).min(pet.area_w - self.vw).max(0.0));
        let y = if self.wide { (pet.area_h - self.vh).max(0.0) } else { js_round((pet.y + pet.dh - self.vh).min(pet.area_h - self.vh).max(0.0)) };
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
        self.snow(pet);
        // Schatten
        self.effect_lights(pet, t);
        // hängt am Fenster: kein Boden darunter
        if !pet.hanging() {
            let (sx, sy, rx, ry, a) = pet.shadow();
            self.ellipse(sx, sy, rx, ry, [20, 10, 15], a);
        }
        // Figur
        let (scene, _) = pet.scene(t);
        let sprite = paint_figure(&pet.fig, &scene);
        let pose = pet.pose(t);
        let sd = pet.scale * self.dpr;
        if pet.fig.pm > 1 && self.colors.0 != pet.fig.key {
            self.colors = (pet.fig.key.clone(), crisp_colors(&pet.fig));
        }
        let colors = std::mem::take(&mut self.colors.1);
        self.blit(&sprite, &pose, sd, (pet.fig.pm > 1).then_some(colors.as_slice()));
        self.colors.1 = colors;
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
        self.temperature(pet);
        self.gift(pet, t);
        self.focus_ring(pet, t);
        self.particles(pet, fx);
        self.hoop(pet);
        self.ball(pet);
        self.rps(pet, t, fx);
    }

    /// Schere, Stein, Papier: helle Blase über dem Kopf mit wippender Faust, dann beide Zeichen (wie `drawRps`)
    fn rps(&mut self, pet: &Pet, t: f64, fx: f64) {
        let Some(r) = pet.spiel.rps.as_ref() else { return };
        let since = t - r.start;
        let px = fx * 1.5;
        let cx = pet.x + pet.dw / 2.0;
        let top = pet.y - 14.0 * px;
        let (bw, bh) = (34.0 * px, 12.0 * px);
        let line = (px / 2.0).max(1.0);
        let rad = 4.0 * px;
        // Rand, dann Fläche (runde Ecken angenähert)
        self.round_box((cx - bw / 2.0 - line / 2.0, top - line / 2.0, bw + line, bh + line), rad, [0x2a, 0x2c, 0x33], 1.0);
        self.round_box((cx - bw / 2.0 + line / 2.0, top + line / 2.0, bw - line, bh - line), (rad - line).max(0.0), [255, 255, 255], 0.95);
        let sign = |k: u8| ["RPS_SCHERE", "RPS_STEIN", "RPS_PAPIER"][k.min(2) as usize];
        let rows = |name: &str| pet.fig.props.get(name).map(|p| p.rows.clone()).unwrap_or_default();
        if since < 1400.0 {
            let bob = if (since / 220.0).floor() as i64 % 2 == 1 { 0.0 } else { px * 2.0 };
            self.small(pet, &rows("RPS_STEIN"), cx - 3.5 * px, top + 2.5 * px - bob, px, 1.0);
            return;
        }
        self.small(pet, &rows(sign(r.you)), cx - 15.0 * px, top + 2.5 * px, px, 1.0);
        self.small(pet, &rows(sign(r.pet)), cx + 8.0 * px, top + 2.5 * px, px, 1.0);
    }

    /// Rechteck mit runden Ecken aus Zeilen (Pixelpuffer hat keine Pfade)
    fn round_box(&mut self, (x, y, w, h): (f64, f64, f64, f64), r: f64, rgb: [u8; 3], a: f64) {
        let step = (1.0 / self.dpr).max(0.5);
        let mut yy = 0.0;
        while yy < h {
            let dy = if yy < r {
                r - yy - step / 2.0
            } else if yy > h - r {
                yy + step / 2.0 - (h - r)
            } else {
                0.0
            };
            let inset = if dy > 0.0 { r - (r * r - dy * dy).max(0.0).sqrt() } else { 0.0 };
            self.rect(x + inset, y + yy, w - inset * 2.0, step.min(h - yy), rgb, a);
            yy += step;
        }
    }

    /// Korb: Brett, Netz, Ring (wie `drawHoop`; Spielstand als Schild über `labels`)
    fn hoop(&mut self, pet: &Pet) {
        if !pet.spiel.hoop.on || !pet.spiel.ball.on {
            return;
        }
        let h = pet.hoop_pos();
        let k = h.k;
        let side = pet.spiel.hoop.side;
        let bx = h.x + side * (h.half + 4.0 * k);
        let (x, y, w, hh) = (js_round(bx - if side > 0.0 { 0.0 } else { 5.0 * k }), js_round(h.y - 62.0 * k), js_round(5.0 * k), js_round(70.0 * k));
        self.rect(x, y, w, hh, [255, 255, 255], 0.92);
        let lw = k.max(1.0);
        self.rect(x, y, w, lw, [0x2a, 0x2c, 0x33], 1.0);
        self.rect(x, y + hh - lw, w, lw, [0x2a, 0x2c, 0x33], 1.0);
        self.rect(x, y, lw, hh, [0x2a, 0x2c, 0x33], 1.0);
        self.rect(x + w - lw, y, lw, hh, [0x2a, 0x2c, 0x33], 1.0);
        // Netz
        let nw = (k * 0.8).max(1.0);
        for i in 0..=4 {
            let x0 = h.x - h.half + i as f64 * h.half * 2.0 / 4.0;
            let x1 = h.x - h.half * 0.6 + i as f64 * h.half * 1.2 / 4.0;
            self.line(x0, h.y, x1, h.y + 26.0 * k, nw, [235, 235, 235]);
        }
        self.line(h.x - h.half * 0.8, h.y + 13.0 * k, h.x + h.half * 0.8, h.y + 13.0 * k, nw, [235, 235, 235]);
        // Ring
        let rw = (3.0 * k).max(2.0);
        self.rect(h.x - h.half, h.y - rw / 2.0, h.half * 2.0, rw, [0xf0, 0x6a, 0x1a], 1.0);
    }

    /// Ball mit Schatten, Streifen, Glanz und Rand (wie `drawBall`)
    fn ball(&mut self, pet: &Pet) {
        let b = &pet.spiel.ball;
        if !b.on {
            return;
        }
        let r = pet.ball_r();
        let (bx, by) = (b.x, b.y);
        self.ellipse(bx, pet.ball_floor() + r - 1.0, r * 0.9, (r * 0.25).max(1.0), [20, 10, 15], 0.2);
        let (cx, cy) = self.px(js_round(bx), js_round(by));
        let pr = r * self.dpr;
        let edge = (r * 0.18).max(1.0) * self.dpr;
        let span = (pr + edge).ceil() as i32 + 1;
        let band = (js_round(by - r * 0.2), (js_round(r * 0.4)).max(1.0));
        for y in cy as i32 - span..=cy as i32 + span {
            for x in cx as i32 - span..=cx as i32 + span {
                let d = (x as f64 + 0.5 - cx).hypot(y as f64 + 0.5 - cy);
                let fill = (pr + 0.5 - d).clamp(0.0, 1.0);
                if fill > 0.0 {
                    // weißer Streifen quer über die Mitte (Punkt in DIP zurückrechnen)
                    let dy = y as f64 / self.dpr + self.view.1;
                    let white = dy >= band.0 && dy < band.0 + band.1;
                    self.img.blend(x, y, if white { [255, 255, 255] } else { [0xe8, 0x46, 0x3c] }, fill);
                }
                let ring = (edge / 2.0 + 0.5 - (d - pr).abs()).clamp(0.0, 1.0);
                if ring > 0.0 {
                    self.img.blend(x, y, [0x5a, 0x1a, 0x16], ring);
                }
            }
        }
        let q = js_round(r * 0.4).max(1.0);
        self.rect(js_round(bx - r * 0.5), js_round(by - r * 0.7), q, q, [255, 255, 255], 0.7);
    }

    /// Fokus-Timer: Ring links neben der Figur, läuft gegen den Uhrzeigersinn leer (rot: Fokus, grün: Pause)
    fn focus_ring(&mut self, pet: &Pet, t: f64) {
        let Some((left, work)) = pet.focus_ring(t) else { return };
        let r = js_round(7.0 * (pet.opt.size + 0.2).min(1.6)).max(5.0);
        let (cx, cy) = (js_round(pet.x - r * 0.6), js_round(pet.y + r * 1.2));
        let lw = (r * 0.34).max(2.0);
        let (pcx, pcy) = self.px(cx, cy);
        let (pr, half) = (r * self.dpr, lw * self.dpr / 2.0);
        let col = if work { [0xe8, 0x46, 0x3c] } else { [0x5a, 0xb0, 0x4a] };
        let sweep = std::f64::consts::TAU * left;
        let span = (pr + half + 2.0).ceil() as i32;
        for y in pcy as i32 - span..=pcy as i32 + span {
            for x in pcx as i32 - span..=pcx as i32 + span {
                let (dx, dy) = (x as f64 + 0.5 - pcx, y as f64 + 0.5 - pcy);
                let d = dx.hypot(dy);
                let cover = (half + 0.5 - (d - pr).abs()).clamp(0.0, 1.0);
                // Winkel ab 12 Uhr im Uhrzeigersinn
                let a = (dy.atan2(dx) + std::f64::consts::FRAC_PI_2).rem_euclid(std::f64::consts::TAU);
                // runde Enden des farbigen Bogens
                let end = |ang: f64| {
                    let (ex, ey) = (pcx + pr * (ang - std::f64::consts::FRAC_PI_2).cos(), pcy + pr * (ang - std::f64::consts::FRAC_PI_2).sin());
                    (half + 0.5 - (x as f64 + 0.5 - ex).hypot(y as f64 + 0.5 - ey)).clamp(0.0, 1.0)
                };
                let arc = if a <= sweep { cover } else { end(0.0).max(end(sweep)) };
                if cover > 0.0 {
                    self.img.blend(x, y, [24, 20, 26], 0.28 * cover);
                }
                if arc > 0.0 {
                    self.img.blend(x, y, col, arc);
                }
            }
        }
    }

    /// Schnee: liegt am Boden, dazu der Schneemann (von unten nach oben gebaut, wie `drawSnow`)
    fn snow(&mut self, pet: &Pet) {
        let snow = pet.saison.snow.clone();
        let floor = pet.bottom_y() + pet.dh;
        if snow.depth > 0.0 {
            let h = js_round(snow.depth * 4.0 * pet.opt.size.max(0.6)).max(1.0);
            let (left, width) = (self.view.0, self.vw);
            self.rect(left, floor - h, width, h, [0xf4, 0xf8, 0xff], 1.0);
            let low = js_round(h / 3.0).max(1.0);
            self.rect(left, floor - low, width, low, [0xd8, 0xe4, 0xf4], 1.0);
        }
        let (Some(man_x), Some(rows)) = (snow.man_x, pet.fig.props.get("SNOWMAN").map(|p| p.rows.clone())) else { return };
        if snow.man <= 0.0 {
            return;
        }
        let show = (rows.len() as f64 * snow.man.min(1.0)).ceil() as usize;
        let px = pet.scale;
        let base = floor - rows.len() as f64 * px;
        for (r, line) in rows.iter().enumerate().skip(rows.len() - show) {
            for (c, ch) in line.chars().enumerate() {
                let mut buf = [0u8; 4];
                let Some(rgb) = pet.fig.prop_palette.get(ch.encode_utf8(&mut buf) as &str).and_then(|h| hex(h)) else { continue };
                self.rect(js_round(man_x + c as f64 * px), js_round(base + r as f64 * px), px.ceil(), px.ceil(), rgb, 1.0);
            }
        }
    }

    /// kleines Wetter-Schild neben der Figur: Bild, Temperatur, Regenrisiko (wie `drawTemperature`)
    fn temperature(&mut self, pet: &Pet) {
        let e = &pet.saison.extras;
        let Some(w) = pet.saison.weather.as_ref().filter(|_| e.wetter && e.temperatur) else { return };
        let text = w.sign_text();
        let px = js_round(2.0 * (pet.opt.size + 0.25).min(1.5)).max(2.0);
        let ip = (px - 1.0).max(1.0);
        let icon: Vec<String> = crate::wetter::icon_rows(w.icon()).iter().map(|r| r.to_string()).collect();
        let glyphs: Vec<&[&str]> = text.chars().filter_map(crate::wetter::digit).collect();
        let text_w = glyphs.iter().map(|g| (g[0].len() as f64 + 1.0) * px).sum::<f64>() - px;
        let icon_w = 7.0 * ip;
        let pad = px * 2.0;
        let bw = pad + icon_w + px * 2.0 + text_w + pad;
        let bh = (7.0 * ip).max(5.0 * px) + pad * 2.0;
        let mut x = pet.x - bw - px * 3.0;
        if x < self.view.0 + 2.0 {
            x = pet.x + pet.dw + px * 3.0;
        }
        let x = js_round(x);
        let y = js_round(pet.y + pet.dh * 0.45 - bh / 2.0);
        self.rect(x + px, y, bw - px * 2.0, bh, [24, 20, 26], 0.72);
        self.rect(x, y + px, bw, bh - px * 2.0, [24, 20, 26], 0.72);
        self.small(pet, &icon, x + pad, y + (bh - 7.0 * ip) / 2.0, ip, 1.0);
        let mut cx = x + pad + icon_w + px * 2.0;
        let ty = y + (bh - 5.0 * px) / 2.0;
        for g in glyphs {
            for (r, line) in g.iter().enumerate() {
                for (c, bit) in line.chars().enumerate() {
                    if bit == '1' {
                        self.rect(js_round(cx + c as f64 * px), js_round(ty + r as f64 * px), px, px, [0xff, 0xfa, 0xf0], 1.0);
                    }
                }
            }
            cx += (g[0].len() as f64 + 1.0) * px;
        }
    }

    /// gerade Linie mit Breite (deckend)
    fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, lw: f64, rgb: [u8; 3]) {
        let n = ((x1 - x0).hypot(y1 - y0) * self.dpr).ceil().max(1.0) as i32;
        for i in 0..=n {
            let k = i as f64 / n as f64;
            let (x, y) = (x0 + (x1 - x0) * k - lw / 2.0, y0 + (y1 - y0) * k - lw / 2.0);
            self.rect(x, y, lw, lw, rgb, 1.0);
        }
    }

    /// weicher runder Schein: Farbe in der Mitte, nach außen durchsichtig
    fn glow(&mut self, cx: f64, cy: f64, r: f64, rgb: [u8; 3], a: f64) {
        let (pcx, pcy) = self.px(cx, cy);
        let rr = r * self.dpr;
        if rr < 0.3 || a <= 0.0 {
            return;
        }
        for y in (pcy - rr).floor() as i32..(pcy + rr).ceil() as i32 {
            for x in (pcx - rr).floor() as i32..(pcx + rr).ceil() as i32 {
                let d = (x as f64 + 0.5 - pcx).hypot(y as f64 + 0.5 - pcy) / rr;
                if d < 1.0 {
                    self.img.blend(x, y, rgb, a * (1.0 - d));
                }
            }
        }
    }

    /// Ellipsen-Umriss (Rauchring)
    fn ring(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, lw: f64, a: f64) {
        let (pcx, pcy) = self.px(cx, cy);
        let (prx, pry, half) = (rx * self.dpr, ry * self.dpr, lw * self.dpr / 2.0);
        if prx < 0.3 || pry < 0.3 {
            return;
        }
        for y in (pcy - pry - half - 1.0).floor() as i32..(pcy + pry + half + 1.0).ceil() as i32 {
            for x in (pcx - prx - half - 1.0).floor() as i32..(pcx + prx + half + 1.0).ceil() as i32 {
                let (dx, dy) = (x as f64 + 0.5 - pcx, y as f64 + 0.5 - pcy);
                let n = ((dx / prx).powi(2) + (dy / pry).powi(2)).sqrt();
                // Abstand zur Linie ungefähr (in Pixeln)
                let dist = (n - 1.0).abs() * prx.min(pry).max(n * prx.min(pry));
                let cover = (half + 0.5 - dist).clamp(0.0, 1.0);
                if cover > 0.0 {
                    self.img.blend(x, y, [232, 234, 240], a * cover);
                }
            }
        }
    }

    /// Raute (Diamant gefüllt, Kristall nur als Umriss und gedreht)
    fn rhombus(&mut self, cx: f64, cy: f64, r: f64, rot: f64, filled: bool) {
        let (pcx, pcy) = self.px(cx, cy);
        let rr = r * self.dpr;
        let (sn, cs) = rot.sin_cos();
        let span = rr.ceil() as i32 + 2;
        for y in pcy as i32 - span..=pcy as i32 + span {
            for x in pcx as i32 - span..=pcx as i32 + span {
                let (dx, dy) = (x as f64 + 0.5 - pcx, y as f64 + 0.5 - pcy);
                // zurückdrehen: Raute mit Halbachsen 0,65·r (waagrecht) und r (senkrecht)
                let (u, v) = (dx * cs + dy * sn, -dx * sn + dy * cs);
                let n = u.abs() / (rr * 0.65) + v.abs() / rr;
                let edge = (n - 1.0).abs() * rr * 0.55;
                if filled {
                    if n <= 1.0 {
                        self.img.blend(x, y, [0xe8, 0xf8, 0xff], 1.0);
                    }
                    if edge < 0.6 * self.dpr {
                        self.img.blend(x, y, [0x7f, 0xd3, 0xff], 1.0);
                    }
                } else if edge < 0.6 * self.dpr {
                    self.img.blend(x, y, [170, 230, 255], 0.95);
                }
            }
        }
    }

    /// Lichter hinter der Figur: Polarlicht, Kuschel-Schimmer, goldener Schatten, Sternenkreis, Flammen-Schein
    fn effect_lights(&mut self, pet: &Pet, t: f64) {
        let Some(fx) = pet.smoke.effect else { return };
        if pet.hard_save() {
            return;
        }
        let (dw, dh) = (pet.dw, pet.dh);
        let (cx, cy) = (pet.x + dw / 2.0, pet.y + dh * 0.55);
        match fx {
            "AURORA" => {
                for band in 0..3 {
                    let c = hsl([150.0, 175.0, 285.0][band], 0.85, 0.6);
                    let top = pet.y - dh * (0.55 - band as f64 * 0.12);
                    let (x0, x1) = (pet.x - dw * 0.3, pet.x + dw * 1.3);
                    let (px0, _) = self.px(x0, 0.0);
                    let (px1, _) = self.px(x1, 0.0);
                    let (_, bottom) = self.px(0.0, top + dh * 0.3);
                    for x in px0.floor() as i32..px1.ceil() as i32 {
                        // obere Kante: Welle durch 13 Punkte (Strecken dazwischen)
                        let xd = self.view.0 + (x as f64 + 0.5) / self.dpr;
                        let f = ((xd - x0) / (dw * 1.6) * 12.0).clamp(0.0, 12.0);
                        let (i0, k) = (f.floor().min(11.0), f - f.floor().min(11.0));
                        let wave = |i: f64| top + (i * 0.9 + t / 900.0 + band as f64).sin() * dh * 0.08;
                        let yd = wave(i0) + (wave(i0 + 1.0) - wave(i0)) * k;
                        let (_, py) = self.px(0.0, yd);
                        for y in py.ceil() as i32..bottom.ceil() as i32 {
                            self.img.blend(x, y, c, 0.16);
                        }
                    }
                }
            }
            "COZYGLOW" | "GOLDOUTLINE" => {
                let c = if fx == "COZYGLOW" { [255, 170, 120] } else { [255, 210, 90] };
                self.glow(cx, cy, dw.max(dh) * 0.75, c, 0.2 + (t / 700.0).sin() * 0.05);
            }
            "GOLDSHADOW" => {
                let k = pet.scale * pet.fig.pm as f64;
                self.ellipse(cx, pet.ground_y() + dh - k, dw * 0.5, (k * 2.4).max(2.0), [255, 196, 60], 0.35 + (t / 600.0).sin() * 0.08);
            }
            "STARCIRCLE" => {
                let px = js_round(2.0 * pet.opt.size.min(1.5)).max(1.0);
                if let Some(star) = pet.fig.props.get("STAR").map(|p| p.rows.clone()) {
                    for i in 0..6 {
                        let a = t / 1800.0 + i as f64 * std::f64::consts::TAU / 6.0;
                        let alpha = 0.55 + 0.45 * (t / 300.0 + i as f64).sin();
                        self.small(pet, &star, cx + a.cos() * dw * 0.62, cy + a.sin() * dh * 0.42, px, alpha);
                    }
                }
            }
            "FIREAURA" => {
                self.glow(pet.x + dw / 2.0, pet.y + dh * 0.6, dw.max(dh) * 0.8, [255, 140, 40], 0.22 + (t / 180.0).sin() * 0.05);
            }
            _ => {}
        }
    }

    /// Bild aus Zeichen direkt auf die Fläche (eigene Farben, Licht und Schatten wie beim Zubehör)
    fn rows_on_screen(&mut self, pet: &Pet, name: &str, x: f64, y: f64, px: f64, alpha: f64) {
        let Some(prop) = pet.fig.props.get(name) else { return };
        let shade = crate::scene::shade_map(&prop.rows);
        for (r, line) in prop.rows.iter().enumerate() {
            for (c, ch) in line.chars().enumerate() {
                let mut buf = [0u8; 4];
                let k: &str = ch.encode_utf8(&mut buf);
                let own = prop.pal.as_ref().and_then(|p| p.get(k)).filter(|_| ch != 'X' && ch != 'x');
                let Some(rgb) = own.or_else(|| pet.fig.prop_palette.get(k)).and_then(|h| hex(h)) else { continue };
                let f = shade[r][c];
                let rgb = if f != 0.0 { crate::scene::tone(rgb, f) } else { rgb };
                self.rect(js_round(x + c as f64 * px), js_round(y + r as f64 * px), px.ceil(), px.ceil(), rgb, alpha);
            }
        }
    }

    /// Päckchen und Auspacken (Teil springt heraus, Lichtstrahlen, schwebt weg)
    fn gift(&mut self, pet: &Pet, t: f64) {
        if let Some((x, y, _, _, px)) = pet.gift_box() {
            let hop = if (t / 1600.0).floor() as i64 % 3 == 0 { js_round((t / 120.0).sin().abs() * 2.0 * pet.opt.size.max(0.6)) } else { 0.0 };
            self.rows_on_screen(pet, pet.gift_rows(), x, y - hop, px, 1.0);
        }
        let Some((Some(item), rx, ry, until, golden)) = pet.gift.reveal else { return };
        let Some(prop) = pet.fig.props.get(item) else { return };
        let (cols, rows) = (prop.rows[0].chars().count() as f64, prop.rows.len() as f64);
        let k = 1.0 - (until - t) / 2500.0;
        let pop = if k < 0.25 {
            1.0 + 1.7 * (k / 0.25 * std::f64::consts::FRAC_PI_2).sin() * (1.0 - k * 0.4)
        } else {
            1.45 - (0.45f64).min((k - 0.25) * 0.9)
        };
        let px = pet.scale * pop.max(1.0);
        let (w, h) = (cols * px, rows * px);
        let (cx, cy) = (rx, ry - h / 2.0 - (k * 1.6).min(1.0) * 34.0 * pet.opt.size.max(0.6));
        let fade = pet.reveal_fade(t);
        let big_r = w.max(h) * 0.95 + 6.0;
        let a = 0.55 * fade * (k * 5.0).min(1.0);
        // Schein und acht Lichtstrahlen
        let (pcx, pcy) = self.px(cx, cy);
        let rr = big_r * self.dpr;
        let glow = if golden { ([255, 214, 90], 0.9) } else { ([255, 255, 255], 0.85) };
        let ray = if golden { ([255, 200, 60], 0.5) } else { ([255, 255, 255], 0.45) };
        let span = (rr * 1.25).ceil() as i32;
        for yy in (pcy as i32 - span)..=(pcy as i32 + span) {
            for xx in (pcx as i32 - span)..=(pcx as i32 + span) {
                let (dx, dy) = (xx as f64 + 0.5 - pcx, yy as f64 + 0.5 - pcy);
                let d = dx.hypot(dy);
                if d < rr {
                    let f = 1.0 - d / rr;
                    // Farbe läuft zu durchsichtigem Weiß aus
                    let c = [0, 1, 2].map(|i| (glow.0[i] as f64 * f + 255.0 * (1.0 - f)) as u8);
                    self.img.blend(xx, yy, c, a * glow.1 * f);
                }
                if d < rr * 1.25 {
                    let ang = dy.atan2(dx);
                    for i in 0..8 {
                        let a0 = t / 900.0 + i as f64 * std::f64::consts::FRAC_PI_4;
                        let rel = (ang - a0).rem_euclid(std::f64::consts::TAU);
                        if rel < 0.16 {
                            self.img.blend(xx, yy, ray.0, a * ray.1);
                        }
                    }
                }
            }
        }
        self.rows_on_screen(pet, item, cx - w / 2.0, cy - h / 2.0, px, fade);
    }

    /// Figurbild auf den Bildschirm wie in Electron: ganzzahlige Vergrößerung hart, krumme Maßstäbe (110 %, 125 % …)
    /// mit gleich breiten Pixeln und weichen Kanten, fein gezeichnete Figuren klein: verkleinern und auf die eigenen
    /// Farben einrasten (`crispSprite`).
    fn blit(&mut self, sprite: &Canvas, pose: &crate::pet::Pose, sd: f64, crisp_colors: Option<&[[u8; 3]]>) {
        if pose.w < 0.5 || pose.h < 0.5 {
            return;
        }
        let crisp;
        let sprite = match crisp_colors {
            Some(colors) if sd < 0.98 => {
                crisp = crisp_sprite(sprite, sd, colors);
                &crisp
            }
            _ => sprite,
        };
        let hard = crisp_colors.is_some_and(|_| sd < 0.98) || (sd >= 0.98 && (sd - sd.round()).abs() <= 0.02);
        let (w, h) = (js_round(pose.w), js_round(pose.h));
        let rotated = pose.angle != 0.0;
        let (ox, oy) = (pose.foot_x, pose.foot_y - pose.pivot_up);
        let (left, top) =
            if rotated { (js_round(-w / 2.0), js_round(pose.top)) } else { (js_round(ox - w / 2.0) - ox, js_round(oy + pose.top) - oy) };
        let (sw, sh) = (sprite.width as f64, sprite.height as f64);
        let (cos, sin) = (pose.angle.cos(), pose.angle.sin());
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
        // Bildpunkte des Figurbilds je Bildschirmpixel
        let (ku, kv) = (sw / (w * self.dpr), sh / (h * self.dpr));
        for py in y0..y1 {
            for px in x0..x1 {
                let c = if rotated {
                    let dx = (px as f64 + 0.5) / self.dpr + self.view.0 - ox;
                    let dy = (py as f64 + 0.5) / self.dpr + self.view.1 - oy;
                    let lx = dx * cos + dy * sin - left;
                    let ly = -dx * sin + dy * cos - top;
                    if lx < 0.0 || ly < 0.0 || lx >= w || ly >= h {
                        continue;
                    }
                    sprite.get((lx / w * sw) as i32, (ly / h * sh) as i32)
                } else {
                    // Fläche dieses Bildschirmpixels im Figurbild
                    let u0 = ((px as f64) / self.dpr + self.view.0 - ox - left) * self.dpr * ku;
                    let v0 = ((py as f64) / self.dpr + self.view.1 - oy - top) * self.dpr * kv;
                    if u0 + ku <= 0.0 || v0 + kv <= 0.0 || u0 >= sw || v0 >= sh {
                        continue;
                    }
                    if hard {
                        let (u, v) = (u0 + ku / 2.0, v0 + kv / 2.0);
                        if u < 0.0 || v < 0.0 {
                            continue;
                        }
                        sprite.get(u as i32, v as i32)
                    } else {
                        sprite.area(u0, v0, u0 + ku, v0 + kv)
                    }
                };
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
                    let tc = if p.green {
                        [150, 205, 90]
                    } else if p.color != [0, 0, 0] {
                        p.color
                    } else {
                        [240, 242, 248]
                    };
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
                Kind::Tap => self.rect(js_round(p.x), js_round(p.y), px + 1.0, px + 1.0, [0xff, 0xe2, 0x8a], alpha),
                Kind::Fizz => {
                    let q = js_round(px * 0.8).max(2.0);
                    self.rect(js_round(p.x), js_round(p.y), q, q, [255, 255, 255], 0.9 * alpha);
                }
                Kind::Smoke => {
                    let r = (px * (0.7 + (1.0 - p.life) * 2.4) * if p.big > 0.0 { p.big } else { 1.0 }).max(1.0);
                    let a = if p.exhaled { 0.3 } else { 0.34 } * (p.life * 1.3).min(1.0);
                    self.ellipse(p.x + (p.life * 6.0 + p.seed).sin() * 2.5, p.y, r, r, [230, 233, 240], a.max(0.0));
                }
                Kind::Wisp => {
                    let q = js_round(p.px).max(2.0);
                    let a = (p.life * 1.6).clamp(0.0, 1.0);
                    self.rect(js_round(p.x / q) * q, js_round(p.y / q) * q, q, q, p.color, a);
                }
                Kind::Ring => {
                    let k = pet.opt.size.max(0.8);
                    self.ring(p.x, p.y, p.r * k, p.r * 0.6 * k, (px * 0.55).max(1.0), 0.6 * p.life.max(0.0));
                }
                Kind::Glint => {
                    let q = js_round(px * 0.6).max(1.0);
                    let a = (p.life * std::f64::consts::PI).sin().max(0.0);
                    let c = if p.color == [0, 0, 0] { [255, 255, 255] } else { p.color };
                    self.rect(js_round(p.x - q), js_round(p.y), q * 3.0, q, c, a);
                    self.rect(js_round(p.x), js_round(p.y - q), q, q * 3.0, c, a);
                }
                Kind::Gold => {
                    let c = if (p.life * 20.0 + p.seed).floor() as i64 % 3 != 0 { [0xf2, 0xcf, 0x63] } else { [0xff, 0xf4, 0xc4] };
                    let q = js_round(px * 0.7).max(1.0);
                    self.rect(js_round(p.x), js_round(p.y), q, q, c, 1.0);
                }
                Kind::Flame => {
                    let c = hsl(50.0 - (1.0 - p.life) * 45.0, 1.0, (55.0 + p.life * 10.0) / 100.0);
                    let q = js_round(px * (0.8 + p.life * 1.6)).max(2.0);
                    self.rect(js_round(p.x), js_round(p.y), q, q, c, (p.life * 1.4).clamp(0.0, 1.0));
                }
                Kind::Diamond | Kind::Crystal => {
                    let diamond = p.kind == Kind::Diamond;
                    let r = (px * if diamond { 1.6 } else { 2.2 }).max(2.0);
                    let rot = if diamond { 0.0 } else { p.life * 3.0 + p.seed };
                    self.rhombus(p.x, p.y, r, rot, diamond);
                }
                Kind::Bokeh => {
                    let c = hsl(p.grow, 0.9, 0.8);
                    self.glow(p.x, p.y, p.r, c, 0.45 * p.life.max(0.0));
                }
                Kind::Bubble => {
                    let q = js_round(px * 0.9).max(2.0);
                    let (x, y) = (js_round(p.x), js_round(p.y));
                    let c = [255, 255, 255];
                    self.rect(x, y, q + 1.0, 1.0, c, 0.85);
                    self.rect(x, y + q, q + 1.0, 1.0, c, 0.85);
                    self.rect(x, y + 1.0, 1.0, q - 1.0, c, 0.85);
                    self.rect(x + q, y + 1.0, 1.0, q - 1.0, c, 0.85);
                }
                Kind::Spark => {
                    // Zickzack-Blitz nach außen
                    let c = if (p.seed + p.life * 20.0).floor() as i64 % 2 == 1 { [255, 255, 255] } else { [0x8f, 0xe3, 0xff] };
                    let lw = (px * 0.8).max(1.0);
                    let (mut x, mut y) = (p.x, p.y);
                    for i in 1..=3 {
                        let s = if i % 2 == 1 { 1.0 } else { -1.0 };
                        let nx = x + p.spin.cos() * 4.0 * px + s * 2.0 * px;
                        let ny = y + p.spin.sin() * 4.0 * px - s * 2.0 * px;
                        self.line(x, y, nx, ny, lw, c);
                        (x, y) = (nx, ny);
                    }
                }
                Kind::Snow => self.rect(js_round(p.x), js_round(p.y), px, px, [255, 255, 255], alpha),
                Kind::Rain => self.rect(js_round(p.x), js_round(p.y), js_round(px / 2.0).max(1.0), px * 3.0, [159, 208, 255], 0.8 * alpha),
                Kind::Ember => {
                    let q = js_round(px * 0.8).max(2.0);
                    self.rect(js_round(p.x), js_round(p.y), q, q, p.color, (p.life * 2.0).clamp(0.0, 1.0));
                }
                Kind::Bat => {
                    let wings: [&str; 3] =
                        if (p.life * 40.0).floor() as i64 % 2 == 1 { ["k...k", "kkkkk", ".kkk."] } else { [".....", "kkkkk", "k.k.k"] };
                    let rows: Vec<String> = wings.iter().map(|r| r.to_string()).collect();
                    self.small(pet, &rows, p.x, p.y + (p.life * 25.0).sin() * 3.0, px, alpha);
                }
                Kind::Confetti => {
                    let turn = (p.life * 30.0 + p.seed).sin();
                    let (x, y) = (js_round(p.x), js_round(p.y));
                    match p.shape {
                        0 => self.rect(x, y, js_round((px + 1.0) * turn.abs()).max(1.0), px * 2.0, p.color, 1.0),
                        1 => self.rect(x, y, px + 1.0, px + 1.0, p.color, 1.0),
                        _ => {
                            self.rect(x, y, px, px, p.color, 1.0);
                            self.rect(js_round(p.x + px * if turn > 0.0 { 1.0 } else { -1.0 }), js_round(p.y + px), px, px, p.color, 1.0);
                        }
                    }
                }
                Kind::Crumb => {
                    let q = (px - 1.0).max(1.0);
                    self.rect(js_round(p.x), js_round(p.y), q, q, p.color, p.life.max(0.0));
                }
                Kind::Peel => {
                    if let Some(rows) = pet.fig.props.get("PEEL").map(|r| r.rows.clone()) {
                        self.small(pet, &rows, p.x, p.y, px * 2.0, 1.0);
                    }
                }
                Kind::Food => {
                    let Some(rows) = pet.fig.props.get(p.food).map(|r| r.rows.clone()) else { continue };
                    let fp = px * 2.0;
                    let (w, h) = (rows.first().map_or(0, |r| r.chars().count()) as f64 * fp, rows.len() as f64 * fp);
                    // heller Schein dahinter
                    let (cx, cy) = self.px(p.x, p.y - h / 2.0);
                    let r = w.max(h) * self.dpr;
                    let (x0, y0) = self.px(p.x - w, p.y - h * 1.5);
                    let (x1, y1) = self.px(p.x + w, p.y + h * 0.5);
                    for yy in y0.floor() as i32..y1.ceil() as i32 {
                        for xx in x0.floor() as i32..x1.ceil() as i32 {
                            let d = (xx as f64 + 0.5 - cx).hypot(yy as f64 + 0.5 - cy) / r.max(0.1);
                            if d < 1.0 {
                                self.img.blend(xx, yy, [255, 250, 220], 0.45 * (1.0 - d));
                            }
                        }
                    }
                    let flip = (p.spin.floor() as i64) % 2 == 1;
                    let rows: Vec<String> = if flip { rows.iter().map(|r| r.chars().rev().collect()).collect() } else { rows };
                    self.small(pet, &rows, p.x - w / 2.0, p.y - h, fp, 1.0);
                }
                Kind::Steam => {
                    let q = js_round(px * (1.6 - p.life)).max(1.0);
                    self.rect(js_round(p.x + (p.life * 9.0).sin() * 2.0), js_round(p.y), q, q, [235, 228, 220], 0.55 * p.life * alpha);
                }
            }
        }
    }
}

/// alle eigenen Farben einer Figur (für `crisp_sprite`)
pub fn crisp_colors(fig: &crate::sprites::Figure) -> Vec<[u8; 3]> {
    let mut v: Vec<[u8; 3]> = fig
        .palette
        .values()
        .chain(fig.prop_palette.values())
        .chain(fig.props.values().filter_map(|p| p.pal.as_ref()).flat_map(|p| p.values()))
        .filter_map(|h| hex(h))
        .collect();
    v.sort();
    v.dedup();
    v
}

/// klein gezeichnete Dose: weich verkleinern, dann auf klare Pixel und die eigenen Farben (wie `crispSprite`)
pub fn crisp_sprite(src: &Canvas, scale: f64, colors: &[[u8; 3]]) -> Canvas {
    let tw = js_round(src.width as f64 * scale).max(1.0) as usize;
    let th = js_round(src.height as f64 * scale).max(1.0) as usize;
    let (ku, kv) = (src.width as f64 / tw as f64, src.height as f64 / th as f64);
    let mut out = Canvas::new(tw, th);
    let mut cache: std::collections::HashMap<u32, [u8; 3]> = std::collections::HashMap::new();
    for y in 0..th {
        for x in 0..tw {
            let c = src.area(x as f64 * ku, y as f64 * kv, (x + 1) as f64 * ku, (y + 1) as f64 * kv);
            if c[3] < 110 {
                continue;
            }
            let key = (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32;
            let rgb = *cache.entry(key).or_insert_with(|| nearest(c, colors));
            let i = (y * tw + x) * 4;
            out.data[i..i + 3].copy_from_slice(&rgb);
            out.data[i + 3] = if c[3] > 200 { 255 } else { c[3] };
        }
    }
    out
}

fn nearest(c: [u8; 4], colors: &[[u8; 3]]) -> [u8; 3] {
    let (r, g, b) = (c[0] as f64, c[1] as f64, c[2] as f64);
    let mut best = [r as u8, g as u8, b as u8];
    let mut bd = f64::INFINITY;
    for p in colors {
        let (dr, dg, db) = (r - p[0] as f64, g - p[1] as f64, b - p[2] as f64);
        // Helligkeit zählt mehr als Farbton, damit Schrift und Kanten erhalten bleiben
        let d = dr * dr * 0.3 + dg * dg * 0.59 + db * db * 0.11 + ((r + g + b) - (p[0] as f64 + p[1] as f64 + p[2] as f64)).abs() * 6.0;
        if d < bd {
            bd = d;
            best = *p;
        }
    }
    best
}

/// Sprechblase bzw. Namensschild zum Zeichnen (Text misst und zeichnet das Programm mit DirectWrite)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LabelBox {
    pub text: String,
    /// runde helle Blase mit Zeichen; sonst dunkles Schild mit Text
    pub symbol: bool,
    /// Mitte in Fenster-Pixeln
    pub cx: f64,
    pub cy: f64,
    /// Schriftgröße und Höhe in Pixeln
    pub font: f64,
    pub height: f64,
    pub alpha: f64,
    pub pop: f64,
    /// Pausen-Schild (helles Schild mit Rand und Stiel)
    pub sign: bool,
    /// Spielstand am Korb (dunkles Schild) und „Korb!“ (gelbe Schrift ohne Schild)
    pub score: bool,
    pub flash: bool,
    /// dunkle Schrift ohne Schild (Schere, Stein, Papier)
    pub ink: bool,
}

impl Screen {
    pub fn label(&self, pet: &Pet, t: f64) -> Option<LabelBox> {
        if pet.when.pause_until > t {
            let size = pet.opt.size;
            let fs = js_round(12.0 * (size + 0.2).min(1.5)).max(9.0);
            let h = js_round(18.0 * (size + 0.2).min(1.5)).max(14.0);
            let y = js_round(pet.y - h - 8.0 * size.max(0.6) + (t / 300.0).sin() * 2.0);
            let (cx, cy) = self.px(pet.x + pet.dw / 2.0, y + h / 2.0);
            let text = "Pause?".to_string();
            return Some(LabelBox {
                text,
                symbol: false,
                cx,
                cy,
                font: fs * self.dpr,
                height: h * self.dpr,
                alpha: 1.0,
                pop: 1.0,
                sign: true,
                ..Default::default()
            });
        }
        let (text, symbol, at) = pet.label_now(t)?;
        let size = pet.opt.size;
        if symbol {
            let k = ((t - at) / 160.0).min(1.0);
            let pop = if k < 1.0 { 0.6 + 0.5 * (k * std::f64::consts::FRAC_PI_2).sin() } else { 1.0 };
            let alpha = ((pet.day.label.until - t) / 250.0).clamp(0.0, 1.0);
            let fs = js_round(16.0 * (size + 0.3).min(1.6)).max(12.0);
            let h = fs * 1.8;
            let (cx, cy) = self.px(js_round(pet.x + pet.dw / 2.0 + pet.dw * 0.18), js_round(pet.y - h / 2.0 - 6.0 * size.max(0.6)));
            return Some(LabelBox { text, symbol, cx, cy, font: fs * self.dpr, height: h * self.dpr, alpha, pop, ..Default::default() });
        }
        let fs = js_round(11.0 * (size + 0.3).min(1.5)).max(9.0);
        let h = js_round(fs * 1.6);
        let y = js_round(pet.y - h - 6.0 * size.max(0.6));
        let (cx, cy) = self.px(pet.x + pet.dw / 2.0, y + h / 2.0);
        Some(LabelBox { text, symbol, cx, cy, font: fs * self.dpr, height: h * self.dpr, alpha: 1.0, pop: 1.0, ..Default::default() })
    }

    /// alle Schilder: Sprechblase oder Pausen-Schild, dazu am Korb Spielstand und „Korb!“
    pub fn labels(&self, pet: &Pet, t: f64) -> Vec<LabelBox> {
        let mut out: Vec<LabelBox> = self.label(pet, t).into_iter().collect();
        if let Some(r) = pet.spiel.rps.as_ref() {
            let since = t - r.start;
            let px = js_round(2.0 * pet.opt.size.min(1.5)).max(1.0) * 1.5;
            let cx = pet.x + pet.dw / 2.0;
            let top = pet.y - 14.0 * px;
            let head = if since < 1400.0 {
                ["Schnick", "Schnack", "Schnuck"][((since / 470.0).floor() as usize).min(2)]
            } else {
                match r.result {
                    1 => "Du gewinnst!",
                    -1 => "Ich gewinne!",
                    _ => "Unentschieden",
                }
            };
            let mut text = |s: &str, y: f64| {
                let (x, y) = self.px(cx, y);
                out.push(LabelBox {
                    text: s.to_string(),
                    cx: x,
                    cy: y,
                    font: js_round(4.0 * px) * self.dpr,
                    height: js_round(6.0 * px) * self.dpr,
                    alpha: 1.0,
                    pop: 1.0,
                    ink: true,
                    ..Default::default()
                });
            };
            // Grundlinie wie `fillText` → Mitte etwa eine halbe Schrifthöhe höher
            text(head, top - 2.0 * px - 1.5 * px);
            if since >= 1400.0 {
                text("vs", top + 7.5 * px - 1.5 * px);
            }
        }
        let hoop = &pet.spiel.hoop;
        if hoop.on && pet.spiel.ball.on {
            let h = pet.hoop_pos();
            let k = h.k;
            let name = if pet.spiel.pet_name.is_empty() { "Buddy" } else { pet.spiel.pet_name.as_str() };
            let (cx, cy) = self.px(h.x, h.y - 78.0 * k);
            out.push(LabelBox {
                text: format!("Du {} : {} {name}", hoop.you, hoop.pet),
                cx,
                cy,
                font: js_round(13.0 * k) * self.dpr,
                height: js_round(20.0 * k) * self.dpr,
                alpha: 1.0,
                pop: 1.0,
                score: true,
                ..Default::default()
            });
            if hoop.flash_until > t {
                let rise = (1.0 - (hoop.flash_until - t) / 1400.0) * 14.0 * k;
                let (cx, cy) = self.px(h.x, h.y - 106.0 * k - rise);
                out.push(LabelBox {
                    text: hoop.flash_text.to_string(),
                    cx,
                    cy,
                    font: js_round(16.0 * k) * self.dpr,
                    height: js_round(22.0 * k) * self.dpr,
                    alpha: 1.0,
                    pop: 1.0,
                    flash: true,
                    ..Default::default()
                });
            }
        }
        out
    }
}

/// HSL (Farbton in Grad, Sättigung und Helligkeit 0…1) → RGB
fn hsl(h: f64, s: f64, l: f64) -> [u8; 3] {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = (h.rem_euclid(360.0)) / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    [r, g, b].map(|v| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8)
}
