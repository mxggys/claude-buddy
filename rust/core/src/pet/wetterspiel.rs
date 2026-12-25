//! Wetter-Spiel: ein Feld um die Figur, daneben vier senkrechte Regler wie am Mischpult (Schnee, Regen, Wind, Sonne). Im Feld fällt das Wetter so
//! stark wie eingestellt, und die Figur reagiert: Schnee sammelt sich auf dem Kopf und am Boden, bei Kälte zittert sie,
//! bei Regen holt sie den Schirm, ohne Schirm wird sie nass und schüttelt sich danach, Wind drückt sie zur Seite,
//! Sonne gibt Sonnenbrille und bei Hitze Schweiß; Regen mit Sonne macht einen Regenbogen, Regen mit Sturm ein Gewitter.

use super::{Kind, Particle, Pet, State};

/// Regler: Schlüssel und Anzeige
pub const REGLER: [&str; 4] = ["Schnee", "Regen", "Wind", "Sonne"];
/// Kennung der Spiel-Teilchen (damit nur sie am Feldrand verschwinden)
const MARK: f64 = -7.0;

#[derive(Clone, Debug, Default)]
pub struct Wetter {
    /// Stärke je Regler 0…1
    pub level: [f64; 4],
    /// welcher Regler gerade gezogen wird
    pub drag: Option<usize>,
    /// Schnee am Boden des Felds und auf dem Kopf, Nässe, Kälte (0…1)
    pub pile: f64,
    pub cap: f64,
    pub wet: f64,
    pub cold: f64,
    /// Pfütze unter der Figur (0…1)
    pub puddle: f64,
    /// Blitz: bis wann, wo (x im Feld 0…1)
    pub bolt_until: f64,
    pub bolt_x: f64,
    acc: [f64; 2],
    next_react: f64,
    next_bolt: f64,
}

/// Lage von Feld und Reglern (DIP im Arbeitsbereich)
#[derive(Clone, Copy, Debug)]
pub struct WetterLayout {
    /// Feld um die Figur: links, oben, rechts, unten
    pub field: (f64, f64, f64, f64),
    /// Bereich der Regler samt Symbolen und Schließen-Knopf (für Klicks)
    pub panel: (f64, f64, f64, f64),
    /// Schließen-Knopf (Mitte, Radius)
    pub close: (f64, f64, f64),
    /// je Regler: Mitte x, Spur von oben (100 %) bis unten (0 %)
    pub tracks: [(f64, f64, f64); 4],
    /// Symbol über dem Regler: Höhe der Mitte
    pub icon_y: f64,
    /// Abstand der Regler und Maßstab
    pub gap: f64,
    pub k: f64,
}

impl Wetter {
    pub fn snow(&self) -> f64 {
        self.level[0]
    }
    pub fn rain(&self) -> f64 {
        self.level[1]
    }
    pub fn wind(&self) -> f64 {
        self.level[2]
    }
    pub fn sun(&self) -> f64 {
        self.level[3]
    }
    /// Schirm hilft (bei starkem Sturm nicht mehr)
    pub fn umbrella(&self) -> bool {
        self.rain() > 0.3 && self.wind() < 0.7
    }
    pub fn glasses(&self) -> bool {
        self.sun() > 0.45 && self.rain() < 0.3 && self.snow() < 0.5
    }
    pub fn rainbow(&self) -> f64 {
        if self.sun() > 0.4 && self.rain() > 0.05 && self.rain() < 0.6 {
            ((self.sun() - 0.4) / 0.3).min(1.0) * (1.0 - (self.rain() - 0.3).abs() / 0.3).clamp(0.3, 1.0)
        } else {
            0.0
        }
    }
    pub fn storm(&self) -> bool {
        self.rain() > 0.65 && self.wind() > 0.55
    }
    /// Hitze: viel Sonne, kein Niederschlag
    pub fn heat(&self) -> f64 {
        (self.sun() - 0.6).max(0.0) / 0.4 * (1.0 - self.rain()) * (1.0 - self.snow())
    }
}

