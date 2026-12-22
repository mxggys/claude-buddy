//! Mund-Teile benutzen (aus `08-zubehoer.js`): Zug nehmen, ausatmen, Rauchfäden, Ringe, Vape-Wolken, Glut,
//! Zigarette brennt ab und wird neu angezündet, Asche, Grillz, Nasenspray, Shisha-Schlauch. Dazu die Effekte
//! (Auren, Goldstaub, Glitzer …) aus `09-anzeige.js`.

use super::{Kind, Later, Particle, Pet, State};

pub const SMOKES: &[&str] = &[
    "CIGARETTE",
    "CIGAR",
    "PIPE",
    "JOINT",
    "CIGARILLO",
    "ROLLIE",
    "SLIM",
    "JOINTXXL",
    "GOLDJOINT",
    "GOLDRINGCIGAR",
    "CIGARXXL",
    "SHERLOCK",
    "DIAMONDCIG",
];
const JOINTS: &[&str] = &["JOINT", "JOINTXXL", "GOLDJOINT"];
const VAPES: &[&str] = &["VAPE", "NEONVAPE", "FRUITVAPE", "VAPEXXL"];
const FRUIT_TINTS: [[u8; 3]; 4] = [[255, 150, 205], [130, 215, 255], [160, 245, 160], [255, 220, 140]];
/// so lange ist die Hand am Mund (ms nach Beginn)
pub const AT_MOUTH: (f64, f64) = (250.0, 1150.0);

#[derive(Debug)]
pub struct Smoke {
    /// Einstellungen „Rauchen“: von selbst, wie oft, abbrennen, Wirkung
    pub by_itself: bool,
    pub rate: f64,
    pub burn: bool,
    pub high: bool,
    /// gerade benutzt: Beginn, Ende
    pub using: Option<(f64, f64)>,
    exhale: Option<(f64, f64, f64)>,
    wisp_acc: f64,
    fx_acc: f64,
    cig_item: Option<&'static str>,
    /// Begleiter: nächster Einsatz von selbst, Snus unter der Lippe, Sturmfeuerzeug offen
    pub(super) next_buddy: f64,
    pub snus_until: f64,
    pub zippo_open_until: f64,
    pub stoned_until: f64,
    pub munchies_until: f64,
    pub grin_until: f64,
    /// Effekt (Aura, Goldstaub …)
    pub effect: Option<&'static str>,
}

impl Default for Smoke {
    fn default() -> Self {
        Smoke {
            by_itself: true,
            rate: 1.0,
            burn: true,
            high: true,
            using: None,
            exhale: None,
            wisp_acc: 0.0,
            fx_acc: 0.0,
            cig_item: None,
            next_buddy: 0.0,
            snus_until: 0.0,
            zippo_open_until: 0.0,
            stoned_until: 0.0,
            munchies_until: 0.0,
            grin_until: 0.0,
            effect: None,
        }
    }
}

impl Pet {
    fn mouth_using(&self, t: f64) -> bool {
        self.smoke.using.is_some_and(|(_, done)| t < done)
    }

    /// wie lange das Benutzen schon läuft (−1: gerade nicht)
    pub fn mouth_use_ms(&self, t: f64) -> f64 {
        match self.smoke.using {
            Some((start, done)) if t < done => t - start,
            _ => -1.0,
        }
    }

