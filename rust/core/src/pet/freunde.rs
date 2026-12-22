//! Zwei Figuren (wie `07-freunde.js`): die andere sehen, zurückwinken, hinschauen, grüßen und ab und zu
//! zusammen spielen (High-Five, Fangen, Snack teilen, Streit um einen Keks). Die erste Figur plant und
//! gibt den Plan über das Programm an die zweite weiter; beide spielen ihren Teil nach festen Zeiten ab.

use super::{Kind, Later, Pet, State};

/// Was die eine Figur von der anderen weiß
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FriendState {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub sleep: bool,
    pub action: Option<&'static str>,
    /// frei zum Spielen, steht unten am Boden
    pub free: bool,
    pub bottom: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DuoKind {
    HighFive,
    Chase,
    Snack,
    Argue,
}

/// Plan eines gemeinsamen Spiels
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DuoPlan {
    pub kind: DuoKind,
    pub id: u64,
    /// Stammplätze beim Planen (a = erste, b = zweite Figur), Treffpunkt
    pub ax: f64,
    pub bx: f64,
    pub meet: f64,
    /// gewinnt den Keks-Streit
    pub winner_a: bool,
}

#[derive(Clone, Copy, Debug)]
struct Playing {
    plan: DuoPlan,
    a: bool,
    t0: f64,
    /// schon erledigte Zeitpunkte (Bits)
    done: u32,
    left: bool,
    chase_at: f64,
}

#[derive(Debug, Default)]
pub struct Freunde {
    /// es laufen zwei Figuren; dies ist die zweite
    pub two_pets: bool,
    pub second: bool,
    pub play_together: bool,
    friend: Option<(FriendState, f64)>,
    wave_back_at: f64,
    next_at: f64,
    playing: Option<Playing>,
    /// Wunsch ans Programm: diesen Plan der anderen Figur geben (Rolle b)
    pub want_duo: Option<DuoPlan>,
    next_id: u64,
}

impl Pet {
    fn friend_near(&self, t: f64) -> Option<FriendState> {
        self.friends.friend.filter(|f| t - f.1 < 3000.0).map(|f| f.0)
    }
    /// Blick zur anderen Figur, wenn der Zeiger eine Weile ruht
    pub(super) fn friend_look(&self, t: f64) -> Option<(f64, f64)> {
        let f = self.friend_near(t)?;
        (t - self.last_cursor_move > 4000.0).then_some((f.x + f.w / 2.0, f.y + f.h / 2.0))
    }

    fn duo_free(&self, t: f64) -> bool {
        self.state == State::Idle
            && self.on_ground
            && !self.perched()
            && !self.acting(t)
            && !self.dragging
            && self.walk_to.is_none()
            && !self.spiel.ball.on
            && !self.dnd(t)
            && !self.calm_now()
            && self.mood(t) == "awake"
            && !self.hard_save()
            && !self.trip.visiting
            && self.care.meal.is_none()
    }

    /// eigener Zustand für die andere Figur
    pub fn friend_state(&self, t: f64) -> FriendState {
        FriendState {
            x: self.x,
            y: self.y,
            w: self.dw,
            h: self.dh,
            sleep: self.state == State::Sleep,
            action: if self.acting(t) { self.action } else { None },
            free: self.duo_free(t),
            bottom: (self.y - self.bottom_y()).abs() < 4.0 && !self.perched(),
        }
    }

    /// neuer Zustand der anderen Figur (etwa viermal pro Sekunde)
    pub fn on_friend(&mut self, state: FriendState, t: f64) {
        let was = self.friends.friend.and_then(|f| f.0.action);
        self.friends.friend = Some((state, t));
        if self.dnd(t) || self.state == State::Sleep || self.dragging {
            return;
        }
        let center = (state.x + state.w / 2.0, state.y + state.h / 2.0);
        // die andere winkt: zurückwinken
        if state.action == Some("wave") && was != Some("wave") && t > self.friends.wave_back_at && !self.acting(t) {
            self.friends.wave_back_at = t + 8000.0;
            self.after(t, 600.0, Later::WaveBack(center.0, center.1));
        }
        // die andere springt oder jubelt: hinschauen
        if state.action.is_some_and(|a| ["cheer", "spin", "bounce", "alarm"].contains(&a)) && was != state.action {
            self.look_target = Some((center.0, center.1, t + 1800.0));
        }
    }

    pub(super) fn wave_back(&mut self, x: f64, y: f64, t: f64) {
        self.look_target = Some((x, y, t + 2500.0));
        self.start_action(if self.front() { "wave" } else { "hop" }, t);
    }

    /// winkt der anderen Figur (aus `pick_state`)
    pub(super) fn greet_friend(&mut self, t: f64) -> bool {
        let Some(f) = self.friend_near(t).filter(|f| !f.sleep) else { return false };
        self.look_target = Some((f.x + f.w / 2.0, f.y + f.h / 2.0, t + 2500.0));
        self.start_action(if self.front() { "wave" } else { "hop" }, t);
        // nah beieinander: ein Herz dazwischen
        if (f.x - self.x).abs() < 220.0 * self.opt.size.max(0.6) {
            self.spawn(Kind::Heart, (f.x + f.w / 2.0 + self.x + self.dw / 2.0) / 2.0, self.y);
        }
        true
    }

    /// die erste Figur plant ab und zu ein gemeinsames Spiel
    pub(super) fn duo_tick(&mut self, t: f64) {
        if self.friends.next_at == 0.0 {
            self.friends.next_at = t + self.rand(3.0, 6.0) * 60000.0;
        }
        if self.friends.second || !self.friends.two_pets || !self.friends.play_together || t < self.friends.next_at {
            return;
        }
        let Some(f) = self.friend_near(t) else { return };
        if !f.free || !f.bottom || !self.duo_free(t) || (self.y - self.bottom_y()).abs() > 4.0 {
            return;
        }
        self.friends.next_at = t + self.rand(5.0, 12.0) * 60000.0;
        let kinds = [DuoKind::HighFive, DuoKind::Chase, DuoKind::Snack, DuoKind::Argue];
        let kind = kinds[((self.chance() * 4.0) as usize).min(3)];
        let (lo, hi) = (self.edge() + self.dw, self.area_w - self.edge() - self.dw);
        self.friends.next_id += 1;
        let plan = DuoPlan {
            kind,
            id: self.friends.next_id,
            ax: self.x,
            bx: f.x,
            meet: ((self.x + f.x) / 2.0 + self.dw / 2.0).max(lo).min(hi.max(lo)),
            winner_a: self.chance() < 0.5,
        };
        self.play_duo(plan, true, t);
        self.friends.want_duo = Some(plan);
    }

    /// eigenen Teil eines gemeinsamen Spiels beginnen (`a`: die erste Figur)
    pub fn play_duo(&mut self, plan: DuoPlan, a: bool, t: f64) {
        if !self.duo_free(t) {
            return;
        }
        let (mine, other) = if a { (plan.ax, plan.bx) } else { (plan.bx, plan.ax) };
        let left = mine < other || (mine == other && a);
        self.friends.playing = Some(Playing { plan, a, t0: t, done: 0, left, chase_at: 0.0 });
        self.action = None;
        let k = self.opt.size.max(0.6);
        match plan.kind {
            DuoKind::HighFive | DuoKind::Argue => {
                // beide laufen aufeinander zu
                let gap = if plan.kind == DuoKind::Argue { self.dw * 0.25 } else { self.dw * 0.05 };
                let to = if left { plan.meet - self.dw - gap / 2.0 + self.dw * 0.1 } else { plan.meet + gap / 2.0 - self.dw * 0.1 };
                self.walk_to_forced(to, "run");
            }
            DuoKind::Snack if a => {
                let to = if left { other - self.dw * 0.95 } else { other + self.dw * 0.95 };
                self.walk_to_forced(to, "run");
            }
            DuoKind::Chase if !a => {
                let to = mine + if left { -1.0 } else { 1.0 } * 260.0 * k;
                self.walk_to_forced(to, "run");
            }
            _ => {}
        }
    }

    fn face_friend(&mut self, left: bool, t: f64) {
        if !self.front() {
            self.turn_to(if left { 1 } else { -1 }, t);
        }
    }

    /// Zeitplan des gemeinsamen Spiels abspielen
    pub(super) fn update_duo(&mut self, t: f64) {
        let Some(mut p) = self.friends.playing else { return };
        if self.dragging || self.dnd(t) {
            self.friends.playing = None;
            return;
        }
        let el = t - p.t0;
        let k = self.opt.size.max(0.6);
        let plan = p.plan;
        let (mine, other) = if p.a { (plan.ax, plan.bx) } else { (plan.bx, plan.ax) };
        let left = p.left;
        // Schritte: (Zeitpunkt, Nummer)
        let steps: &[f64] = match plan.kind {
            DuoKind::HighFive => &[2600.0, 3600.0, 4200.0],
            DuoKind::Argue => &[2600.0, 3400.0, 4400.0, 8200.0, 9000.0],
            DuoKind::Snack => &[2800.0, 2900.0, 5200.0, 5600.0, 6500.0],
            DuoKind::Chase => &[2300.0, 4600.0, 6400.0, 7200.0],
        };
        // Fangen: a läuft alle 300 ms hinter der anderen her
        if plan.kind == DuoKind::Chase && p.a && el < 6200.0 && t >= p.chase_at {
            p.chase_at = t + 300.0;
            let c = self.friend_near(t).map_or(other + self.dw / 2.0, |f| f.x + f.w / 2.0);
            let to = c - self.dw / 2.0 + if self.x + self.dw / 2.0 < c { -1.0 } else { 1.0 } * self.dw * 0.7;
            self.walk_to_forced(to, "run");
        }
        for (i, at) in steps.iter().enumerate() {
            if el < *at || p.done & (1 << i) != 0 {
                continue;
            }
            p.done |= 1 << i;
            self.friends.playing = Some(p);
            let last = i == steps.len() - 1;
            if last {
                self.friends.playing = None;
                self.set_return_home(t + 12000.0);
                return;
            }
            match (plan.kind, i) {
                (DuoKind::HighFive, 0) => {
                    self.face_friend(left, t);
                    self.react("cheer", t);
                    if p.a {
                        for _ in 0..5 {
                            let (x, y) = (plan.meet + self.rand(-8.0, 8.0), self.y + self.rand(0.0, self.dh * 0.3));
                            self.spawn(Kind::Star, x, y);
                        }
                    }
                    self.say("✋", 1500.0, false, t);
                }
                (DuoKind::HighFive, 1) => self.hearts(1),
                (DuoKind::Argue, 0) => {
                    self.face_friend(left, t);
                    self.spawn(Kind::Bang, self.x + self.dw / 2.0, self.y - 4.0);
                    self.squash(1.12, 0.88, 220.0, t);
                    self.say("💢", 1800.0, false, t);
                }
                (DuoKind::Argue, 1) => {
                    self.face_friend(left, t);
                    self.start_action("shake", t);
                }
                (DuoKind::Argue, 2) => {
                    if p.a == plan.winner_a {
                        let day = self.greeted_day;
                        self.feed(t, day);
                        self.say("🍪", 1500.0, false, t);
                    } else {
                        self.start_action("sad", t);
                    }
                }
                (DuoKind::Argue, 3) => {
                    self.face_friend(left, t);
                    if p.a == plan.winner_a {
                        self.hearts(2);
                    } else {
                        self.action = None;
                        self.happy_until = t + 1500.0;
                    }
                    self.say("🤝", 1600.0, false, t);
                }
                (DuoKind::Snack, 0) if p.a => {
                    self.face_friend(left, t);
                    self.start_action(if self.front() { "wave" } else { "hop" }, t);
                }
                (DuoKind::Snack, 1) if !p.a => {
                    self.face_friend(left, t);
                    let day = self.greeted_day;
                    self.feed(t, day);
                    self.say("🍪", 1500.0, false, t);
                }
                (DuoKind::Snack, 2) if p.a => self.hearts(1),
                (DuoKind::Snack, 3) if !p.a => self.hearts(2),
                (DuoKind::Chase, 0) if !p.a => {
                    let to = mine + if left { 1.0 } else { -1.0 } * 120.0 * k;
                    self.walk_to_forced(to, "run");
                }
                (DuoKind::Chase, 1) if !p.a => {
                    let to = self.x + if left { -1.0 } else { 1.0 } * 140.0 * k;
                    self.walk_to_forced(to, "run");
                }
                (DuoKind::Chase, 2) => {
                    self.stop_walk();
                    self.face_friend(left, t);
                    if p.a {
                        self.react("cheer", t);
                    } else {
                        self.happy_until = t + 1500.0;
                        self.hearts(2);
                    }
                    self.say("😆", 1500.0, false, t);
                }
                _ => {}
            }
        }
        if self.friends.playing.is_some() {
            self.friends.playing = Some(p);
        }
    }
}