impl Pet {
    pub fn wetter_on(&self) -> bool {
        self.spiel.wetter.is_some()
    }

    /// Wetter-Spiel an oder aus
    pub fn toggle_wetter(&mut self, t: f64) {
        if self.spiel.wetter.take().is_some() {
            self.particles.retain(|p| p.seed != MARK);
            self.spiel.want_wide = Some(self.spiel.ball.on);
            self.saison.snow.cap = 0.0;
            return;
        }
        if self.spiel.ball.on {
            self.stop_ball(t);
        }
        if self.perched() {
            self.release_perch();
            self.on_ground = false;
        }
        self.stop_walk();
        self.action = None;
        if self.state != State::Idle {
            self.state = State::Idle;
        }
        self.spiel.wetter = Some(Wetter { level: [0.4, 0.0, 0.0, 0.0], next_react: t + 1500.0, ..Default::default() });
        self.spiel.want_wide = Some(true);
        self.last_activity = t;
    }

    pub fn wetter_layout(&self) -> WetterLayout {
        let k = self.opt.size.clamp(0.7, 1.6);
        let (cx, bottom) = (self.x + self.dw / 2.0, self.ground_y() + self.dh);
        let half = (self.dw / 2.0 + 58.0 * k).max(120.0 * k);
        let height = self.dh + 96.0 * k;
        let left = (cx - half).clamp(4.0, (self.area_w - 2.0 * half - 4.0).max(4.0));
        let field = (left, bottom - height, left + 2.0 * half, bottom + 4.0 * k);
        // Regler rechts neben dem Feld, wenn dort kein Platz ist links
        let gap = 28.0 * k;
        let width = 26.0 * k + 3.0 * gap + 16.0 * k;
        let right = field.2 + width < self.area_w;
        let first = if right { field.2 + 26.0 * k } else { field.0 - 26.0 * k - 3.0 * gap };
        let (top, low) = (field.1 + 30.0 * k, field.3 - 8.0 * k);
        let mut tracks = [(0.0, 0.0, 0.0); 4];
        for (i, tr) in tracks.iter_mut().enumerate() {
            *tr = (first + gap * i as f64, top, low);
        }
        let icon_y = field.1 + 11.0 * k;
        // Schließen über den Symbolen (unten ist oft schon der Bildschirmrand)
        let close = (first + 1.5 * gap, field.1 - 12.0 * k, 8.0 * k);
        let panel = (first - 14.0 * k, close.1 - close.2 - 2.0 * k, first + 3.0 * gap + 14.0 * k, field.3);
        WetterLayout { field, panel, close, tracks, icon_y, gap, k }
    }

    /// Zeiger über den Reglern (dann nicht durchklicken)
    pub fn over_wetter(&self, x: f64, y: f64) -> bool {
        if self.spiel.wetter.is_none() {
            return false;
        }
        let p = self.wetter_layout().panel;
        x >= p.0 && x <= p.2 && y >= p.1 && y <= p.3
    }

    /// Klick auf die Regler; true: gehört dem Spiel
    pub(super) fn wetter_pointer_down(&mut self, x: f64, y: f64, t: f64) -> bool {
        if !self.over_wetter(x, y) {
            return false;
        }
        let l = self.wetter_layout();
        if (x - l.close.0).hypot(y - l.close.1) <= l.close.2 + 4.0 * l.k {
            self.toggle_wetter(t);
            return false;
        }
        // Symbol: an (100 %) bzw. aus; Regler: ziehen
        let col = l.tracks.iter().position(|tr| (x - tr.0).abs() <= l.gap / 2.0);
        let Some(i) = col else { return false };
        let tr = l.tracks[i];
        if y < tr.1 - 4.0 * l.k {
            if let Some(w) = self.spiel.wetter.as_mut() {
                w.level[i] = if w.level[i] > 0.0 { 0.0 } else { 1.0 };
            }
            return false;
        }
        if y <= tr.2 + 10.0 * l.k {
            if let Some(w) = self.spiel.wetter.as_mut() {
                w.drag = Some(i);
            }
            self.wetter_pointer_move(x, y);
            return true;
        }
        false
    }

