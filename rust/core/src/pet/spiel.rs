//! Spielen (wie `06-bewegung.js` und `updateCatch`): Ball (hochspielen, festhalten, werfen, Kopfball, jagen,
//! zurückbringen), Korbwerfen mit Spielstand, Anschleichen an den ruhenden Zeiger, Fangen spielen.

use super::{GRAVITY, Kind, Pet, State};

#[derive(Clone, Debug, Default)]
pub struct Ball {
    pub on: bool,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    /// die Figur trägt ihn nach Hause
    pub carried: bool,
    /// mit der Maus festgehalten
    pub held: bool,
    last_touch: f64,
    kick_cool: f64,
    juggles: u32,
    /// zuletzt gespielt von der Figur (für den Korb)
    by_pet: bool,
    grab: (f64, f64, bool),
    trail: Vec<(f64, f64, f64)>,
}

/// Korb am Rand, Spielstand Du : Figur
#[derive(Clone, Debug, Default)]
pub struct Hoop {
    pub on: bool,
    /// 1 = rechts, −1 = links
    pub side: f64,
    pub you: u32,
    pub pet: u32,
    pub flash_until: f64,
    pub flash_text: &'static str,
}

#[derive(Clone, Debug, Default)]
pub struct Spiel {
    pub ball: Ball,
    pub hoop: Hoop,
    /// „Fangen spielen“ an
    pub catch_on: bool,
    catch_cool: f64,
    sneak: bool,
    pounce_cool: f64,
    return_home_at: f64,
    /// das Fenster soll breit werden (Ball an) oder wieder klein
    pub want_wide: Option<bool>,
    /// Name der Figur für den Spielstand
    pub pet_name: String,
    /// Schere, Stein, Papier: läuft gerade eine Runde
    pub rps: Option<Rps>,
    /// Wetter-Spiel läuft
    pub wetter: Option<super::wetterspiel::Wetter>,
}

/// Schere, Stein, Papier (wie `playRps`): 0 = Schere, 1 = Stein, 2 = Papier
#[derive(Clone, Debug)]
pub struct Rps {
    pub you: u8,
    pub pet: u8,
    /// 1 = du gewinnst, -1 = Figur gewinnt, 0 = unentschieden
    pub result: i8,
    pub start: f64,
    reacted: bool,
}

/// wer gewinnt: 1 = `you`, -1 = `pet`, 0 = gleich
pub fn rps_result(you: u8, pet: u8) -> i8 {
    if you == pet {
        0
    } else if (you + 2) % 3 == pet {
        // Schere schlägt Papier, Stein schlägt Schere, Papier schlägt Stein
        1
    } else {
        -1
    }
}

/// Korb: Mitte, Höhe des Rings, halbe Breite, Maßstab
pub struct HoopPos {
    pub x: f64,
    pub y: f64,
    pub half: f64,
    pub k: f64,
}

impl Pet {
    pub fn ball_r(&self) -> f64 {
        (11.0 * self.opt.size.max(0.6)).round().max(7.0)
    }
    /// sichtbarer Bereich: der Ball bleibt im breiten Fenster-Streifen
    fn ball_ceil(&self) -> f64 {
        let (_, wide_h) = crate::screen::wide_size(self.opt.size, self.area_w);
        (self.area_h - wide_h).max(0.0) + self.ball_r()
    }
    pub fn ball_floor(&self) -> f64 {
        self.bottom_y() + self.dh - self.ball_r()
    }
    pub fn hoop_pos(&self) -> HoopPos {
        let k = self.opt.size.max(0.6);
        let x = if self.spiel.hoop.side > 0.0 { self.area_w - 90.0 * k } else { 90.0 * k };
        let y = (self.ball_ceil() + 70.0 * k).max(self.ball_floor() - 230.0 * k);
        HoopPos { x, y, half: 26.0 * k, k }
    }
    /// Spielen gerade wichtiger als alles andere (Ball liegt draußen)
    pub fn ball_on(&self) -> bool {
        self.spiel.ball.on
    }
    /// Maus hält gerade etwas fest (Figur oder Ball)
    pub fn holding(&self) -> bool {
        self.wetter_dragging() || self.dragging || self.spiel.ball.held
    }

