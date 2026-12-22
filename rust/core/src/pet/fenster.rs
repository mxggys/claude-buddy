//! Auf Fenstern sitzen (wie `10-fenster.js` und die Fenster-Teile von `11-start.js`): an Fensterkanten
//! loslassen (oben sitzen, seitlich oder unten hängen), auf das aktive Fenster springen, Fenster-Parkour
//! (auf der Kante laufen, von Fenster zu Fenster springen, Beine baumeln lassen, hochklettern),
//! mitfahren, wenn das Fenster bewegt wird, abspringen, wenn es weg ist oder geschüttelt wird.
//!
//! Die Fenster selbst kennt nur das Programm: es gibt sie über [`Desk`] heraus (Lage in DIP,
//! bezogen auf den Arbeitsbereich).

use super::{Kind, Pet, State};

/// Fensterkante, an der die Figur sitzt oder hängt
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Top,
    Left,
    Right,
    Bottom,
}

/// Lage eines Fensters (DIP im Arbeitsbereich)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Perch {
    pub id: u64,
    pub rect: Rect,
    pub side: Side,
    /// Abstand der Figur zur Bezugskante (beim Hängen)
    pub dy: f64,
    /// sitzt mit baumelnden Beinen, klettert gerade hoch
    pub sit: bool,
    pub climbing: bool,
}

/// sichtbare Oberkante eines Fensters, mit den Stücken, die nicht verdeckt sind
#[derive(Clone, Debug, PartialEq)]
pub struct Platform {
    pub id: u64,
    pub rect: Rect,
    pub segs: Vec<(f64, f64)>,
}

/// Was das Programm über die Fenster weiß
pub trait Desk {
    /// Fensterkante dort, wo die Figur (Kasten in DIP) losgelassen wurde
    fn edge_near(&self, x: f64, y: f64, w: f64, h: f64) -> Option<(u64, Rect, Side)>;
    /// freie Oberkante des Vordergrund-Fensters
    fn foreground(&self) -> Option<(u64, Rect)>;
    /// sichtbare Oberkanten aller Fenster (für den Parkour)
    fn platforms(&self) -> Vec<Platform>;
}

#[derive(Clone, Copy, Debug)]
struct Climb {
    id: u64,
    side: Side,
    rect: Rect,
    x: f64,
    y: f64,
    at: f64,
}

#[derive(Default)]
pub struct Fenster {
    pub perch: Option<Perch>,
    /// Fenster, auf das sie gerade springt
    pub jump_target: Option<(u64, Rect)>,
    /// x, an dem der Sprung landen soll (die Flugbahn trifft bei großen Schritten nicht genau)
    jump_x: f64,
    /// Einstellungen: an Fensterkanten loslassen, aufs aktive Fenster springen, Parkour
    pub sit_on_windows: bool,
    pub window_jumps: bool,
    pub parkour_on: bool,
    /// beim Ziehen: Kante unter der Figur (sie zappelt dann nicht)
    pub edge_under: Option<Side>,
    edge_probe_at: f64,
    next_window_jump: f64,
    list: Vec<Platform>,
    list_at: f64,
    next_at: f64,
    step_at: f64,
    leave_at: f64,
    sit_until: f64,
    climb: Option<Climb>,
    shake: (f64, u32, f64),
    /// fällt von einem Fenster (landet dann auf einer Kante darunter)
    pub falling: bool,
    pub desk: Option<Box<dyn Desk>>,
}

impl std::fmt::Debug for Fenster {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Fenster").field("perch", &self.perch).field("jump_target", &self.jump_target).finish()
    }
}

/// Bezugspunkt je Kante: rechts hängt sie am rechten Rand, unten am unteren Rand
fn anchor_x(p: &Perch) -> f64 {
    if p.side == Side::Right { p.rect.left + p.rect.width } else { p.rect.left }
}
fn anchor_y(p: &Perch) -> f64 {
    if p.side == Side::Bottom { p.rect.top + p.rect.height } else { p.rect.top }
}
fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    v.max(lo).min(hi.max(lo))
}