    /// Spitze des Teils (Glut, LED) auf dem Bildschirm
    fn mouth_tip(&self, t: f64) -> (f64, f64) {
        let item = self.items.mouth.unwrap_or("CIGARETTE");
        let using = self.mouth_use_ms(t);
        let held = crate::scene::zubehoer_held(item);
        let hand = self.fig.anchor("hand");
        let at_mouth = hand.is_none() || !held || (using >= AT_MOUTH.0 && using < AT_MOUTH.1);
        let (mx, my) = self.fig.anchor("mouth").unwrap_or((0, 0));
        let pos = if at_mouth { if item == "NOSESPRAY" { (mx - 3, my - 5) } else { (mx, my) } } else { hand.unwrap_or((mx, my)) };
        let rows = crate::scene::mouth_rows_name(&self.fig, item, self.items.cig_left);
        let (ec, er) = rows.and_then(|n| self.fig.props.get(&n)).map_or((6, 0), |p| crate::scene::ember_cell(&p.rows));
        let col = pos.0 as f64 + ec as f64 + 0.5;
        let w = self.fig.width as f64;
        (self.x + if self.flipped() { w - col } else { col } * self.scale, self.y + (pos.1 - 1 + er) as f64 * self.scale)
    }

    /// Klick oder von selbst: Zug nehmen, grinsen, sprühen …; `true`, wenn etwas passiert ist
    pub fn use_mouth_item(&mut self, t: f64) -> bool {
        let Some(item) = self.items.mouth else { return false };
        if self.mouth_using(t) || self.state == State::Sleep || self.dnd(t) {
            return false;
        }
        self.smoke.using = Some((t, t + 2200.0));
        if item == "CIGARETTE" {
            self.items.cig_left -= 0.7;
        }
        if SMOKES.contains(&item) {
            self.start_action("drag", t);
            self.after(t, AT_MOUTH.1 + 100.0, Later::Exhale);
        } else if VAPES.contains(&item) {
            self.start_action("drag", t);
            self.after(t, AT_MOUTH.1 + 100.0, Later::VapeCloud);
        } else if item == "GRILLZ" {
            self.smoke.using = Some((t, t + 1500.0));
            self.smoke.grin_until = t + 1500.0;
            self.happy_until = t + 1500.0;
            for i in 0..3 {
                self.after(t, i as f64 * 250.0, Later::MouthStar);
            }
        } else if item == "NOSESPRAY" {
            self.start_action("drag", t);
            self.after(t, 700.0, Later::NoseSpray);
        } else if item == "HOSE" {
            self.smoke.using = Some((t, t + 2400.0));
            self.start_action("shisha", t);
            self.after(t, 1650.0, Later::ShishaCloud);
        } else if item == "GOLDPICK" || item == "TOOTHPICK" {
            self.smoke.using = Some((t, t + 1100.0));
            self.happy_until = t + 1100.0;
            if item == "GOLDPICK" {
                for i in 0..3 {
                    self.after(t, i as f64 * 200.0, Later::MouthStar);
                }
            }
        }
        self.care.want_stat.push("gestreichelt");
        true
    }

    /// nach einem Sturz: erst mal einen Zug nehmen (meistens)
    pub(super) fn calm_down(&mut self, delay: f64, t: f64) {
        let held = self.items.mouth.is_some_and(crate::scene::zubehoer_held);
        if !self.smoke.by_itself || !held || self.chance() > 0.75 {
            return;
        }
        self.after(t, delay, Later::CalmDown);
    }