    pub(super) fn wetter_pointer_move(&mut self, _x: f64, y: f64) -> bool {
        let l = self.wetter_layout();
        let Some(w) = self.spiel.wetter.as_mut() else { return false };
        let Some(i) = w.drag else { return false };
        let tr = l.tracks[i];
        let v = ((tr.2 - y) / (tr.2 - tr.1)).clamp(0.0, 1.0);
        // einrasten bei 0 und 100 %
        w.level[i] = if v < 0.03 {
            0.0
        } else if v > 0.97 {
            1.0
        } else {
            v
        };
        true
    }

    pub(super) fn wetter_pointer_up(&mut self) -> bool {
        self.spiel.wetter.as_mut().is_some_and(|w| w.drag.take().is_some())
    }

    pub fn wetter_dragging(&self) -> bool {
        self.spiel.wetter.as_ref().is_some_and(|w| w.drag.is_some())
    }

    /// Wind drückt die Figur zur Seite (Neigung im Bogenmaß)
    pub fn wetter_lean(&self, t: f64) -> f64 {
        let Some(w) = self.spiel.wetter.as_ref() else { return 0.0 };
        let wind = w.wind();
        if wind < 0.15 || self.dragging || !self.on_ground {
            return 0.0;
        }
        wind * 0.1 * (1.0 + 0.35 * (t / 260.0).sin() * wind)
    }