impl Pet {
    /// hält sich seitlich oder unten an einem Fenster fest
    pub fn hanging(&self) -> bool {
        self.win.perch.is_some_and(|p| p.side != Side::Top)
    }
    pub fn perched(&self) -> bool {
        self.win.perch.is_some()
    }

    /// Boden auf dem Fenster (oder `None`: kein Fenster)
    pub(super) fn perch_ground(&self) -> Option<f64> {
        let p = self.win.perch?;
        Some(if p.side == Side::Top {
            (p.rect.top - self.dh + if p.sit { (self.dh * 0.2).round() } else { 0.0 }).max(0.0)
        } else {
            anchor_y(&p) + p.dy
        })
    }

    /// Bereich, in dem gelaufen wird: auf einem Fenster dessen Oberkante
    pub(super) fn walk_bounds(&self) -> (f64, f64) {
        if let Some(p) = self.win.perch {
            return ((p.rect.left - self.dw * 0.4).max(0.0), (p.rect.left + p.rect.width - self.dw * 0.6).min(self.area_w - self.dw));
        }
        (self.edge(), self.area_w - self.dw - self.edge())
    }

    /// Fenster loslassen (hochgehoben, Ball geholt …)
    pub(super) fn release_perch(&mut self) {
        self.win.perch = None;
        self.win.jump_target = None;
        self.win.edge_under = None;
        self.win.climb = None;
    }

    /// beim Ziehen ab und zu nachsehen, ob eine Kante unter der Figur ist
    pub(super) fn probe_edge(&mut self, t: f64) {
        if !self.dragging || !self.win.sit_on_windows || self.trip.visiting || t - self.win.edge_probe_at < 200.0 {
            return;
        }
        self.win.edge_probe_at = t;
        let found = self.win.desk.as_ref().and_then(|d| d.edge_near(self.x, self.y, self.dw, self.dh)).map(|e| e.2);
        if found.is_some() && self.win.edge_under.is_none() {
            self.squash(1.1, 0.92, 120.0, t);
        }
        self.win.edge_under = found;
    }

    /// an einer Fensterkante losgelassen: dort sitzen bleiben; `true`, wenn es geklappt hat
    pub(super) fn drop_on_window(&mut self, t: f64) -> bool {
        if !self.win.sit_on_windows || self.spiel.ball.on || self.trip.visiting {
            return false;
        }
        let Some((id, rect, side)) = self.win.desk.as_ref().and_then(|d| d.edge_near(self.x, self.y, self.dw, self.dh)) else { return false };
        self.attach_perch(id, rect, side, t);
        true
    }

    fn attach_perch(&mut self, id: u64, rect: Rect, side: Side, t: f64) {
        let right = rect.left + rect.width;
        let bottom = rect.top + rect.height;
        let y;
        match side {
            Side::Top => {
                self.x = clamp(self.x, rect.left - self.dw * 0.6, right - self.dw * 0.4);
                y = rect.top - self.dh;
            }
            Side::Bottom => {
                self.x = clamp(self.x, rect.left - self.dw * 0.3, right - self.dw * 0.7);
                y = bottom - self.dh * 0.15;
            }
            Side::Left | Side::Right => {
                self.x = if side == Side::Left { rect.left - self.dw * 0.75 } else { right - self.dw * 0.25 };
                y = clamp(self.y, rect.top - self.dh * 0.3, bottom - self.dh * 0.7);
                if !self.front() {
                    self.turn_to(if side == Side::Left { 1 } else { -1 }, t);
                }
            }
        }
        let mut p = Perch { id, rect, side, dy: 0.0, sit: false, climbing: false };
        p.dy = y - anchor_y(&p);
        self.win.perch = Some(p);
        self.y = y;
        self.on_ground = true;
        self.vx = 0.0;
        self.vy = 0.0;
        self.walk_to = None;
        self.fall_start_y = None;
        self.squash(1.15, 0.88, 140.0, t);
    }

    /// welches Fenster gerade beobachtet werden muss (sitzt drauf oder springt hin)
    pub fn watched_window(&self) -> Option<u64> {
        self.win.perch.map(|p| p.id).or(self.win.jump_target.map(|j| j.0))
    }