    pub(super) fn smoke_later(&mut self, what: Later, t: f64) {
        let (mx, my) = self.mouth();
        let k = self.opt.size.max(0.6);
        match what {
            Later::Exhale => {
                self.beak_until = t + 900.0;
                let dir = if self.front() {
                    if self.chance() < 0.5 { -1.0 } else { 1.0 }
                } else if self.flipped() {
                    -1.0
                } else {
                    1.0
                };
                self.smoke.exhale = Some((t + 850.0, dir, 0.0));
                if self.smoke.effect == Some("RINGPRO") {
                    self.smoke.exhale = Some((t + 250.0, dir, 0.0));
                    self.after(t, 250.0, Later::Ring(3.0, 12.0, dir));
                    self.after(t, 650.0, Later::Ring(1.4, 34.0, dir));
                    if self.chance() < 0.4 {
                        self.after(t, 1100.0, Later::Ring(1.0, 40.0, dir));
                    }
                }
                let joint = self.smoke.using.is_some() && self.items.mouth.is_some_and(|m| JOINTS.contains(&m));
                if joint && self.smoke.high {
                    self.smoke.stoned_until = t + 120000.0;
                    if self.smoke.munchies_until < t {
                        self.after(t, 7000.0, Later::Munchies);
                    }
                }
                if self.smoke.effect != Some("RINGPRO") && self.chance() < 0.35 {
                    self.after(t, 950.0, Later::Ring(2.0, 14.0, dir));
                }
            }
            Later::Ring(r, speed, dir) => {
                let life = if r == 2.0 && speed == 14.0 { 1.0 } else { 1.2 };
                let vy = if life == 1.0 { -18.0 } else { -10.0 };
                self.particles.push(Particle {
                    kind: Kind::Ring,
                    x: mx + dir * 3.0,
                    y: my - 2.0,
                    vx: dir * speed,
                    vy,
                    life,
                    r,
                    ..Default::default()
                });
            }
            Later::Munchies => self.smoke.munchies_until = t + 30000.0,
            Later::VapeCloud => {
                self.beak_until = t + 700.0;
                let xxl = self.items.mouth == Some("VAPEXXL");
                let big = if xxl { 1.7 } else { 1.0 };
                let fruit = self.items.mouth == Some("FRUITVAPE");
                for i in 0..(if xxl { 28 } else { 14 }) {
                    let (x, y) = (mx + self.rand(-6.0, 6.0), my + self.rand(-4.0, 4.0));
                    let (vx, vy) = (self.rand(-55.0, 55.0) * k * big, self.rand(-45.0, -5.0) * k * big);
                    let (r, grow) = (self.rand(3.0, 6.0) * k * big, self.rand(10.0, 18.0) * k * big);
                    let color = if fruit { FRUIT_TINTS[i % 4] } else { [0, 0, 0] };
                    self.particles.push(Particle { kind: Kind::Cloud, x, y, vx, vy, life: 1.0, r, grow, color, ..Default::default() });
                }
                if self.chance() < 0.18 {
                    self.after(t, 700.0, Later::Cough);
                }
            }
            Later::Cough => {
                self.react("startle", t);
                for _ in 0..4 {
                    let (vx, vy) = (self.rand(-80.0, 80.0), self.rand(-40.0, 10.0));
                    self.particles.push(Particle { kind: Kind::Cloud, x: mx, y: my, vx, vy, life: 0.7, r: 2.0, grow: 8.0, ..Default::default() });
                }
            }
            Later::NoseSpray => {
                self.react("startle", t);
                for i in 0..10 {
                    let (x, y) = (mx + self.rand(-14.0, 14.0), my - self.rand(4.0, 22.0));
                    let color = if i % 2 == 1 { [0x7f, 0xd3, 0xff] } else { [255, 255, 255] };
                    self.particles.push(Particle { kind: Kind::Glint, x, y, life: 1.0, color, ..Default::default() });
                }
                self.squash(1.08, 0.92, 120.0, t);
                self.after(t, 140.0, Later::Squash(0.94, 1.06, 120.0));
                self.after(t, 280.0, Later::Squash(1.05, 0.95, 120.0));
            }
            Later::ShishaCloud => {
                self.beak_until = t + 900.0;
                for _ in 0..16 {
                    let (x, y) = (mx + self.rand(-6.0, 6.0), my + self.rand(-4.0, 4.0));
                    let (vx, vy) = (self.rand(-60.0, 60.0) * k, self.rand(-50.0, -5.0) * k);
                    let (r, grow) = (self.rand(3.0, 7.0) * k, self.rand(12.0, 20.0) * k);
                    self.particles.push(Particle { kind: Kind::Cloud, x, y, vx, vy, life: 1.0, r, grow, ..Default::default() });
                }
            }
            Later::MouthStar => {
                let (x, y) = (mx + self.rand(-8.0, 12.0), my + self.rand(-4.0, 2.0));
                self.spawn(Kind::Star, x, y);
            }
            Later::CalmDown => {
                if self.on_ground && !self.dragging {
                    self.action = None;
                    self.use_mouth_item(t);
                }
            }
            Later::CigReset => self.items.cig_left = 9.0,
            Later::RelightExhale if self.action == Some("relight") => {
                self.beak_until = t + 800.0;
                let dir = if self.chance() < 0.5 { -1.0 } else { 1.0 };
                self.smoke.exhale = Some((t + 700.0, dir, 0.0));
            }
            _ => {}
        }
    }