    /// erzwungen laufen (auch wenn „Läuft herum“ aus ist): Heimweg, Anschleichen, Ball
    pub(super) fn walk_to_forced(&mut self, x: f64, how: &str) {
        self.walk_to = Some(x.clamp(self.edge(), (self.area_w - self.dw - self.edge()).max(self.edge())));
        self.walk_forced = true;
        self.walk_run = how == "run";
        self.walk_slow = how == "slow";
    }

    /// im Bogen zu einem Punkt springen (wie `launchTo`)
    pub(super) fn launch_to(&mut self, x: f64, y: f64, t: f64) {
        let k = self.opt.size.max(0.4);
        let g = GRAVITY * k;
        let peak = self.y.min(y) - 40.0 * self.opt.size.max(0.6);
        let up = (2.0 * g * (self.y - peak).max(1.0)).sqrt();
        let down = (2.0 * (y - peak).max(1.0) / g).sqrt();
        let time = up / g + down;
        self.vy = -up / k;
        self.vx = (x - self.x) / time;
        self.on_ground = false;
        self.walk_to = None;
        self.fall_start_y = None;
        self.squash(0.85, 1.18, 180.0, t);
    }

    // ---------- Ball ----------

    pub fn toggle_ball(&mut self, t: f64) {
        if self.spiel.ball.on {
            self.stop_ball(t);
            return;
        }
        if self.perched() {
            self.release_perch();
            self.on_ground = false;
        }
        let side = if self.x + self.dw / 2.0 < self.area_w / 2.0 { 1.0 } else { -1.0 };
        let k = self.opt.size.max(0.6);
        self.spiel.ball = super::spiel::Ball {
            on: true,
            x: self.x + self.dw / 2.0 + side * 160.0 * k,
            y: self.y - 60.0,
            vx: -side * 60.0,
            last_touch: t,
            ..Default::default()
        };
        self.spiel.want_wide = Some(true);
        self.last_activity = t;
        if self.state == State::Sleep {
            self.state = State::Idle;
        }
    }

    pub fn stop_ball(&mut self, t: f64) {
        let b = &mut self.spiel.ball;
        b.on = false;
        b.carried = false;
        b.held = false;
        self.spiel.hoop.on = false;
        self.spiel.want_wide = Some(false);
        self.stop_walk();
        self.spiel.return_home_at = t + 1500.0;
    }

    /// Korbwerfen: Korb auf der freien Seite
    pub fn start_hoop(&mut self, t: f64) {
        if !self.spiel.ball.on {
            self.toggle_ball(t);
        }
        let side = if self.x + self.dw / 2.0 < self.area_w / 2.0 { 1.0 } else { -1.0 };
        self.spiel.hoop = Hoop { on: true, side, ..Hoop::default() };
        self.spiel.ball.last_touch = t;
    }

    pub fn over_ball(&self, x: f64, y: f64) -> bool {
        let b = &self.spiel.ball;
        b.on && !b.carried && (x - b.x).hypot(y - b.y) < self.ball_r() + 8.0
    }

    /// Klick auf den Ball: hochspielen (in der Luft weiter hochhalten zählt mit)
    fn bounce_ball_from(&mut self, x: f64, t: f64) {
        self.stat("ball");
        let floor = self.ball_floor();
        let (vx, vy) = (self.rand(-60.0, 60.0), self.rand(620.0, 760.0));
        let b = &mut self.spiel.ball;
        b.by_pet = false;
        b.juggles = if b.y < floor - 3.0 { b.juggles + 1 } else { 1 };
        b.vx = (b.x - x) * 6.0 + vx;
        b.vy = -vy;
        b.last_touch = t;
        let (bx, by, juggles) = (b.x, b.y, b.juggles);
        self.mood_ping("ball-user", 3.0, 10000.0, t);
        if juggles > 1 {
            self.spawn(Kind::Star, bx, by);
        }
        // fünfmal in der Luft gehalten: die Figur jubelt
        if juggles % 5 == 0 {
            self.react("cheer", t);
            for _ in 0..10 {
                let (x, y) = (bx + self.rand(-30.0, 30.0), by - self.rand(0.0, 30.0));
                self.spawn(Kind::Confetti, x, y);
            }
        }
    }

