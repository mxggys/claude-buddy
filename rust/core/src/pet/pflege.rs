//! Pflege (aus `11-start.js`, `05-verhalten.js`, `07-freunde.js`): füttern, streicheln (auch mit gedrückter
//! rechter Maustaste), kitzeln, Laune. Laune und Statistik zählt das Programm; die Figur meldet nur, was war.

use super::{Kind, Particle, Pet, State};

pub const FOODS: &[&str] = &[
    "DOENER",
    "PIZZA",
    "BURGER",
    "FRIES",
    "TACO",
    "PRETZEL",
    "PASTA",
    "DONUT",
    "ICECREAM",
    "CROISSANT",
    "PANCAKES",
    "CHOCOLATE",
    "MUFFIN",
    "MELON",
    "BANANA",
    "POPCORN",
];

fn favorite(id: &str) -> Option<&'static str> {
    Some(match id {
        "claude" => "PIZZA",
        "kuschel" => "PANCAKES",
        "igel" => "APPLE",
        "mokka" => "CROISSANT",
        "orangi" => "BURGER",
        "monsti" => "POPCORN",
        _ => return None,
    })
}

fn food_color(food: &str) -> [u8; 3] {
    match food {
        "DOENER" => [0xc9, 0x95, 0x4f],
        "PIZZA" | "FRIES" | "BANANA" => [0xf2, 0xcf, 0x63],
        "BURGER" => [0xb8, 0x91, 0x3f],
        "TACO" | "PANCAKES" => [0xef, 0xd2, 0x7c],
        "PRETZEL" => [0x8a, 0x5a, 0x30],
        "PASTA" | "MELON" => [0xe2, 0x46, 0x3d],
        "DONUT" | "ICECREAM" => [0xf6, 0xa3, 0xbd],
        "CROISSANT" => [0xd9, 0xa3, 0x5a],
        "CHOCOLATE" | "MUFFIN" => [0x5a, 0x34, 0x18],
        "POPCORN" => [0xff, 0xff, 0xff],
        _ => [0xe9, 0xdc, 0xc6],
    }
}

const CONFETTI: [[u8; 3]; 5] = [[0xff, 0x5f, 0xa2], [0x4a, 0xa3, 0xf0], [0xf2, 0xcf, 0x63], [0x6f, 0xdc, 0x8c], [0xff, 0x8a, 0x3d]];