    /// jedes Bild: Zigarette brennt ab, von selbst ziehen, Rauchfäden, Asche, Dampf, Ausatmen, Effekte
    pub(super) fn update_mouth(&mut self, dt: f64, t: f64) {
        self.update_exhale(dt, t);
        self.update_effects(dt, t);
        // Zigarette: brennt ab (ca. 6 Minuten), dann ausdrücken und eine neue anzünden
        if self.smoke.cig_item != self.items.mouth {
            self.smoke.cig_item = self.items.mouth;
            self.items.cig_left = 9.0;
        }
        let Some(item) = self.items.mouth else { return };
        if item == "CIGARETTE" && self.state != State::Sleep {
            if !self.smoke.burn {
                self.items.cig_left = 9.0;
            } else {
                if !(self.action == Some("relight") && self.acting(t)) {
                    self.items.cig_left -= dt / 40.0;
                }
                if self.items.cig_left <= 0.5 && !self.dragging && self.on_ground && !self.acting(t) && !self.mouth_using(t) && !self.is_typing(t) {
                    self.relight(t);
                }
            }
        }
        if self.hard_save() || self.state != State::Idle || self.acting(t) || self.is_typing(t) {
            return;
        }
        if self.smoke.by_itself && !self.calm_now() && self.chance() < dt / 40.0 * self.smoke.rate {
            self.use_mouth_item(t);
        }
        let tip = self.mouth_tip(t);
        if item == "ROLLIE" && self.chance() < dt / 12.0 {
            let (x, vx) = (tip.0 - self.rand(4.0, 14.0), self.rand(-6.0, 6.0));
            self.particles.push(Particle {
                kind: Kind::Crumb,
                x,
                y: tip.1 + 2.0,
                vx,
                vy: 6.0,
                life: 1.0,
                color: [0x8a, 0x5a, 0x30],
                ..Default::default()
            });
        }
        if SMOKES.contains(&item) && self.fig.anchor("mouth").is_some() {
            self.emit_wisps(dt, tip);
        }
        let ashtray = self.items.buddy == Some("ASHTRAY");
        if SMOKES.contains(&item) && item != "PIPE" && item != "JOINT" && self.chance() < dt / if ashtray { 18.0 } else { 25.0 } {
            for i in 0..(if ashtray { 3 } else { 1 }) {
                let vx = self.ash_vx(tip) + self.rand(-4.0, 4.0);
                let color = if i > 0 { [0x6e, 0x6e, 0x76] } else { [0x9a, 0x9a, 0xa2] };
                self.particles.push(Particle { kind: Kind::Crumb, x: tip.0, y: tip.1 + 2.0, vx, vy: 10.0, life: 1.4, color, ..Default::default() });
            }
        }
        if VAPES.contains(&item) && self.chance() < dt * 0.8 {
            let (vx, vy, seed) = (self.rand(-4.0, 4.0), self.rand(-20.0, -12.0), self.rand(0.0, 6.0));
            self.particles.push(Particle { kind: Kind::Smoke, x: tip.0, y: tip.1, vx, vy, life: 0.8, seed, ..Default::default() });
        }
    }