    /// Das Fenster unter der Figur hat sich bewegt (oder ist weg: `None`)
    pub fn on_window(&mut self, rect: Option<Rect>, t: f64) {
        if let Some((id, _)) = self.win.jump_target {
            self.win.jump_target = rect.map(|r| (id, r));
            return;
        }
        let Some(perch) = self.win.perch else { return };
        let Some(rect) = rect else {
            // Fenster geschlossen oder minimiert: abspringen und zurück nach Hause
            self.win.perch = None;
            self.on_ground = false;
            self.vy = -380.0;
            self.vx = if self.x + self.dw / 2.0 < self.area_w / 2.0 { 140.0 } else { -140.0 };
            self.fall_start_y = None;
            self.spawn(Kind::Bang, self.x + self.dw / 2.0, self.y - 4.0);
            self.spiel_return_home(t + 2500.0);
            return;
        };
        if self.dragging || rect == perch.rect {
            return;
        }
        let next = Perch { rect, ..perch };
        let dx = anchor_x(&next) - anchor_x(&perch);
        let dy = anchor_y(&next) - anchor_y(&perch);
        // Parkour: Fenster ruckartig weggeschoben, es rutscht unter ihr weg und sie fällt
        if self.win.parkour_on && perch.side == Side::Top && dx.abs() > 70.0 && self.on_ground {
            self.win.perch = None;
            self.on_ground = false;
            self.vy = 0.0;
            self.vx = 0.0;
            self.win.falling = true;
            self.fall_start_y = Some(self.y);
            self.spawn(Kind::Bang, self.x + self.dw / 2.0, self.y - 4.0);
            self.spiel_return_home(t + 4000.0);
            return;
        }
        self.x += dx; // mitfahren (auch beim Größerziehen)
        self.win.perch = Some(next);
        // Fenster wird geschüttelt: purzelt runter; schnell verschoben: genießt die Fahrt
        let (last_dx, mut flips, at) = self.win.shake;
        if t - at > 600.0 {
            flips = 0;
        }
        if dx.abs() > 12.0 {
            if last_dx != 0.0 && dx.signum() != last_dx.signum() {
                flips += 1;
            }
            self.win.shake = (dx, flips, t);
        } else {
            self.win.shake.1 = flips;
        }
        if flips >= 4 {
            self.win.shake.1 = 0;
            self.win.perch = None;
            self.on_ground = false;
            self.vy = -250.0;
            self.fall_start_y = Some(self.y - 1000.0); // landet schwindelig
            self.spiel_return_home(t + 4000.0);
            return;
        }
        if dx.abs() + dy.abs() > 30.0 && !self.hanging() {
            self.squash(0.92, 1.08, 110.0, t);
            self.happy_until = t + 400.0;
        }
        if self.on_ground {
            self.y = self.ground_y();
        }
    }

    /// über die Kante hinaus gerutscht oder geschoben: runterfallen
    pub(super) fn check_perch_edge(&mut self) {
        let Some(p) = self.win.perch else { return };
        if self.dragging || p.side != Side::Top {
            return;
        }
        let cx = self.x + self.dw / 2.0;
        if cx < p.rect.left - self.dw * 0.2 || cx > p.rect.left + p.rect.width + self.dw * 0.2 {
            self.win.perch = None;
            self.on_ground = false;
            self.win.falling = true;
            self.fall_start_y = Some(self.y);
        }
    }

    /// „Springt auf das aktive Fenster“ (aus `pick_state`); `true`, wenn etwas passiert
    pub(super) fn maybe_jump_to_window(&mut self, t: f64, r: f64) -> bool {
        if !self.win.window_jumps
            || self.trip.visiting
            || self.spiel.ball.on
            || self.state != State::Idle
            || !self.on_ground
            || self.mood(t) != "awake"
        {
            return false;
        }
        // sitzt schon auf einem Fenster: nach einer Weile wieder runter nach Hause
        if self.win.perch.is_some() {
            if t > self.win.next_window_jump && r < 0.25 {
                self.jump_home(t);
                return true;
            }
            return false;
        }
        if t < self.win.next_window_jump || r > 0.06 {
            return false;
        }
        let Some((id, rect)) = self.win.desk.as_ref().and_then(|d| d.foreground()) else { return false };
        self.win.next_window_jump = t + self.rand(90.0, 240.0) * 1000.0;
        let x = clamp(self.x, rect.left + 8.0, rect.left + rect.width - self.dw - 8.0);
        self.win.jump_target = Some((id, rect));
        self.win.jump_x = x;
        self.launch_to(x, rect.top - self.dh, t);
        true
    }