    /// einmal je Bild
    pub(super) fn update_wetter(&mut self, dt: f64, t: f64) {
        let Some(mut w) = self.spiel.wetter.take() else { return };
        let l = self.wetter_layout();
        let (fx0, fy0, fx1, fy1) = l.field;
        let k = l.k;
        // still im Feld bleiben
        self.stop_walk();
        self.until = self.until.max(t + 2000.0);
        if self.state != State::Idle {
            self.state = State::Idle;
        }
        self.last_activity = t;
        // Teilchen ins Feld streuen
        let wind = w.wind();
        let rates = [w.snow() * 34.0, w.rain() * 110.0];
        for (i, rate) in rates.iter().enumerate() {
            w.acc[i] += dt * rate;
            while w.acc[i] >= 1.0 {
                w.acc[i] -= 1.0;
                // bei Wind von der Luvseite her mehr Teilchen
                let x = self.rand(fx0 - wind * 60.0 * k, fx1);
                let y = fy0 + self.rand(0.0, 6.0) * k;
                let p = if i == 0 {
                    let (vx, vy) = (self.rand(-10.0, 10.0) + wind * 90.0, self.rand(22.0, 40.0) * (1.0 + wind * 0.4));
                    Particle { kind: Kind::Snow, x, y, vx, vy, life: 1.0, seed: MARK, ..Default::default() }
                } else {
                    let vy = self.rand(260.0, 340.0);
                    Particle { kind: Kind::Rain, x, y, vx: wind * 220.0 - 10.0, vy, life: 1.0, seed: MARK, ..Default::default() }
                };
                self.particles.push(p);
            }
        }
        // am Feldrand und auf Schirm bzw. Kopf verschwinden
        let shield = w.umbrella();
        let (px0, px1) = (self.x - self.dw * 0.15, self.x + self.dw * 1.15);
        let head = self.y + if shield { -self.dh * 0.45 } else { self.dh * 0.08 };
        let mut hits = 0;
        for p in self.particles.iter_mut().filter(|p| p.seed == MARK) {
            if p.x < fx0 || p.x > fx1 || p.y > fy1 - 2.0 * k {
                p.life = 0.0;
            } else if p.x > px0 && p.x < px1 && p.y > head && p.y < head + 8.0 * k {
                p.life = 0.0;
                hits += 1;
            } else if p.kind == Kind::Snow {
                p.life = 1.0;
            }
        }
        let _ = hits;
        // nass: es tropft von der Figur
        if w.wet > 0.25 && self.chance() < dt * w.wet * 8.0 {
            let x = self.x + self.dw * self.rand(0.15, 0.85);
            let y = self.y + self.dh * self.rand(0.5, 0.9);
            self.particles.push(Particle { kind: Kind::Drop, x, y, vx: 0.0, vy: 40.0, life: 1.0, ..Default::default() });
        }
        // Zustände
        let (snow, rain, sun) = (w.snow(), w.rain(), w.sun());
        w.pile = (w.pile + dt * (snow / 18.0 - sun * 0.03 - rain * 0.02 - 0.004)).clamp(0.0, 1.0);
        w.cap = (w.cap + dt * (if snow > 0.2 && !shield { snow / 10.0 } else { -0.06 - sun * 0.1 })).clamp(0.0, 1.0);
        let wet_in = if shield { rain * 0.01 } else { rain * 0.22 };
        w.wet = (w.wet + dt * (wet_in - 0.03 - sun * 0.12)).clamp(0.0, 1.0);
        w.puddle = (w.puddle + dt * (rain * 0.08 - 0.02 - sun * 0.06)).clamp(0.0, 1.0);
        let target = (snow * 0.8 + wind * 0.35 + w.wet * 0.3 - sun * 0.9).clamp(0.0, 1.0);
        w.cold += (target - w.cold) * (dt / 3.0).min(1.0);
        self.saison.snow.cap = w.cap;
        // Gewitter
        if w.storm() && t > w.next_bolt {
            w.next_bolt = t + self.rand(2200.0, 5200.0);
            w.bolt_until = t + 260.0;
            w.bolt_x = self.rand(0.1, 0.9);
            self.flash_until = t + 160.0;
            if self.state != State::Sleep && !self.acting(t) {
                self.react("startle", t);
            }
        }
        // Reaktionen
        if t > w.next_react && !self.acting(t) && self.on_ground && !self.dragging {
            w.next_react = t + self.rand(2200.0, 4200.0);
            let heat = w.heat();
            let pick = self.chance();
            if w.cold > 0.65 {
                self.start_action(if snow > 0.75 && pick < 0.3 { "sneeze" } else { "shake" }, t);
            } else if heat > 0.5 {
                self.day.sweat_until = t + 2200.0;
                self.start_action(if pick < 0.5 { "melt" } else { "water" }, t);
            } else if w.wet > 0.55 {
                self.start_action("sad", t);
            } else if w.wet > 0.25 && rain < 0.1 {
                // trocken schütteln, Tropfen fliegen
                self.start_action("shake", t);
                let (cx, cy) = (self.x + self.dw / 2.0, self.y + self.dh * 0.4);
                for _ in 0..10 {
                    let (vx, vy) = (self.rand(-90.0, 90.0), self.rand(-80.0, -20.0));
                    self.particles.push(Particle { kind: Kind::Drop, x: cx, y: cy, vx, vy, life: 0.8, ..Default::default() });
                }
                w.wet *= 0.4;
            } else if w.rainbow() > 0.4 {
                self.react("cheer", t);
            } else if snow > 0.15 && snow < 0.7 && pick < 0.6 {
                self.start_action(if pick < 0.3 { "look" } else { "bounce" }, t);
            } else if rain > 0.15 && shield && pick < 0.4 {
                self.start_action("look", t);
            } else if sun > 0.4 && w.cold < 0.3 && pick < 0.5 {
                self.start_action(if pick < 0.25 { "dance" } else { "stretch" }, t);
            } else if wind > 0.75 && pick < 0.4 {
                self.react("dizzy", t);
            }
        }
        self.spiel.wetter = Some(w);
    }
}