    /// ausdrücken (Funken, Kippe in den Aschenbecher) und neu anzünden
    fn relight(&mut self, t: f64) {
        self.start_action("relight", t);
        let tip = self.mouth_tip(t);
        for i in 0..4 {
            let (vx, vy) = (self.rand(-25.0, 25.0), self.rand(-40.0, 0.0));
            let color = if i % 2 == 1 { [0xff, 0x7a, 0x1a] } else { [0x8a, 0x8a, 0x90] };
            self.particles.push(Particle { kind: Kind::Crumb, x: tip.0, y: tip.1, vx, vy, life: 1.0, color, ..Default::default() });
        }
        if self.items.buddy == Some("ASHTRAY") {
            self.items.butts = (self.items.butts + 1).min(5);
        } else {
            let vx = self.rand(-10.0, 10.0);
            self.particles.push(Particle {
                kind: Kind::Crumb,
                x: tip.0,
                y: tip.1,
                vx,
                vy: 20.0,
                life: 1.6,
                color: [0xe8, 0xa0, 0x66],
                ..Default::default()
            });
        }
        self.after(t, 1400.0, Later::CigReset);
        self.after(t, 2700.0, Later::RelightExhale);
    }

    /// Asche: mit Aschenbecher genau hinein
    fn ash_vx(&mut self, tip: (f64, f64)) -> f64 {
        if self.items.buddy != Some("ASHTRAY") {
            return self.rand(-5.0, 5.0);
        }
        let w = self.fig.width as f64;
        let col = w + 6.0;
        let tx = self.x + if self.flipped() { w - 1.0 - col } else { col } * self.scale;
        let fall = (self.y + self.dh - 2.0 * self.scale * self.fig.pm as f64 - tip.1).max(10.0);
        let time = (-10.0 + (100.0 + 2.0 * 380.0 * fall).sqrt()) / 380.0;
        (tx - tip.0) / time.max(0.15)
    }

    fn emit_wisps(&mut self, dt: f64, tip: (f64, f64)) {
        let px = (2.0 * self.opt.size.min(1.5)).round().max(1.0);
        let item = self.items.mouth.unwrap_or("");
        let color = match item {
            "GOLDJOINT" => [0xf2, 0xcf, 0x63],
            "DIAMONDCIG" => [0xe8, 0xf8, 0xff],
            _ => [0x94, 0x94, 0x94],
        };
        let lines: &[u8] = if item == "CIGARXXL" { &[0, 1, 0, 1] } else { &[0, 1] };
        if item == "DIAMONDCIG" && self.chance() < dt * 3.0 {
            let (x, y) = (tip.0 + self.rand(-6.0, 6.0), tip.1 - self.rand(4.0, 20.0));
            self.particles.push(Particle { kind: Kind::Glint, x, y, life: 1.0, color: [255, 255, 255], ..Default::default() });
        }
        if item == "GOLDJOINT" && self.chance() < dt * 2.0 {
            let (x, y, seed) = (tip.0 + self.rand(-4.0, 4.0), tip.1 - self.rand(2.0, 12.0), self.rand(0.0, 6.0));
            self.particles.push(Particle { kind: Kind::Gold, x, y, vy: -8.0, life: 1.0, seed, ..Default::default() });
        }
        self.smoke.wisp_acc += dt * 18.0;
        let count = self.smoke.wisp_acc.floor();
        self.smoke.wisp_acc -= count;
        let count = count as usize;
        for i in 0..count {
            let age = i as f64 / count.max(1) as f64 * dt;
            for (n, &line) in lines.iter().enumerate() {
                let spread = if n >= 2 { if line == 1 { px * 3.0 } else { -px * 2.0 } } else { 0.0 };
                let x0 = tip.0 + if line == 1 { px * 1.5 } else { -px * 0.5 } + spread;
                self.particles.push(Particle {
                    kind: Kind::Wisp,
                    x: x0,
                    y: tip.1 - px,
                    x0,
                    y0: tip.1 - px,
                    age,
                    shape: line,
                    life: 1.0 - age * 0.7,
                    px,
                    color,
                    ..Default::default()
                });
            }
        }
    }