    fn jump_home(&mut self, t: f64) {
        self.win.perch = None;
        self.win.next_window_jump = t + self.rand(120.0, 300.0) * 1000.0;
        let (home, bottom) = (self.home_x, self.bottom_y());
        self.launch_to(home, bottom, t);
    }

    fn spiel_return_home(&mut self, at: f64) {
        self.set_return_home(at);
    }

    // ---------- Fenster-Parkour ----------

    fn platform_list(&mut self, t: f64, max_age: f64) -> Vec<Platform> {
        if t - self.win.list_at < max_age && self.win.list_at > 0.0 {
            return self.win.list.clone();
        }
        self.win.list_at = t;
        let (dh, ah) = (self.dh, self.area_h);
        self.win.list = self
            .win
            .desk
            .as_ref()
            .map(|d| d.platforms())
            .unwrap_or_default()
            .into_iter()
            .filter(|p| p.rect.top > dh * 0.6 && p.rect.top < ah - dh * 0.8)
            .collect();
        self.win.list.clone()
    }

    /// Stücke von Oberkanten, auf denen die Figur Platz hat
    fn spots(&self, list: &[Platform], except: Option<u64>) -> Vec<(Platform, f64, f64)> {
        let (lo, hi) = (self.edge(), self.area_w - self.edge());
        list.iter()
            .filter(|p| Some(p.id) != except)
            .flat_map(|p| p.segs.iter().map(move |&(a, b)| (p.clone(), a.max(lo), b.min(hi))))
            .filter(|(_, a, b)| b - a >= self.dw * 0.9)
            .collect()
    }

    /// x für die Landung: möglichst nah an der jetzigen Stelle
    fn land_x(&self, a: f64, b: f64) -> f64 {
        clamp(self.x, a - self.dw * 0.25, b - self.dw * 0.75)
    }

    fn jump_to_platform(&mut self, s: &(Platform, f64, f64), t: f64) {
        self.win.perch = None;
        self.win.jump_target = Some((s.0.id, s.0.rect));
        let x = self.land_x(s.1, s.2);
        self.win.jump_x = x;
        self.launch_to(x, s.0.rect.top - self.dh, t);
        self.win.step_at = t + self.rand(3000.0, 6000.0);
    }

    fn parkour_free(&self, t: f64) -> bool {
        self.win.parkour_on
            && !self.trip.visiting
            && self.trip.exit_side == 0
            && self.state == State::Idle
            && self.on_ground
            && !self.dragging
            && !self.acting(t)
            && !self.spiel.ball.on
            && !self.dnd(t)
            && !self.calm_now()
            && !self.hard_save()
            && self.mood(t) == "awake"
            && self.walk_to.is_none()
            && self.win.jump_target.is_none()
    }