#[derive(Debug, Default)]
pub struct Care {
    /// Laune an, aktueller Wert (vom Programm)
    pub mood_on: bool,
    pub mood_value: f64,
    mood_last: Vec<(&'static str, f64)>,
    /// fürs Programm: Laune ändern, Statistik zählen
    pub want_mood: Vec<f64>,
    pub want_stat: Vec<&'static str>,
    pub(super) meal: Option<(&'static str, i32, f64)>,
    last_food: &'static str,
    meal_done: Vec<(f64, u8)>,
    /// rechte Maustaste gedrückt (Streicheln)
    pub right_held: bool,
    /// wie weit seit dem Drücken gerieben wurde (dann kein Menü beim Loslassen)
    pub right_rub: f64,
    rub_hearts: f64,
    tickle_dir: f64,
    tickle_flips: Vec<f64>,
    tickle_last_x: f64,
}

impl Care {
    pub fn new() -> Care {
        Care { mood_on: true, mood_value: 70.0, tickle_last_x: -1.0, ..Default::default() }
    }
}

impl Pet {
    /// Laune ändern lassen (mit Abkühlzeit je Anlass)
    pub(super) fn mood_ping(&mut self, key: &'static str, delta: f64, cooldown: f64, t: f64) {
        if !self.care.mood_on {
            return;
        }
        if cooldown > 0.0 {
            if let Some((_, at)) = self.care.mood_last.iter().find(|(k, _)| *k == key) {
                if t - at < cooldown {
                    return;
                }
            }
        }
        self.care.mood_last.retain(|(k, _)| *k != key);
        self.care.mood_last.push((key, t));
        self.care.want_mood.push(delta);
    }

    pub(super) fn stat(&mut self, key: &'static str) {
        self.care.want_stat.push(key);
    }

    pub(super) fn mouth(&self) -> (f64, f64) {
        if self.front() {
            (self.x + self.dw / 2.0, self.y + self.dh * 0.55)
        } else {
            (self.x + self.dw * if self.flipped() { 0.18 } else { 0.82 }, self.y + self.dh * 0.38)
        }
    }

    pub fn eating(&self) -> bool {
        self.care.meal.is_some() || self.particles.iter().any(|p| p.kind == Kind::Food)
    }

    /// Snack geben: fliegt im Bogen zum Mund, sie schnappt danach und isst
    pub fn feed(&mut self, t: f64, day: i64) {
        // Heißhunger gestillt
        if self.smoke.munchies_until > t {
            self.smoke.munchies_until = 0.0;
            self.happy_until = t + 1500.0;
            self.hearts(3);
        }
        if self.eating() {
            return;
        }
        self.wake(t, day);
        if self.state == State::Sleep {
            self.state = State::Idle;
            self.until = t + 6000.0;
        }
        self.stop_walk();
        let fav = favorite(&self.fig.id).filter(|f| self.fig.props.contains_key(*f));
        let food = if fav.is_some() && self.chance() < 0.35 {
            fav.unwrap_or("PIZZA")
        } else {
            let mut f;
            loop {
                f = FOODS[(self.chance() * FOODS.len() as f64) as usize % FOODS.len()];
                if f != self.care.last_food {
                    break;
                }
            }
            f
        };
        self.care.last_food = food;
        let (mx, my) = self.mouth();
        let side = if self.chance() < 0.5 { -1.0 } else { 1.0 };
        let k = self.opt.size.max(0.6);
        let (sx, sy) = (mx + side * 55.0 * k, my - 110.0 * k);
        for _ in 0..4 {
            let (x, y) = (sx + self.rand(-8.0, 8.0), sy + self.rand(-6.0, 6.0));
            self.spawn(Kind::Star, x, y);
        }
        let (flight, g) = (0.9, 420.0);
        self.particles.push(Particle {
            kind: Kind::Food,
            food,
            x: sx,
            y: sy,
            vx: (mx - sx) / flight,
            vy: (my - sy - 0.5 * g * flight * flight) / flight,
            life: 1.0,
            t0: t,
            ..Default::default()
        });
        self.happy_until = t + 600.0;
    }

    /// fliegendes Essen: Blick folgt, Mund auf, Schnapp-Hüpfer, angekommen → essen
    pub(super) fn update_food(&mut self, dt: f64, t: f64) {
        let Some(i) = self.particles.iter().position(|p| p.kind == Kind::Food) else { return };
        let (mx, my) = self.mouth();
        let k = self.opt.size.max(0.6);
        let p = &mut self.particles[i];
        p.vy += 420.0 * dt;
        p.life = 1.0;
        p.spin += dt * 5.0;
        let (px, py, vy, t0) = (p.x, p.y, p.vy, p.t0);
        self.look_target = Some((px, py, t + 200.0));
        let left = (mx - px).hypot(my - py);
        if left < 70.0 * k {
            self.beak_until = t + 150.0;
        }
        if !self.particles[i].hopped && left < 40.0 * k && self.on_ground {
            self.particles[i].hopped = true;
            self.on_ground = false;
            self.vy = -230.0;
            self.squash(0.88, 1.14, 140.0, t);
        }
        if (vy > 0.0 && py >= my - 6.0) || t - t0 > 2500.0 {
            let food = self.particles[i].food;
            self.particles.remove(i);
            self.care.meal = Some((food, 3, t + 350.0));
            self.start_action("eat", t);
            self.until = t + 4500.0;
            self.squash(1.12, 0.9, 160.0, t);
        }
    }

    /// Bissen, Krümel, danach Herzen, Funkeln und ein Freudentanz
    pub(super) fn update_meal(&mut self, t: f64) {
        let mut due: Vec<u8> = Vec::new();
        self.care.meal_done.retain(|(at, what)| {
            if *at <= t {
                due.push(*what);
                false
            } else {
                true
            }
        });
        for what in due {
            self.meal_later(what, t);
        }
        let Some((food, bites, next)) = self.care.meal else { return };
        if t < next {
            return;
        }
        let bites = bites - 1;
        self.care.meal = Some((food, bites, t + 700.0));
        let (mx, my) = self.mouth();
        let color = food_color(food);
        self.squash(1.08, 0.94, 130.0, t);
        let n = if food == "POPCORN" { 10 } else { 5 };
        for i in 0..n {
            let c = if food == "POPCORN" && i % 3 == 0 { [0xf2, 0xcf, 0x63] } else { color };
            let (x, vx, vy) = (mx + self.rand(-4.0, 4.0), self.rand(-70.0, 70.0), self.rand(-110.0, -40.0));
            self.particles.push(Particle { kind: Kind::Crumb, x, y: my, vx, vy, life: 1.0, color: c, ..Default::default() });
        }
        if bites > 0 {
            return;
        }
        let fav = favorite(&self.fig.id) == Some(food);
        self.care.meal = None;
        self.action = None;
        self.happy_until = t + 2600.0;
        for ms in [0.0, 180.0, 360.0, 540.0, 720.0] {
            self.care.meal_done.push((t + ms, 0));
        }
        self.sparkle(if fav { 8 } else { 5 });
        if fav {
            self.confetti(16, self.x, self.dw, self.y, 0.0, 30.0);
        }
        self.care.meal_done.push((t + 500.0, 1));
        if food == "MELON" {
            for ms in [300.0, 500.0, 700.0] {
                self.care.meal_done.push((t + ms, 2));
            }
        }
        if food == "BANANA" && self.fig.props.contains_key("PEEL") {
            let x = self.x + self.dw * if self.flipped() { -0.25 } else { 1.05 };
            let px = (self.scale * self.fig.pm as f64).max(1.0);
            let y = self.ground_y() + self.dh - 3.0 * px * 2.0;
            self.particles.push(Particle { kind: Kind::Peel, x, y, life: 1.0, ..Default::default() });
        }
        if self.chance() < 0.35 {
            self.care.meal_done.push((t + 3200.0, 3));
        }
        self.last_attention = t;
        self.mood_ping("feed", if fav { 20.0 } else { 15.0 }, 0.0, t);
        self.stat("gefuettert");
    }

    fn meal_later(&mut self, what: u8, t: f64) {
        match what {
            0 => {
                let (x, y) = (self.x + self.dw * self.rand(0.15, 0.85), self.y + self.dh * 0.1);
                self.spawn(Kind::Heart, x, y);
            }
            1 => {
                if self.on_ground && !self.dragging && !self.acting(t) {
                    self.start_action(if self.front() { "dance" } else { "bounce" }, t);
                }
            }
            2 => {
                let dir = if self.flipped() { -1.0 } else { 1.0 };
                let (mx, my) = self.mouth();
                let (vx, vy) = (dir * self.rand(80.0, 130.0), self.rand(-140.0, -90.0));
                self.particles.push(Particle { kind: Kind::Crumb, x: mx, y: my, vx, vy, life: 1.6, color: [0x1c, 0x14, 0x16], ..Default::default() });
            }
            _ => {
                if !self.dragging {
                    self.start_action("burp", t);
                }
            }
        }
    }

    /// Konfetti über der Figur
    pub fn confetti(&mut self, n: usize, x0: f64, w: f64, y0: f64, up_lo: f64, up_hi: f64) {
        if self.hard_save() {
            return;
        }
        for _ in 0..n {
            let (x, y) = (x0 + self.rand(0.0, 1.0) * w, y0 - self.rand(up_lo, up_hi));
            let (vx, vy, seed) = (self.rand(-35.0, 35.0), self.rand(-90.0, -30.0), self.rand(0.0, std::f64::consts::TAU));
            let color = CONFETTI[(self.chance() * 5.0) as usize % 5];
            let shape = (self.chance() * 3.0) as u8 % 3;
            self.particles.push(Particle { kind: Kind::Confetti, x, y, vx, vy, life: 1.0, seed, color, shape, ..Default::default() });
        }
    }

    /// Abzeichen erreicht: Jubel, Medaille fehlt noch (Zubehör), Konfetti
    pub fn celebrate_badge(&mut self, t: f64) {
        if self.dnd(t) {
            return;
        }
        self.react("cheer", t);
        let k = self.opt.size.max(0.5);
        self.confetti(30, self.x - self.dw * 0.5, self.dw * 2.0, self.y, 10.0 * k, 60.0 * k);
    }

    /// Streicheln mit gedrückter rechter Maustaste über der Figur
    pub fn set_right_button(&mut self, down: bool) {
        self.care.right_held = down;
        if down {
            self.care.right_rub = 0.0;
        }
    }

    pub(super) fn rub(&mut self, dist: f64, t: f64, day: i64) {
        self.care.right_rub += dist;
        self.happy_until = t + 400.0;
        self.hover_since = 0.0;
        if !self.dragging && self.on_ground && self.chance() < 0.15 {
            self.squash(1.06, 0.95, 120.0, t);
        }
        self.care.rub_hearts += dist;
        if self.care.rub_hearts > 300.0 {
            self.care.rub_hearts = 0.0;
            let (x, y) = (self.x + self.rand(0.15, 0.85) * self.dw, self.y + self.rand(0.0, self.dh * 0.3));
            self.spawn(Kind::Heart, x, y);
            self.cheer_up(t);
            self.wake(t, day);
            self.mood_ping("pet", 4.0, 20000.0, t);
            self.stat("gestreichelt");
            if self.fig.flag("cuddly") && !self.acting(t) && self.chance() < 0.3 {
                self.start_action("nap", t);
                self.until = t + 15000.0;
            }
        }
    }

    /// mit der Maus gestreichelt (Zähler kommt aus `pointer_move`)
    pub(super) fn petted(&mut self, t: f64) {
        self.mood_ping("pet", 4.0, 20000.0, t);
        self.stat("gestreichelt");
    }

    /// Kitzeln: Zeiger schnell über der Figur hin und her
    pub(super) fn check_tickle(&mut self, x: f64, y: f64, t: f64) {
        if self.dragging || self.dnd(t) || !self.over(x, y) {
            self.care.tickle_flips.clear();
            self.care.tickle_last_x = x;
            return;
        }
        let dx = x - self.care.tickle_last_x;
        self.care.tickle_last_x = x;
        if dx.abs() < 3.0 {
            return;
        }
        let dir = dx.signum();
        if dir != self.care.tickle_dir {
            self.care.tickle_dir = dir;
            self.care.tickle_flips.push(t);
        }
        self.care.tickle_flips.retain(|f| *f >= t - 900.0);
        if self.care.tickle_flips.len() >= 6 && !(self.action == Some("tickle") && self.acting(t)) {
            self.care.tickle_flips.clear();
            self.react("tickle", t);
            for i in 0..5u8 {
                self.after(t, i as f64 * 180.0, super::Later::Tickle(i));
            }
            if self.chance() < 0.4 {
                self.after(t, 600.0, super::Later::Roll);
            }
            self.mood_ping("tickle", 5.0, 20000.0, t);
            self.stat("gestreichelt");
        }
    }

    /// traurig oder überglücklich je nach Laune (bei der Wahl der nächsten Beschäftigung)
    pub(super) fn mood_action(&mut self, r: f64, t: f64) -> bool {
        if !self.care.mood_on {
            return false;
        }
        if self.care.mood_value < 30.0 && r < 0.3 {
            self.start_action("sad", t);
            return true;
        }
        if self.care.mood_value > 80.0 && self.opt.lively != super::Lively::Ruhig && r < 0.12 {
            self.start_action(if self.front() { "dance" } else { "bounce" }, t);
            return true;
        }
        false
    }
}