    fn update_exhale(&mut self, dt: f64, t: f64) {
        let Some((until, dir, acc)) = self.smoke.exhale else { return };
        if t > until {
            self.smoke.exhale = None;
            return;
        }
        let (mx, my) = self.mouth();
        let k = self.opt.size.max(0.6);
        let left = (until - t) / 850.0;
        let mut acc = acc + dt * 34.0;
        while acc >= 1.0 {
            acc -= 1.0;
            let y = my + self.rand(-1.0, 1.0);
            let vx = dir * (30.0 + 50.0 * left) * k + self.rand(-6.0, 6.0);
            let (vy, seed) = (self.rand(-10.0, -2.0) * k, self.rand(0.0, 6.0));
            let big = 1.4 + (1.0 - left) * 1.2;
            self.particles.push(Particle {
                kind: Kind::Smoke,
                x: mx + dir * 2.0,
                y,
                vx,
                vy,
                life: 1.0,
                seed,
                big,
                exhaled: true,
                ..Default::default()
            });
        }
        self.smoke.exhale = Some((until, dir, acc));
    }

    /// Effekte rundherum (Flammen, Goldstaub, Glitzer, Diamanten, Kristalle, Schnee, Atem, Lichtkugeln, Rauch)
    fn update_effects(&mut self, dt: f64, t: f64) {
        if self.hard_save() || self.dnd(t) {
            return;
        }
        let moving = !self.on_ground || self.dragging || self.sliding || self.walk_to.is_some();
        let (x, y, dw, dh) = (self.x, self.y, self.dw, self.dh);
        let k = self.opt.size.max(0.6);
        let Some(fx) = self.smoke.effect else {
            self.crown_sparkle(dt);
            return;
        };
        let around = |p: &mut Pet| (x + dw * p.rand(-0.1, 1.1), y + dh * p.rand(-0.1, 0.95));
        match fx {
            "FIREAURA" => {
                self.smoke.fx_acc += dt * if moving { 45.0 } else { 24.0 };
                while self.smoke.fx_acc >= 1.0 {
                    self.smoke.fx_acc -= 1.0;
                    let side = if self.chance() < 0.5 { self.rand(0.0, 0.25) } else { self.rand(0.75, 1.0) };
                    let (py, vx, vy, seed) =
                        (y + dh * self.rand(0.55, 1.0), self.rand(-8.0, 8.0), self.rand(-70.0, -40.0) * k, self.rand(0.0, std::f64::consts::TAU));
                    self.particles.push(Particle { kind: Kind::Flame, x: x + dw * side, y: py, vx, vy, life: 1.0, seed, ..Default::default() });
                }
            }
            "GOLDDUST" if self.chance() < dt * if moving { 24.0 } else { 12.0 } => {
                let (px, _) = around(self);
                let (py, vx, vy, seed) = (y + dh * self.rand(-0.2, 0.3), self.rand(-6.0, 6.0), self.rand(12.0, 26.0), self.rand(0.0, 6.0));
                self.particles.push(Particle { kind: Kind::Gold, x: px, y: py, vx, vy, life: 1.0, seed, ..Default::default() });
            }
            "GLITTER" if self.chance() < dt * 9.0 => {
                let (px, py) = (x + dw * self.rand(0.15, 0.85), y + dh * self.rand(0.15, 0.85));
                self.particles.push(Particle { kind: Kind::Glint, x: px, y: py, life: 1.0, color: [255, 255, 255], ..Default::default() });
            }
            "DIAMOND" if self.chance() < dt * 3.0 => {
                let (px, py) = around(self);
                self.particles.push(Particle { kind: Kind::Diamond, x: px, y: py, vy: -4.0, life: 1.0, ..Default::default() });
            }
            "CRYSTALS" if self.chance() < dt * 1.2 => {
                let (px, py) = around(self);
                let (vx, vy, seed) = (self.rand(-5.0, 5.0), self.rand(-10.0, -4.0), self.rand(0.0, 6.0));
                self.particles.push(Particle { kind: Kind::Crystal, x: px, y: py, vx, vy, life: 1.0, seed, ..Default::default() });
            }
            "SNOWAROUND" if self.chance() < dt * 5.0 => {
                let (px, py) = (x + dw * self.rand(-0.2, 1.2), y - self.rand(5.0, 25.0) * k);
                let (vx, vy) = (self.rand(-8.0, 8.0), self.rand(18.0, 30.0));
                self.particles.push(Particle { kind: Kind::Snow, x: px, y: py, vx, vy, life: 1.0, ..Default::default() });
            }
            "FROSTFLOOR" if self.chance() < dt * 5.0 => {
                let (px, py) = (x + dw * self.rand(-0.15, 1.15), y + dh - self.rand(0.0, 3.0));
                self.particles.push(Particle { kind: Kind::Glint, x: px, y: py, life: 1.0, color: [0xcf, 0xe9, 0xff], ..Default::default() });
            }
            "BREATH" if self.chance() < dt * 0.25 && self.state != State::Sleep => {
                let (mx, my) = self.mouth();
                let dir = if self.flipped() { -1.0 } else { 1.0 };
                for _ in 0..4 {
                    let (vx, vy, seed) = (dir * self.rand(8.0, 16.0), self.rand(-6.0, -2.0), self.rand(0.0, 6.0));
                    self.particles.push(Particle {
                        kind: Kind::Smoke,
                        x: mx + dir * 3.0,
                        y: my,
                        vx,
                        vy,
                        life: 0.8,
                        seed,
                        big: 1.2,
                        ..Default::default()
                    });
                }
            }
            "BOKEH" if self.chance() < dt => {
                let (px, py) = around(self);
                let (vx, vy, r) = (self.rand(-3.0, 3.0), self.rand(-6.0, -2.0), self.rand(3.0, 7.0) * self.opt.size.max(0.7));
                let hue = [45.0, 200.0, 320.0][(self.chance() * 3.0) as usize % 3];
                self.particles.push(Particle { kind: Kind::Bokeh, x: px, y: py, vx, vy, life: 1.0, r, grow: hue, ..Default::default() });
            }
            "SMOKEAURA" if self.chance() < dt * 3.0 => {
                let side = self.chance();
                let px = if side < 0.4 {
                    x + self.rand(-4.0, 6.0)
                } else if side < 0.8 {
                    x + dw + self.rand(-6.0, 4.0)
                } else {
                    x + dw * self.rand(0.2, 0.8)
                };
                let (py, vx, vy, seed) = (y + dh * self.rand(0.3, 1.0), self.rand(-4.0, 4.0), self.rand(-12.0, -6.0), self.rand(0.0, 6.0));
                self.particles.push(Particle { kind: Kind::Smoke, x: px, y: py, vx, vy, life: 1.0, seed, big: 1.8, ..Default::default() });
            }
            _ => {}
        }
        self.crown_sparkle(dt);
    }

    /// Goldkrone & Co. funkeln, goldener Zahnstocher auch
    fn crown_sparkle(&mut self, dt: f64) {
        if self.items.mouth == Some("GOLDPICK") && self.chance() < dt * 0.5 {
            let (mx, my) = self.mouth();
            let (x, y) = (mx + self.rand(0.0, 12.0), my + self.rand(-4.0, 2.0));
            self.spawn(Kind::Star, x, y);
        }
        if matches!(self.items.hat, Some("GOLDCROWN" | "SIMPLECROWN")) && self.chance() < dt * 0.7 {
            let (x, y) = (self.x + self.dw / 2.0 + self.rand(-self.dw * 0.25, self.dw * 0.25), self.y + self.rand(-4.0, self.dh * 0.15));
            self.spawn(Kind::Star, x, y);
        }
    }
}