    /// klettert ab und zu auf ein Fenster, läuft auf der Kante, springt weiter, sitzt, springt heim
    pub(super) fn update_parkour(&mut self, t: f64) {
        if let Some(p) = self.win.perch.as_mut() {
            if p.sit && (t > self.win.sit_until || self.dragging || !self.on_ground) {
                p.sit = false;
                if self.on_ground {
                    self.y = self.ground_y();
                }
            }
        }
        if self.win.next_at == 0.0 {
            self.win.next_at = t + self.rand(6.0, 14.0) * 60000.0;
        }
        if !self.parkour_free(t) {
            return;
        }
        let k = self.opt.size.max(0.6);
        let Some(perch) = self.win.perch else {
            // unten an der Taskleiste: ab und zu hinaufklettern
            if t < self.win.next_at || (!self.opt.gravity && self.rest_bottom.is_some()) {
                return;
            }
            self.win.next_at = t + self.rand(12.0, 30.0) * 60000.0;
            let list = self.platform_list(t, 0.0);
            let ground = self.ground_y();
            let mut cand: Vec<_> = self.spots(&list, None).into_iter().filter(|s| s.0.rect.top > ground - 700.0 * k).collect();
            if cand.is_empty() {
                return;
            }
            cand.sort_by(|u, v| {
                let du = (self.land_x(u.1, u.2) - self.x).abs();
                let dv = (self.land_x(v.1, v.2) - self.x).abs();
                du.total_cmp(&dv)
            });
            let i = (self.chance() * cand.len().min(3) as f64) as usize;
            let s = cand[i.min(cand.len() - 1)].clone();
            // hoch oben: an der freien Seite hochklettern statt riesig zu springen
            let climb = s.0.rect.top < ground - 240.0 * k && self.climb_to(&s, t);
            if !climb {
                self.jump_to_platform(&s, t);
                self.say("Hopp! 🧗", 1500.0, false, t);
            }
            self.win.leave_at = t + self.rand(2.0, 5.0) * 60000.0;
            return;
        };
        if perch.side != Side::Top || perch.sit || t < self.win.step_at {
            return;
        }
        self.win.step_at = t + self.rand(4000.0, 9000.0);
        if self.win.leave_at > 0.0 && t > self.win.leave_at {
            self.win.leave_at = 0.0;
            self.jump_home(t);
            return;
        }
        let r = self.chance();
        if r < 0.35 {
            // auf der Kante entlanglaufen
            let (lo, hi) = self.walk_bounds();
            if hi - lo > self.dw * 0.5 {
                let dir = if self.chance() < 0.5 { -1.0 } else { 1.0 };
                let to = clamp(self.x + dir * self.rand(60.0, 260.0) * k, lo, hi);
                self.walk_to = Some(to);
                self.walk_forced = true;
            }
        } else if r < 0.65 {
            // zum nächsten Fenster springen (nicht zu weit, nicht zu hoch)
            let list = self.platform_list(t, 0.0);
            let cand: Vec<_> = self
                .spots(&list, Some(perch.id))
                .into_iter()
                .filter(|s| {
                    let dx = (self.land_x(s.1, s.2) - self.x).abs();
                    let dy = s.0.rect.top - perch.rect.top;
                    dx <= 520.0 * k && dy >= -260.0 * k && dy <= 650.0 * k
                })
                .collect();
            if !cand.is_empty() {
                let i = ((self.chance() * cand.len() as f64) as usize).min(cand.len() - 1);
                let s = cand[i].clone();
                self.jump_to_platform(&s, t);
            }
        } else if r < 0.85 {
            // hinsetzen und die Beine baumeln lassen
            if let Some(p) = self.win.perch.as_mut() {
                p.sit = true;
            }
            self.win.sit_until = t + self.rand(8000.0, 20000.0);
            self.y = self.ground_y();
        }
    }

    /// an die Seitenkante springen (so tief wie möglich), festhalten, hochziehen, oben drauf
    fn climb_to(&mut self, s: &(Platform, f64, f64), t: f64) -> bool {
        let r = s.0.rect;
        let right = r.left + r.width;
        let mut sides = Vec::new();
        if (s.1 - r.left.max(self.edge())).abs() < 2.0 && r.left - self.dw * 0.75 >= 0.0 {
            sides.push(Side::Left);
        }
        if (s.2 - right.min(self.area_w - self.edge())).abs() < 2.0 && right + self.dw * 0.25 <= self.area_w {
            sides.push(Side::Right);
        }
        let dist = |side: &Side| ((if *side == Side::Left { r.left } else { right }) - self.x).abs();
        sides.sort_by(|u, v| dist(u).total_cmp(&dist(v)));
        let Some(&side) = sides.first() else { return false };
        let x = if side == Side::Left { r.left - self.dw * 0.75 } else { right - self.dw * 0.25 };
        let y = clamp(self.ground_y() - self.dh * 0.6, r.top + self.dh * 0.1, r.top + r.height - self.dh * 0.7);
        self.win.climb = Some(Climb { id: s.0.id, side, rect: r, x, y, at: t });
        self.launch_to(x, y, t);
        true
    }