    /// Ball festhalten (oder bei Klick hochspielen); `true`, wenn er getroffen wurde
    pub(super) fn grab_ball(&mut self, x: f64, y: f64, t: f64) -> bool {
        if !self.over_ball(x, y) {
            return false;
        }
        let b = &mut self.spiel.ball;
        b.held = true;
        b.carried = false;
        b.grab = (x, y, false);
        b.trail = vec![(x, y, t)];
        self.stop_walk();
        true
    }

    fn move_held_ball(&mut self, x: f64, y: f64, t: f64) {
        let (r, ceil, floor, w) = (self.ball_r(), self.ball_ceil(), self.ball_floor(), self.area_w);
        let b = &mut self.spiel.ball;
        b.x = x.clamp(r, (w - r).max(r));
        b.y = y.clamp(ceil, floor.max(ceil));
        b.trail.push((x, y, t));
        if b.trail.len() > 6 {
            b.trail.remove(0);
        }
        if (x - b.grab.0).abs() + (y - b.grab.1).abs() > 6.0 {
            b.grab.2 = true;
        }
        b.last_touch = t;
    }

    fn release_ball(&mut self, x: f64, t: f64) {
        self.spiel.ball.held = false;
        self.spiel.ball.by_pet = false;
        self.hover_since = 0.0;
        if !self.spiel.ball.grab.2 {
            self.bounce_ball_from(x, t);
            return;
        }
        let b = &mut self.spiel.ball;
        let (first, last) = (b.trail[0], *b.trail.last().unwrap_or(&b.trail[0]));
        let span = (last.2 - first.2) / 1000.0;
        if span > 0.01 && t - last.2 < 90.0 {
            b.vx = ((last.0 - first.0) / span).clamp(-1600.0, 1600.0);
            b.vy = ((last.1 - first.1) / span).clamp(-1500.0, 1500.0);
        } else {
            b.vx = 0.0;
            b.vy = 0.0;
        }
        b.juggles = 0;
        self.mood_ping("ball-user", 3.0, 10000.0, t);
    }

    /// Maus bewegt / losgelassen, während der Ball festgehalten wird; `true`, wenn der Ball es war
    pub(super) fn ball_pointer_move(&mut self, x: f64, y: f64, t: f64) -> bool {
        if !self.spiel.ball.held {
            return false;
        }
        self.move_held_ball(x, y, t);
        true
    }
    pub(super) fn ball_pointer_up(&mut self, t: f64) -> bool {
        if !self.spiel.ball.held {
            return false;
        }
        let x = self.cursor.map_or(self.spiel.ball.x, |c| c.0);
        self.release_ball(x, t);
        true
    }