    /// im Flug: Seitenkante erreicht → festhalten
    fn catch_climb(&mut self, t: f64) -> bool {
        let Some(c) = self.win.climb else { return false };
        if t - c.at > 4000.0 {
            self.win.climb = None; // Sprung abgebrochen
            return false;
        }
        if self.vy <= 0.0 || self.y < c.y {
            return false;
        }
        let mut p = Perch { id: c.id, rect: c.rect, side: c.side, dy: 0.0, sit: false, climbing: true };
        p.dy = c.y - anchor_y(&p);
        self.win.perch = Some(p);
        self.x = c.x;
        self.y = c.y;
        self.vx = 0.0;
        self.vy = 0.0;
        self.on_ground = true;
        self.fall_start_y = None;
        self.win.climb = None;
        if !self.front() {
            self.turn_to(if c.side == Side::Left { 1 } else { -1 }, t);
        }
        self.squash(1.1, 0.92, 140.0, t);
        true
    }

    /// Stück für Stück hochziehen, oben auf die Kante stellen
    pub(super) fn update_climb(&mut self, dt: f64, t: f64) {
        let Some(mut p) = self.win.perch.filter(|p| p.climbing) else { return };
        if self.dragging {
            return;
        }
        // ruckweise, wie Hand über Hand
        p.dy -= 95.0 * self.opt.size.max(0.6) * dt * if (t / 300.0).floor() as i64 % 2 == 1 { 1.4 } else { 0.4 };
        self.win.perch = Some(p);
        if p.dy > -self.dh * 0.55 {
            self.y = self.ground_y();
            return;
        }
        let right = p.rect.left + p.rect.width;
        self.win.perch = Some(Perch { side: Side::Top, dy: 0.0, sit: false, climbing: false, ..p });
        self.x = if self.x < p.rect.left { p.rect.left - self.dw * 0.1 } else { self.x.min(right - self.dw * 0.9) };
        self.y = self.ground_y();
        self.squash(0.86, 1.16, 180.0, t);
        self.happy_until = t + 900.0;
        self.win.step_at = t + self.rand(1500.0, 3000.0);
    }

    /// im Flug: auf dem Zielfenster landen, an der Kletterkante festhalten oder beim Fallen auf einer
    /// Fensterkante darunter landen; `true`, wenn gelandet
    pub(super) fn land_on_window(&mut self, prev_y: f64, t: f64) -> bool {
        if self.catch_climb(t) {
            return true;
        }
        if let Some((id, rect)) = self.win.jump_target {
            if self.vy > 0.0 && self.y >= rect.top - self.dh {
                self.win.perch = Some(Perch { id, rect, side: Side::Top, dy: 0.0, sit: false, climbing: false });
                self.win.jump_target = None;
                self.x = self.win.jump_x;
                self.y = self.ground_y();
                self.vy = 0.0;
                self.vx = 0.0;
                self.on_ground = true;
                self.squash(1.18, 0.86, 150.0, t);
                return true;
            }
            return false;
        }
        if !self.win.parkour_on || self.trip.visiting || self.vy <= 0.0 || !(self.win.falling || self.thrown) {
            return false;
        }
        let cx = self.x + self.dw / 2.0;
        for p in self.platform_list(t, 300.0) {
            if !(prev_y + self.dh <= p.rect.top + 1.0 && self.y + self.dh >= p.rect.top) {
                continue;
            }
            if !p.segs.iter().any(|&(a, b)| cx >= a + self.dw * 0.15 && cx <= b - self.dw * 0.15) {
                continue;
            }
            self.win.perch = Some(Perch { id: p.id, rect: p.rect, side: Side::Top, dy: 0.0, sit: false, climbing: false });
            self.y = self.ground_y();
            self.vy = 0.0;
            self.vx = 0.0;
            self.on_ground = true;
            self.win.falling = false;
            self.fall_start_y = None;
            self.squash(1.2, 0.84, 160.0, t);
            self.settle();
            self.win.step_at = t + self.rand(2000.0, 4000.0);
            self.win.leave_at = t + self.rand(1.0, 3.0) * 60000.0;
            return true;
        }
        false
    }
}

/// Ausflug auf den Nachbar-Bildschirm: läuft ab und zu über den Rand hinüber, bleibt drüben ein paar
/// Minuten und kommt dann zurück. Den Bildschirm wechselt das Programm (`want_visit`).
#[derive(Debug, Default)]
pub struct Trip {
    /// Nachbar-Bildschirme: −1 links, 1 rechts (vom Programm)
    pub neighbors: Vec<i32>,
    /// gerade drüben; von welcher Seite sie hereingelaufen ist
    pub visiting: bool,
    pub enter: i32,
    pub until: f64,
    pub next_at: f64,
    enter_to: Option<f64>,
    /// Stammplatz daheim (drüben gilt der Platz, an dem sie steht)
    home: Option<f64>,
    /// läuft gerade hinaus (−1 links, 1 rechts)
    pub exit_side: i32,
    /// Wunsch ans Programm: −1/1 hinüber, 0 zurück nach Hause
    pub want_visit: Option<i32>,
}

impl Pet {
    /// ganz draußen angekommen (aus `update_walk`); `true`, wenn sie auf Ausflug geht
    pub(super) fn walked_out(&mut self) -> bool {
        let side = self.trip.exit_side;
        if side == 0 {
            return false;
        }
        self.walk_to = None;
        self.trip.want_visit = Some(if self.trip.visiting { 0 } else { side });
        true
    }

    /// zum Bildschirmrand hinauslaufen
    fn walk_out(&mut self, side: i32) {
        self.trip.exit_side = side;
        self.walk_to = Some(if side < 0 { -self.dw * 1.3 } else { self.area_w + self.dw * 0.3 });
        self.walk_forced = true;
        self.action = None;
    }

    /// Das Programm hat den Bildschirm gewechselt (nach `set_area`): von der Seite hereinlaufen.
    /// `enter`: −1 von links, 1 von rechts; `visiting`: drüben (nicht zu Hause)
    pub fn enter_from(&mut self, enter: i32, visiting: bool, t: f64) {
        self.release_perch();
        self.trip.visiting = visiting;
        self.trip.enter = enter;
        self.trip.exit_side = 0;
        self.trip.want_visit = None;
        self.stop_walk();
        let target = if visiting {
            let x = self.area_w * if enter < 0 { 0.15 + self.chance() * 0.25 } else { 0.6 + self.chance() * 0.25 };
            self.trip.home.get_or_insert(self.home_x);
            self.home_x = x;
            x
        } else {
            if let Some(h) = self.trip.home.take() {
                self.home_x = h;
            }
            self.home_x
        };
        self.x = if enter < 0 { -self.dw * 1.2 } else { self.area_w + self.dw * 0.2 };
        self.y = self.bottom_y();
        self.vx = 0.0;
        self.vy = 0.0;
        self.on_ground = true;
        self.trip.enter_to = Some(target);
        self.trip.until = t + (3.0 + self.chance() * 5.0) * 60000.0;
    }

    pub(super) fn update_trip(&mut self, t: f64) {
        if self.trip.next_at == 0.0 {
            self.trip.next_at = t + (45.0 + self.chance() * 75.0) * 60000.0;
        }
        if self.on_ground && !self.dragging {
            if let Some(to) = self.trip.enter_to.take() {
                self.walk_to_forced(to, "");
            }
        }
        if self.trip.exit_side != 0 || self.trip.want_visit.is_some() {
            return;
        }
        let free = self.state == State::Idle
            && self.env.claude == super::Claude::Idle
            && self.on_ground
            && !self.perched()
            && !self.spiel.ball.on
            && !self.acting(t)
            && !self.dnd(t)
            && !self.calm_now()
            && self.walk_to.is_none()
            && (self.opt.gravity || self.rest_bottom.is_none())
            && !self.hard_save()
            && self.mood(t) == "awake";
        if !free {
            return;
        }
        if self.trip.visiting {
            if t > self.trip.until {
                self.walk_out(if self.trip.enter > 0 { 1 } else { -1 });
            }
            return;
        }
        if self.trip.neighbors.is_empty() || t < self.trip.next_at {
            return;
        }
        self.trip.next_at = t + self.rand(90.0, 180.0) * 60000.0; // höchstens alle anderthalb bis drei Stunden
        let i = ((self.chance() * self.trip.neighbors.len() as f64) as usize).min(self.trip.neighbors.len() - 1);
        let side = self.trip.neighbors[i];
        self.walk_out(side);
    }
}