    pub(super) fn update_ball(&mut self, dt: f64, t: f64) {
        if !self.spiel.ball.on {
            return;
        }
        let r = self.ball_r();
        if self.spiel.ball.carried {
            // trägt den Ball nach Hause und lässt ihn dort fallen
            let (bx, by) = (self.x + self.dw / 2.0, self.y - r - 2.0);
            let arrived = self.walk_to.is_none();
            let vx = self.rand(-160.0, 160.0);
            let b = &mut self.spiel.ball;
            b.x = bx;
            b.y = by;
            if arrived {
                b.carried = false;
                b.vy = -320.0;
                b.vx = vx;
                self.happy_until = t + 1200.0;
                self.sparkle(2);
            }
            return;
        }
        let floor = self.ball_floor();
        if self.spiel.ball.held {
            // festgehalten: die Figur schaut zu und reckt sich, wenn der Ball nah über ihr ist
            let (bx, by) = (self.spiel.ball.x, self.spiel.ball.y);
            self.look_target = Some((bx, by, t + 300.0));
            if (bx - (self.x + self.dw / 2.0)).abs() < self.dw && by < self.y && self.y - by < self.dh * 2.0 && self.hover_since == 0.0 {
                self.hover_since = t - 900.0;
            }
            return;
        }
        let (ceil, w) = (self.ball_ceil(), self.area_w);
        let b = &mut self.spiel.ball;
        b.vy += 1500.0 * dt;
        let prev_y = b.y;
        b.x += b.vx * dt;
        b.y += b.vy * dt;
        if self.spiel.hoop.on {
            self.check_hoop(prev_y, r, t);
        }
        let b = &mut self.spiel.ball;
        if b.y > floor {
            b.y = floor;
            b.vy = if b.vy > 140.0 { -b.vy * 0.55 } else { 0.0 };
            b.vx *= (-1.6 * dt).exp();
            b.juggles = 0;
        }
        if b.x < r {
            b.x = r;
            b.vx = b.vx.abs() * 0.7;
        }
        if b.x > w - r {
            b.x = w - r;
            b.vx = -b.vx.abs() * 0.7;
        }
        if b.y < ceil {
            b.y = ceil;
            b.vy = b.vy.abs() * 0.5;
        }
        // Kopfball: fällt der Ball auf ihren Kopf, köpft sie ihn wieder hoch
        let head_y = self.y + self.dh * 0.15;
        let (bx, by, bvy) = (self.spiel.ball.x, self.spiel.ball.y, self.spiel.ball.vy);
        if bvy > 0.0
            && self.on_ground
            && t > self.spiel.ball.kick_cool
            && (bx - (self.x + self.dw / 2.0)).abs() < self.dw * 0.5
            && by + r > head_y - 4.0
            && by < head_y + self.dh * 0.3
        {
            let (vy, vx) = (self.rand(480.0, 640.0), self.rand(-120.0, 120.0));
            let b = &mut self.spiel.ball;
            b.kick_cool = t + 350.0;
            b.y = head_y - r - 4.0;
            b.vy = -vy;
            b.vx += vx;
            let (bx, by) = (b.x, b.y);
            self.squash(0.85, 1.15, 140.0, t);
            self.happy_until = t + 600.0;
            self.spawn(Kind::Star, bx, by);
            self.mood_ping("ball", 2.0, 15000.0, t);
            return;
        }
        // keiner spielt mehr
        if t - self.spiel.ball.last_touch > if self.spiel.hoop.on { 180000.0 } else { 60000.0 } {
            self.stop_ball(t);
            return;
        }
        // die Figur jagt den Ball
        if self.dragging || self.state == State::Sleep || self.dnd(t) || !self.on_ground || self.priority_acting(t) {
            return;
        }
        let (bx, by, bvx) = (self.spiel.ball.x, self.spiel.ball.y, self.spiel.ball.vx);
        let d = bx - (self.x + self.dw / 2.0);
        let low = by > floor - self.dh * 0.8;
        if d.abs() < self.dw * 0.55 && low && t > self.spiel.ball.kick_cool {
            self.spiel.ball.kick_cool = t + 700.0;
            self.stop_walk();
            if self.chance() < 0.25 && (self.x - self.home_x).abs() > 150.0 {
                // zurückbringen
                self.spiel.ball.carried = true;
                let home = self.home_x;
                self.walk_to_forced(home, "");
            } else if self.spiel.hoop.on && self.chance() < 0.55 {
                // auf den Korb werfen: Wurfbahn ausrechnen, mit etwas Ungenauigkeit
                let h = self.hoop_pos();
                let time = self.rand(0.85, 1.1);
                let tx = h.x + self.rand(-1.0, 1.0) * h.half * 0.9;
                let ty = h.y - r * 1.5;
                let b = &mut self.spiel.ball;
                b.vx = (tx - b.x) / time;
                b.vy = (ty - b.y - 0.5 * 1500.0 * time * time) / time;
                b.by_pet = true;
                self.squash(0.88, 1.14, 140.0, t);
                self.stat("ball");
            } else {
                let dir = if d != 0.0 {
                    d.signum()
                } else if self.chance() < 0.5 {
                    -1.0
                } else {
                    1.0
                };
                let (vx, vy) = (dir * self.rand(260.0, 520.0) * self.opt.size.max(0.7), self.rand(250.0, 520.0));
                let b = &mut self.spiel.ball;
                b.by_pet = true;
                b.vx = vx;
                b.vy = -vy;
                self.squash(0.9, 1.1, 120.0, t);
                self.happy_until = t + 500.0;
                self.mood_ping("ball", 2.0, 15000.0, t);
                self.stat("ball");
            }
            return;
        }
        if d.abs() > self.dw * 0.4 && bvx.abs() < 900.0 {
            self.walk_to_forced(bx - self.dw / 2.0, "run");
        }
    }

    fn check_hoop(&mut self, prev_y: f64, r: f64, t: f64) {
        let h = self.hoop_pos();
        let b = &self.spiel.ball;
        // Treffer: von oben durch den Ring
        if b.vy > 0.0 && prev_y < h.y && b.y >= h.y && (b.x - h.x).abs() < h.half - r * 0.5 {
            let by_pet = b.by_pet;
            if by_pet {
                self.spiel.hoop.pet += 1;
            } else {
                self.spiel.hoop.you += 1;
                self.stat("koerbe");
            }
            self.spiel.hoop.flash_until = t + 1400.0;
            self.spiel.hoop.flash_text = if by_pet { "Korb für Buddy!" } else { "Korb!" };
            self.spiel.ball.vx *= 0.3;
            for _ in 0..18 {
                let (x, y) = (h.x + self.rand(-20.0, 20.0), h.y - self.rand(0.0, 20.0));
                self.spawn(Kind::Confetti, x, y);
            }
            if by_pet {
                self.react("cheer", t);
            } else {
                self.happy_until = t + 1500.0;
                self.sparkle(4);
                self.mood_ping("korb", 4.0, 8000.0, t);
            }
            self.spiel.ball.last_touch = t;
            return;
        }
        // Ring-Enden: abprallen
        let b = &mut self.spiel.ball;
        for ex in [h.x - h.half, h.x + h.half] {
            let (dx, dy) = (b.x - ex, b.y - h.y);
            let d = dx.hypot(dy);
            if d < r && d > 0.0 {
                b.x = ex + dx / d * r;
                b.y = h.y + dy / d * r;
                let dot = b.vx * (dx / d) + b.vy * (dy / d);
                if dot < 0.0 {
                    b.vx -= 1.6 * dot * (dx / d);
                    b.vy -= 1.6 * dot * (dy / d);
                }
            }
        }
        // Brett hinter dem Korb
        let side = self.spiel.hoop.side;
        let bx = h.x + side * (h.half + 4.0 * h.k);
        if b.y > h.y - 60.0 * h.k && b.y < h.y + 6.0 * h.k && (b.x - bx).abs() < r && b.vx.signum() == side && b.vx != 0.0 {
            b.vx = -b.vx * 0.6;
            b.x = bx - side * r;
        }
    }

    // ---------- Anschleichen, Fangen, Heimweg ----------

    /// Zeiger ruht in der Nähe am Boden: anschleichen und draufspringen
    pub(super) fn update_pounce(&mut self, dt: f64, t: f64) {
        let cursor = self.cursor;
        if self.hard_save() || self.dnd(t) || self.state != State::Idle || !self.on_ground || self.spiel.ball.on || self.dragging || cursor.is_none()
        {
            if self.spiel.sneak {
                self.spiel.sneak = false;
                self.stop_walk();
            }
            return;
        }
        let (cx, cy) = cursor.unwrap_or_default();
        let mid = self.x + self.dw / 2.0;
        let near = cy > self.y - 40.0 && cy < self.y + self.dh + 30.0;
        let still = t - self.last_cursor_move > 1500.0;
        let d = cx - mid;
        if !self.spiel.sneak {
            if t > self.spiel.pounce_cool
                && still
                && near
                && d.abs() > self.dw * 1.2
                && d.abs() < 380.0
                && !self.acting(t)
                && self.chance() < dt * 0.5
            {
                self.spiel.sneak = true;
                self.walk_to_forced(cx - self.dw / 2.0 - d.signum() * self.dw * 1.1, "slow");
            }
            return;
        }
        if !still || !near {
            // ertappt: stehen bleiben, später zurück
            self.spiel.sneak = false;
            self.stop_walk();
            self.spiel.return_home_at = t + 2500.0;
            self.spiel.pounce_cool = t + 20000.0;
            return;
        }
        if d.abs() < self.dw * 1.35 {
            self.spiel.sneak = false;
            self.stop_walk();
            let x = (cx - self.dw / 2.0).clamp(self.edge(), (self.area_w - self.dw - self.edge()).max(self.edge()));
            let y = self.ground_y();
            self.launch_to(x, y, t);
            self.happy_until = t + 1400.0;
            self.spiel.pounce_cool = t + 45000.0;
            self.spiel.return_home_at = t + 4500.0;
            self.mood_ping("pounce", 2.0, 60000.0, t);
        }
    }

    /// „Fangen spielen“: rennt dem bewegten Zeiger hinterher, jubelt, wenn er ihn erwischt
    pub(super) fn update_catch(&mut self, t: f64) {
        let Some((cx, cy)) = self.cursor else { return };
        if !self.spiel.catch_on
            || self.hard_save()
            || self.dnd(t)
            || self.calm_now()
            || self.state != State::Idle
            || !self.on_ground
            || self.perched()
            || self.spiel.ball.on
            || self.dragging
        {
            return;
        }
        if self.acting(t) && self.action != Some("catch") {
            return;
        }
        let near = cy > self.y - 160.0 && cy < self.y + self.dh + 40.0;
        let moving = t - self.last_cursor_move < 400.0;
        if self.over(cx, cy) && t > self.spiel.catch_cool && self.walk_to.is_some() {
            // erwischt!
            self.stop_walk();
            self.spiel.catch_cool = t + 3000.0;
            self.react("cheer", t);
            self.mood_ping("catch", 4.0, 15000.0, t);
            return;
        }
        if near && moving && t > self.spiel.catch_cool && (cx - (self.x + self.dw / 2.0)).abs() > self.dw * 0.4 {
            self.walk_to_forced(cx - self.dw / 2.0, "run");
        }
    }

    pub(super) fn set_return_home(&mut self, at: f64) {
        self.spiel.return_home_at = at;
    }

    /// nach Ausflügen (Anschleichen, Ball) wieder an den Stammplatz
    pub(super) fn update_return_home(&mut self, t: f64) {
        let at = self.spiel.return_home_at;
        if at == 0.0 || t < at {
            return;
        }
        if !self.on_ground || self.perched() || self.spiel.ball.on || self.dragging || self.state == State::Sleep || self.walk_to.is_some() {
            return;
        }
        self.spiel.return_home_at = 0.0;
        if (self.x - self.home_x).abs() > 10.0 {
            let home = self.home_x;
            self.walk_to_forced(home, "");
        }
    }
}

impl Pet {
    /// Runde Schere, Stein, Papier zeigen: Faust wippt, dann beide Zeichen und die Reaktion
    pub fn play_rps(&mut self, you: u8, pet: u8, t: f64) {
        if self.state == super::State::Sleep {
            self.state = super::State::Idle;
            self.until = t + 6000.0;
        }
        self.stop_walk();
        self.spiel.rps = Some(Rps { you, pet, result: rps_result(you, pet), start: t, reacted: false });
        self.start_action("rps", t);
    }

    pub(super) fn update_rps(&mut self, t: f64) {
        let Some(r) = self.spiel.rps.as_mut() else { return };
        let since = t - r.start;
        if !r.reacted && since >= 1450.0 {
            r.reacted = true;
            match r.result {
                -1 => self.react("cheer", t),
                1 => {
                    self.start_action("sad", t);
                    self.action_until = t + 1800.0;
                }
                _ => self.start_action("wink", t),
            }
        }
        if since >= 4200.0 {
            self.spiel.rps = None;
        }
    }
}
