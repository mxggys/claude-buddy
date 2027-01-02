//! Zustand und Verhalten der Figur (aus `src/figur/01-grund.js`, `05-verhalten.js`, `06-bewegung.js`, `11-start.js`):
//! Leerlauf-Aktionen, Blinzeln, Atmen, Müdigkeit und Schlaf, Schwerkraft, Ziehen und Werfen, Herumlaufen,
//! Streicheln, Erschrecken, Schwindel, Effekte. Gerechnet wird wie in Electron in DIP (Bildschirmpunkte bei 100 %),
//! Zeiten in Millisekunden.

mod alltag;
mod begleiter;
mod fenster;
mod freunde;
mod geschenk;
mod pflege;
mod rauchen;
mod saison;
mod spiel;
mod termine;
mod umwelt;
pub mod wetterspiel;

pub use alltag::{Label, STACK_EVERY, classify, fmt_min, summary};
pub use fenster::{Desk, Perch, Platform, Rect, Side, Trip};
pub use freunde::{DuoKind, DuoPlan, FriendState};
pub use geschenk::GiftBox;
pub use pflege::FOODS;
pub use rauchen::SMOKES;
pub use spiel::rps_result;
pub use termine::{FocusEvent, Phase, minutes_text, minutes_until, parse_clock, parse_minutes, phase_minutes};
pub use umwelt::{Claude, Trait};

use crate::scene::{Scene, js_round};
use crate::sprites::Figure;

pub const GRAVITY: f64 = 2200.0;
pub const MIN_SIZE: f64 = 0.1;
pub const MAX_SIZE: f64 = 3.0;

pub struct Action {
    pub name: &'static str,
    pub frames: &'static [&'static str],
    pub step: f64,
    pub ms: f64,
    pub priority: bool,
}

const fn a(name: &'static str, frames: &'static [&'static str], step: f64, ms: f64) -> Action {
    Action { name, frames, step, ms, priority: false }
}
const fn p(name: &'static str, frames: &'static [&'static str], step: f64, ms: f64) -> Action {
    Action { name, frames, step, ms, priority: true }
}

/// wie `ACTIONS` in Electron (nur, was ohne Zubehör vorkommt)
pub static ACTIONS: &[Action] = &[
    a("yawn", &["yawn"], 400.0, 1400.0),
    a("water", &["coffee", "coffee", "sip", "sip", "coffee", "sip", "coffee", "happy"], 480.0, 3840.0),
    p("alarm", &["cheer1", "cheer2"], 200.0, 30000.0),
    a("stretch", &["stretch", "stretch", "idle"], 500.0, 1300.0),
    a("preen", &["preen", "idle"], 350.0, 1600.0),
    a("wave", &["wave1", "wave2"], 220.0, 1800.0),
    a("waveL", &["waveL1", "waveL2"], 220.0, 1800.0),
    a("look", &[], 400.0, 2000.0),
    a("idea", &[], 400.0, 2200.0),
    a("hop", &[], 400.0, 400.0),
    a("sad", &["sad"], 400.0, 3500.0),
    a("rps", &["shake1", "shake2"], 220.0, 1400.0),
    a("peck", &["peck", "idle", "peck", "idle"], 260.0, 1600.0),
    a("shake", &["shake1", "shake2"], 90.0, 720.0),
    a("waddle", &["step1", "step2"], 230.0, 1840.0),
    a("wink", &["wink"], 400.0, 480.0),
    a("dance", &["dance1", "dance2"], 260.0, 3100.0),
    a("mushroom", &["idle", "idle", "happy", "happy"], 750.0, 3000.0),
    a("bounce", &["happy"], 400.0, 1300.0),
    a("melt", &["happy"], 400.0, 1900.0),
    a("nap", &["sleep", "sleep2"], 1300.0, 15000.0),
    a("sneeze", &["sleepy", "yawn", "startle", "idle"], 330.0, 1400.0),
    a("spin", &["happy"], 400.0, 900.0),
    a("juggle", &["cheer1", "cheer2"], 300.0, 3600.0),
    a("pushups", &["pushdown", "idle"], 380.0, 3040.0),
    a("moonwalk", &["step1", "step2"], 170.0, 2600.0),
    a("breakdance", &["dance1", "dance2"], 120.0, 2600.0),
    a("handstand", &["cheer2"], 400.0, 2600.0),
    a("roll", &["happy"], 400.0, 900.0),
    a("boxing", &["punchL", "idle", "punchR", "idle"], 140.0, 2240.0),
    a("selfie", &["wave1", "wave1", "wink", "happy"], 450.0, 1800.0),
    a("phone", &["idle"], 400.0, 4800.0),
    a("newspaper", &["idle"], 400.0, 5200.0),
    a("fart", &["idle", "wink", "wink", "idle"], 380.0, 1520.0),
    a("burp", &["quack", "happy"], 300.0, 900.0),
    a("eat", &["chew1", "chew2"], 160.0, 2600.0),
    a("drag", &["smokeHold", "smokeUp", "smokeUp", "smokeUp", "idle", "idle", "happy", "happy"], 275.0, 2200.0),
    a("relight", &["happy", "idle", "idle", "idle", "smokeUp", "smokeUp", "smokeUp", "smokeUp", "happy"], 350.0, 3100.0),
    a("bong", &["coffee", "sip", "sip", "sip", "sip", "coffee", "happy"], 350.0, 2450.0),
    a("energy", &["coffee", "sip", "sip", "sip", "coffee"], 380.0, 1900.0),
    a("snus", &["idle", "smokeHold", "smokeHold", "happy"], 400.0, 1600.0),
    a("shisha", &["idle", "smokeUp", "smokeUp", "smokeUp", "smokeUp", "idle", "happy", "happy"], 300.0, 2400.0),
    a("coffee", &["coffee", "coffee", "coffee", "sip", "sip", "coffee", "coffee", "sip", "coffee"], 600.0, 5400.0),
    a("greet", &["wave1", "wave2"], 220.0, 2200.0),
    a("sweep", &["step1", "step2"], 320.0, 3800.0),
    a("glare", &["sleepy"], 2000.0, 2000.0),
    p("tickle", &["cheer1", "happy", "cheer2", "happy"], 110.0, 1700.0),
    p("startle", &["startle"], 400.0, 900.0),
    p("dizzy", &["dizzy1", "dizzy2"], 200.0, 2400.0),
    p("cheer", &["cheer1", "cheer2"], 250.0, 2200.0),
    a("build", &["tapL", "tapR"], 220.0, 5000.0),
];
const DUCK_ACTIONS: &[&str] = &["yawn", "stretch", "preen", "look", "idea", "hop", "peck", "shake", "waddle", "mushroom", "bounce", "sneeze", "spin"];
const CALM_ACTIONS: &[&str] = &["look", "wink", "yawn", "stretch", "coffee", "wave", "blink", "water"];
/// Dosen kippeln statt zu winken: (Winkel, Takt in ms)
const CAN_SWAY: &[(&str, f64, f64)] =
    &[("wave", 0.10, 260.0), ("waveL", 0.10, 260.0), ("cheer", 0.14, 150.0), ("dance", 0.16, 200.0), ("bounce", 0.08, 180.0), ("greet", 0.10, 240.0)];

pub fn action(name: &str) -> Option<&'static Action> {
    ACTIONS.iter().find(|a| a.name == name)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lively {
    Ruhig,
    Normal,
    Lebhaft,
}

/// Einstellungen, die das Verhalten steuern
#[derive(Clone, Debug)]
pub struct Options {
    pub size: f64,
    pub gravity: bool,
    pub walking: bool,
    pub lively: Lively,
    /// 0 aus, 1 leicht, 2 mittel, 3 hart
    pub energy: u8,
    pub mouse_reactions: bool,
    pub on_battery: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { size: 1.0, gravity: true, walking: false, lively: Lively::Ruhig, energy: 0, mouse_reactions: true, on_battery: false }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Kind {
    #[default]
    Heart,
    Star,
    Dust,
    Bang,
    Cloud,
    Drop,
    Steam,
    Fizz,
    Tap,
    Smoke,
    Wisp,
    Ring,
    Glint,
    Gold,
    Snow,
    Bubble,
    Spark,
    Confetti,
    Crumb,
    Food,
    Peel,
    /// Regentropfen, Funken (Wunderkerze, Feuerwerk), Fledermaus
    Rain,
    Ember,
    Bat,
}

#[derive(Clone, Debug, Default)]
pub struct Particle {
    pub kind: Kind,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub life: f64,
    pub seed: f64,
    pub r: f64,
    pub grow: f64,
    /// grünliche Wolke (Pups)
    pub green: bool,
    /// Konfetti und Krümel: Farbe und Form
    pub color: [u8; 3],
    pub shape: u8,
    /// fliegendes Essen: Name im Zubehör, Drehung, Startzeit, schon geschnappt
    pub food: &'static str,
    pub spin: f64,
    pub t0: f64,
    pub hopped: bool,
    /// Rauch: Größe, ausgeatmet; Rauchfaden: Start, Alter, Pixelgröße
    pub big: f64,
    pub exhaled: bool,
    pub x0: f64,
    pub y0: f64,
    pub age: f64,
    pub px: f64,
}

/// später auszuführen (statt `setTimeout`)
#[derive(Clone, Copy, Debug)]
enum Later {
    Squash(f64, f64, f64),
    Sneeze,
    Fart,
    Breakdance,
    Pushup(u8),
    Boxing(u8),
    Selfie,
    MorningWave,
    Greet,
    Sparkle(usize),
    IfFree(&'static str),
    EveningGreet,
    WelcomeSpin,
    Glare(u32),
    LookCorner,
    FogRight,
    FogSay,
    WaveBack(f64, f64),
    Hop,
    Tickle(u8),
    Roll,
    Cheer,
    Exhale,
    Ring(f64, f64, f64),
    Munchies,
    VapeCloud,
    Cough,
    NoseSpray,
    ShishaCloud,
    MouthStar,
    CalmDown,
    CigReset,
    RelightExhale,
    Bubble(bool),
    BuddyCloud(bool),
    Hyper,
    Snus,
    PauseWave,
}

#[derive(Clone, Copy, Debug, Default)]
struct Squash {
    sx: f64,
    sy: f64,
    start: f64,
    ms: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Sleep,
}

/// Wie die Figur auf den Bildschirm kommt (alles in DIP relativ zum Arbeitsbereich)
#[derive(Clone, Debug)]
pub struct Pose {
    pub foot_x: f64,
    pub foot_y: f64,
    /// Größe des Figurbilds auf dem Bildschirm
    pub w: f64,
    pub h: f64,
    /// Oberkante des Bilds relativ zum Drehpunkt
    pub top: f64,
    /// Drehpunkt-Höhe über dem Fuß (0 = Fuß)
    pub pivot_up: f64,
    pub angle: f64,
}

pub struct Pet {
    pub fig: Figure,
    pub opt: Options,
    pub scale: f64,
    pub dw: f64,
    pub dh: f64,
    /// Arbeitsbereich (DIP)
    pub area_w: f64,
    pub area_h: f64,
    pub hour: f64,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub dir: i32,
    pub state: State,
    until: f64,
    pub action: Option<&'static str>,
    pub action_until: f64,
    look_until: f64,
    pub on_ground: bool,
    pub dragging: bool,
    drag_dx: f64,
    drag_dy: f64,
    down_at: (f64, f64, bool),
    drag_trail: Vec<(f64, f64, f64)>,
    frame_t: f64,
    blink_until: f64,
    next_blink: f64,
    beak_until: f64,
    pub happy_until: f64,
    squash: Squash,
    thrown: bool,
    pub sliding: bool,
    bounces: u8,
    roll_start: f64,
    roll_dir: f64,
    flip_until: f64,
    moon_dir: f64,
    pub walk_to: Option<f64>,
    walk_forced: bool,
    /// rennen (Ball, Fangen) oder schleichen
    walk_run: bool,
    walk_slow: bool,
    pub home_x: f64,
    /// ohne Schwerkraft: Fußhöhe, an der sie stehen bleibt
    pub rest_bottom: Option<f64>,
    last_activity: f64,
    pub last_cursor_move: f64,
    last_attention: f64,
    fall_start_y: Option<f64>,
    look: (i32, i32, i32, i32, f64),
    look_target: Option<(f64, f64, f64)>,
    pub cursor: Option<(f64, f64)>,
    /// Luftzug von der Maus für den Rauch (DIP/s, klingt ab)
    air: f64,
    pet_amount: f64,
    hover_since: f64,
    click_times: Vec<f64>,
    circle: (Option<f64>, f64, f64, f64),
    mouse_fx: (f64, f64, f64, f64),
    last_spin: f64,
    flash_until: f64,
    greeted_day: i64,
    pub dnd_until: f64,
    pub particles: Vec<Particle>,
    later: Vec<(f64, Later)>,
    rng: u64,
    /// Figur wurde abgesetzt: neuer Stammplatz (x, Fußhöhe ohne Schwerkraft) zum Speichern
    pub save_home: Option<(f64, Option<f64>)>,
    /// Rechtsklick auf die Figur: Menü öffnen
    pub want_menu: bool,
    /// Strg + Mausrad: neue Größe zum Speichern
    pub want_size: Option<f64>,
    /// Dosen: Kondenstropfen (Spalte, Zeile, Tempo, Pause bis) und Lasche
    drops: Vec<(i32, f64, f64, f64)>,
    next_drop: f64,
    tab_until: f64,
    steam_acc: f64,
    /// Alltag: Tippen, Programme, Sprechblasen
    pub day: alltag::Alltag,
    /// Pflege: Laune, Essen, Streicheln, Kitzeln
    pub care: pflege::Care,
    /// getragenes Zubehör
    pub items: crate::scene::Items<'static>,
    /// tägliches Geschenk
    pub gift: geschenk::Gift,
    /// Mund-Teile und Effekte
    pub smoke: rauchen::Smoke,
    /// Fokus-Timer, Trinken, Pausen, Wecker
    pub when: termine::Termine,
    /// Feiertage, Saison, Wetter, Schnee
    pub saison: saison::Saison,
    /// Ball, Korb, Anschleichen, Fangen
    pub spiel: spiel::Spiel,
    /// auf Fenstern sitzen, Parkour, Klettern
    pub win: fenster::Fenster,
    /// Ausflug auf den Nachbar-Bildschirm
    pub trip: fenster::Trip,
    /// zweite Figur, zusammen spielen
    pub friends: freunde::Freunde,
    /// Claude Code, Wiedersehen, Persönlichkeit, Desktop, Flora, Mikrofon
    pub env: umwelt::Umwelt,
    /// Uhr der Figur beim letzten update (ms)
    clock: f64,
    /// Teile in Gold (seltenes Geschenk)
    gold: Vec<String>,
}

impl Pet {
    #[allow(clippy::too_many_arguments)]
    pub fn new(fig: Figure, opt: Options, area_w: f64, area_h: f64, home_x: Option<f64>, rest_bottom: Option<f64>, t: f64, seed: u64) -> Pet {
        let mut pet = Pet {
            fig,
            opt,
            scale: 1.0,
            dw: 1.0,
            dh: 1.0,
            area_w,
            area_h,
            hour: 12.0,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            dir: -1,
            state: State::Idle,
            until: t + 2500.0,
            action: None,
            action_until: 0.0,
            look_until: 0.0,
            on_ground: false,
            dragging: false,
            drag_dx: 0.0,
            drag_dy: 0.0,
            down_at: (0.0, 0.0, false),
            drag_trail: Vec::new(),
            frame_t: 0.0,
            blink_until: 0.0,
            next_blink: t + 2000.0,
            beak_until: 0.0,
            happy_until: 0.0,
            squash: Squash::default(),
            thrown: false,
            sliding: false,
            bounces: 0,
            roll_start: f64::NEG_INFINITY,
            roll_dir: 1.0,
            flip_until: 0.0,
            moon_dir: -1.0,
            walk_to: None,
            walk_forced: false,
            home_x: 0.0,
            rest_bottom,
            last_activity: t,
            last_cursor_move: t,
            last_attention: t,
            fall_start_y: None,
            look: (0, 0, 0, 0, 0.0),
            look_target: None,
            cursor: None,
            air: 0.0,
            pet_amount: 0.0,
            hover_since: 0.0,
            click_times: Vec::new(),
            circle: (None, 0.0, 0.0, 0.0),
            mouse_fx: (0.0, -1.0, -1.0, 0.0),
            last_spin: 0.0,
            flash_until: 0.0,
            greeted_day: -1,
            dnd_until: 0.0,
            particles: Vec::new(),
            later: Vec::new(),
            rng: seed | 1,
            save_home: None,
            want_menu: false,
            want_size: None,
            drops: Vec::new(),
            next_drop: 0.0,
            tab_until: 0.0,
            steam_acc: 0.0,
            day: alltag::Alltag::default(),
            care: pflege::Care::new(),
            items: crate::scene::Items { cig_left: 9.0, ..Default::default() },
            gift: geschenk::Gift::default(),
            smoke: rauchen::Smoke::default(),
            gold: Vec::new(),
            when: termine::Termine::new(),
            saison: saison::Saison::default(),
            spiel: spiel::Spiel::default(),
            win: fenster::Fenster::default(),
            trip: fenster::Trip::default(),
            friends: freunde::Freunde::default(),
            env: umwelt::Umwelt::default(),
            walk_run: false,
            walk_slow: false,
            clock: 0.0,
        };
        pet.apply_size(pet.opt.size);
        if !pet.opt.gravity && pet.rest_bottom.is_none() {
            pet.rest_bottom = None;
        }
        let default_x = pet.area_w - pet.dw - pet.edge().max(24.0);
        pet.x = home_x.map_or(default_x, |h| h.clamp(pet.edge(), (pet.area_w - pet.dw - pet.edge()).max(pet.edge())));
        pet.home_x = pet.x;
        pet.y = pet.ground_y();
        pet.on_ground = true;
        // Begrüßung beim Start
        pet.after(t, 900.0, Later::Greet);
        pet
    }

    /// Figur wechseln (Farbe, Größen-Version), Platz bleibt
    /// Gold-Teile setzen (Gold wieder aus: Farben aus der Figur neu laden)
    pub fn set_gold(&mut self, keys: Vec<String>, fresh: Figure) {
        if keys != self.gold {
            self.gold = keys;
            let mut fig = fresh;
            crate::scene::apply_gold(&mut fig, &self.gold);
            self.fig = fig;
        }
    }

    pub fn set_figure(&mut self, mut fig: Figure) {
        let foot = self.y + self.dh;
        crate::scene::apply_gold(&mut fig, &self.gold);
        self.fig = fig;
        self.apply_size(self.opt.size);
        self.y = foot - self.dh;
        self.action = None;
        self.clamp_x();
    }

    pub fn apply_size(&mut self, size: f64) {
        self.opt.size = size.clamp(MIN_SIZE, MAX_SIZE);
        self.scale = self.fig.scale * self.opt.size;
        self.dw = self.fig.width as f64 * self.scale;
        self.dh = self.fig.height as f64 * self.scale;
    }

    pub fn set_size(&mut self, size: f64) {
        let foot = self.y + self.dh;
        let cx = self.x + self.dw / 2.0;
        self.apply_size(size);
        self.y = (foot - self.dh).min(self.bottom_y());
        self.x = cx - self.dw / 2.0;
        self.clamp_x();
    }

    pub fn set_area(&mut self, w: f64, h: f64) {
        let ground = self.on_ground && !self.dragging;
        self.area_w = w;
        self.area_h = h;
        self.clamp_x();
        if ground || self.y > self.bottom_y() {
            self.y = self.ground_y();
        }
    }

    fn clamp_x(&mut self) {
        let (lo, hi) = (self.edge(), (self.area_w - self.dw - self.edge()).max(self.edge()));
        self.x = self.x.clamp(lo, hi);
    }

    // ---------- kleine Helfer ----------
    fn rand(&mut self, lo: f64, hi: f64) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        lo + (self.rng >> 11) as f64 / (1u64 << 53) as f64 * (hi - lo)
    }
    fn chance(&mut self) -> f64 {
        self.rand(0.0, 1.0)
    }
    pub fn front(&self) -> bool {
        self.fig.flag("front")
    }
    fn pm(&self) -> f64 {
        self.fig.pm.max(1) as f64
    }
    fn pad(&self) -> f64 {
        self.fig.pad.max(0) as f64
    }
    pub fn edge(&self) -> f64 {
        (36f64.max(js_round(self.pad() * self.scale * 1.2))).min((self.area_w - self.dw) / 2.0).max(0.0)
    }
    pub fn bottom_y(&self) -> f64 {
        self.area_h - self.dh
    }
    pub fn ground_y(&self) -> f64 {
        if let Some(g) = self.perch_ground() {
            return g;
        }
        match (self.opt.gravity, self.rest_bottom) {
            (false, Some(b)) => self.bottom_y().min((b - self.dh).max(0.0)),
            _ => self.bottom_y(),
        }
    }
    pub fn flipped(&self) -> bool {
        !self.front() && self.dir < 0
    }
    pub fn hard_save(&self) -> bool {
        self.opt.energy >= 3
    }
    pub fn dnd(&self, now_ms: f64) -> bool {
        now_ms < self.dnd_until
    }
    fn late(&self) -> bool {
        self.hour >= 21.0 || self.hour < 6.0
    }
    pub fn acting(&self, t: f64) -> bool {
        self.action.is_some() && self.action_until > t
    }
    fn act(&self) -> Option<&'static Action> {
        self.action.and_then(action)
    }
    fn priority_acting(&self, t: f64) -> bool {
        self.acting(t) && self.act().is_some_and(|a| a.priority)
    }
    pub fn walking_now(&self) -> bool {
        self.walk_to.is_some()
    }
    pub fn mood(&self, t: f64) -> &'static str {
        if self.dnd(t) {
            return "sleep";
        }
        let quiet = t - self.last_activity;
        let (tired, sleep) = if self.late() { (4.0, 7.0) } else { (6.0, 12.0) };
        if quiet > sleep * 60000.0 {
            "sleep"
        } else if quiet > tired * 60000.0 {
            "tired"
        } else {
            "awake"
        }
    }
    fn squash(&mut self, sx: f64, sy: f64, ms: f64, t: f64) {
        self.squash = Squash { sx, sy, start: t, ms };
    }
    fn squash_now(&self, t: f64) -> (f64, f64) {
        let q = self.squash;
        if q.ms <= 0.0 {
            return (1.0, 1.0);
        }
        let k = (1.0 - (t - q.start) / q.ms).max(0.0);
        if k == 0.0 {
            return (1.0, 1.0);
        }
        let e = k * k;
        (1.0 + (q.sx - 1.0) * e, 1.0 + (q.sy - 1.0) * e)
    }
    fn after(&mut self, t: f64, ms: f64, what: Later) {
        self.later.push((t + ms, what));
    }
    fn turn_to(&mut self, dir: i32, t: f64) {
        if dir == self.dir {
            return;
        }
        self.dir = dir;
        if !self.front() {
            self.squash(0.7, 1.03, 110.0, t);
        }
    }

    pub fn spawn(&mut self, kind: Kind, x: f64, y: f64) {
        if self.hard_save() && !matches!(kind, Kind::Heart | Kind::Bang | Kind::Star) {
            return;
        }
        let vy = match kind {
            Kind::Heart => self.rand(-70.0, -45.0),
            Kind::Star => self.rand(-110.0, -60.0),
            Kind::Bang => -40.0,
            _ => self.rand(-130.0, -70.0),
        };
        let vx = if kind == Kind::Bang { 0.0 } else { self.rand(-35.0, 35.0) };
        let seed = self.rand(0.0, std::f64::consts::TAU);
        self.particles.push(Particle { kind, x, y, vx, vy, life: 1.0, seed, r: 0.0, grow: 0.0, green: false, ..Default::default() });
    }
    fn hearts(&mut self, n: usize) {
        for _ in 0..n {
            let (x, y) = (self.x + self.rand(0.0, self.dw), self.y + self.rand(0.0, self.dh * 0.3));
            self.spawn(Kind::Heart, x, y);
        }
    }
    pub fn sparkle(&mut self, n: usize) {
        for _ in 0..n {
            let (x, y) = (self.x + self.rand(0.0, self.dw), self.y + self.rand(0.0, self.dh * 0.4));
            self.spawn(Kind::Star, x, y);
        }
    }
    fn mouth_point(&self) -> (f64, f64) {
        let (c, r) = self.fig.anchor("mouth").unwrap_or(((self.fig.width as f64 * 0.7) as i32, (self.fig.height as f64 * 0.45) as i32));
        let col = if self.flipped() { self.fig.width as f64 - 1.0 - c as f64 } else { c as f64 };
        (self.x + col * self.scale, self.y + r as f64 * self.scale)
    }

    // ---------- Aktionen ----------
    pub fn start_action(&mut self, name: &'static str, t: f64) {
        let Some(a) = action(name) else { return };
        self.action = Some(a.name);
        self.action_until = t + a.ms;
        match name {
            "look" if !self.front() => self.look_until = t + a.ms,
            "hop" => {
                self.on_ground = false;
                self.vy = -320.0;
                self.squash(0.9, 1.12, 160.0, t);
            }
            "bounce" => {
                self.bounces = 2;
                self.on_ground = false;
                self.vy = -240.0;
                self.squash(0.9, 1.1, 140.0, t);
            }
            "melt" => self.squash(1.45, 0.5, a.ms, t),
            "alarm" => {
                self.state = State::Idle;
                self.until = t + a.ms;
            }
            "spin" => self.roll_start = t,
            "roll" => {
                self.roll_start = t;
                self.roll_dir = if self.chance() < 0.5 { -1.0 } else { 1.0 };
            }
            "breakdance" => self.after(t, 1000.0, Later::Breakdance),
            "handstand" => self.flip_until = t + a.ms,
            "moonwalk" => self.moon_dir = if self.flipped() { 1.0 } else { -1.0 },
            "pushups" => (1..=4).for_each(|i| self.after(t, i as f64 * 760.0, Later::Pushup(i))),
            "boxing" => (0..8).for_each(|i| self.after(t, 140.0 + i as f64 * 280.0, Later::Boxing(i))),
            "selfie" => self.after(t, 900.0, Later::Selfie),
            "fart" => self.after(t, 350.0, Later::Fart),
            "burp" => {
                let (mx, my) = self.mouth_point();
                for _ in 0..3 {
                    let (vx, vy) = (self.rand(-20.0, 20.0), self.rand(-20.0, -8.0));
                    self.particles.push(Particle {
                        kind: Kind::Cloud,
                        x: mx,
                        y: my,
                        vx,
                        vy,
                        life: 0.7,
                        seed: 0.0,
                        r: 2.0,
                        grow: 6.0,
                        green: false,
                        ..Default::default()
                    });
                }
                self.squash(1.1, 0.9, 140.0, t);
            }
            "sneeze" => self.after(t, 700.0, Later::Sneeze),
            _ => {}
        }
    }

    pub fn react(&mut self, name: &'static str, t: f64) {
        self.start_action(name, t);
        if matches!(name, "startle" | "cheer" | "tickle") {
            self.pop_tab(t);
        }
        let head_x = self.x + self.dw * if self.front() { 0.5 } else { 0.62 };
        match name {
            "startle" => {
                self.on_ground = false;
                self.vy = -300.0;
                self.squash(0.88, 1.15, 180.0, t);
                self.spawn(Kind::Bang, head_x, self.y - 4.0);
            }
            "cheer" => {
                self.on_ground = false;
                self.vy = -380.0;
                self.squash(0.88, 1.15, 180.0, t);
                self.sparkle(8);
            }
            _ => {}
        }
    }

    /// Dose: Lasche springt auf, Bläschen sprudeln
    fn pop_tab(&mut self, t: f64) {
        if !self.fig.flag("fizzy") || self.fig.pm <= 1 {
            return;
        }
        self.tab_until = t + 800.0;
        let (fc, fr) = self.fig.anchor_f("fizz").unwrap_or((11.5, 2.0));
        let x = self.x + if self.flipped() { self.fig.width as f64 - fc } else { fc } * self.scale;
        let y = self.y + fr * self.scale;
        for _ in 0..10 {
            let (vx, vy) = (self.rand(-40.0, 40.0), self.rand(-120.0, -60.0));
            self.particles.push(Particle {
                kind: Kind::Fizz,
                x,
                y,
                vx,
                vy,
                life: 1.0,
                seed: 0.0,
                r: 0.0,
                grow: 0.0,
                green: false,
                ..Default::default()
            });
        }
    }

    /// Kondenstropfen an der Dose, Dampf bei heißen Getränken (wie `updateCanFx` / `updateSteam`)
    fn update_ambient(&mut self, dt: f64, t: f64) {
        if !self.fig.flag("fizzy") || self.fig.pm <= 1 {
            self.drops.clear();
        } else {
            if !self.hard_save() && t > self.next_drop && self.drops.len() < 3 {
                self.next_drop = t + self.rand(2500.0, 7000.0);
                let h = self.fig.height as f64;
                let x = js_round(self.rand(3.0, self.fig.width as f64 - 4.0)) as i32;
                let (y, v) = (self.rand(h * 0.15, h * 0.45), self.rand(5.0, 10.0));
                self.drops.push((x, y, v, 0.0));
            }
            for i in 0..self.drops.len() {
                if t < self.drops[i].3 {
                    continue;
                }
                self.drops[i].1 += self.drops[i].2 * dt;
                if self.chance() < dt * 0.6 {
                    self.drops[i].3 = t + self.rand(200.0, 900.0);
                }
            }
            let h = self.fig.height as f64;
            self.drops.retain(|d| d.1 < h - 6.0);
        }
        if !self.fig.flag("steams") || self.hard_save() || self.state == State::Sleep {
            return;
        }
        let morning = self.hour >= 5.0 && self.hour < 11.0;
        self.steam_acc += dt * (0.8 + if morning { 1.6 } else { 0.0 });
        while self.steam_acc >= 1.0 {
            self.steam_acc -= 1.0;
            let x = self.x + self.dw * self.rand(0.3, 0.6);
            let (vx, vy) = (self.rand(-6.0, 6.0), self.rand(-28.0, -18.0));
            self.particles.push(Particle {
                kind: Kind::Steam,
                x,
                y: self.y + self.dh * 0.35,
                vx,
                vy,
                life: 1.0,
                seed: 0.0,
                r: 0.0,
                grow: 0.0,
                green: false,
                ..Default::default()
            });
        }
    }

    fn run_later(&mut self, what: Later, t: f64) {
        match what {
            Later::Squash(sx, sy, ms) => self.squash(sx, sy, ms, t),
            Later::Breakdance => {
                if self.action == Some("breakdance") {
                    self.roll_start = t;
                }
            }
            Later::Pushup(i) => {
                if self.action != Some("pushups") {
                    return;
                }
                self.squash(1.08, 0.9, 160.0, t);
                if i == 4 {
                    let (x, y) = self.grid_point(self.fig.width as f64 * 0.75, 2.0);
                    self.particles.push(Particle {
                        kind: Kind::Drop,
                        x,
                        y,
                        vx: 20.0,
                        vy: -20.0,
                        life: 0.6,
                        seed: 0.0,
                        r: 0.0,
                        grow: 0.0,
                        green: false,
                        ..Default::default()
                    });
                }
            }
            Later::Boxing(i) => {
                if self.action != Some("boxing") {
                    return;
                }
                let side = if i % 2 == 1 { 1.1 } else { -0.1 };
                let p = Particle {
                    kind: Kind::Dust,
                    x: self.x + self.dw * side,
                    y: self.y + self.dh * 0.35,
                    vx: if side > 0.5 { 40.0 } else { -40.0 },
                    vy: -10.0,
                    life: 0.5,
                    seed: 0.0,
                    r: 0.0,
                    grow: 0.0,
                    green: false,
                    ..Default::default()
                };
                if !self.hard_save() {
                    self.particles.push(p);
                }
            }
            Later::Selfie => {
                if self.action == Some("selfie") {
                    self.flash_until = t + 260.0;
                }
            }
            Later::Fart => {
                if self.action != Some("fart") {
                    return;
                }
                let flip = self.flipped();
                let back = if flip { self.x + self.dw * 0.9 } else { self.x + self.dw * 0.1 };
                for _ in 0..7 {
                    let x = back + self.rand(-4.0, 4.0);
                    let vx = if flip { 1.0 } else { -1.0 } * self.rand(10.0, 30.0);
                    let vy = self.rand(-18.0, -4.0);
                    let r = self.rand(2.0, 4.0) * self.opt.size.max(0.6);
                    let grow = self.rand(6.0, 12.0);
                    self.particles.push(Particle {
                        kind: Kind::Cloud,
                        x,
                        y: self.y + self.dh * 0.85,
                        vx,
                        vy,
                        life: 1.0,
                        seed: 0.0,
                        r,
                        grow,
                        green: true,
                        ..Default::default()
                    });
                }
                self.squash(1.06, 0.95, 120.0, t);
                self.look_target = Some((self.x + self.dw * 3.0, self.y - 40.0, t + 900.0));
            }
            Later::Sneeze => {
                if self.action != Some("sneeze") {
                    return;
                }
                let (mx, my) = self.mouth_point();
                for _ in 0..7 {
                    let (vx, vy) = (self.rand(-90.0, 90.0), self.rand(-60.0, 10.0));
                    if !self.hard_save() {
                        self.particles.push(Particle {
                            kind: Kind::Dust,
                            x: mx,
                            y: my,
                            vx,
                            vy,
                            life: 1.0,
                            seed: 0.0,
                            r: 0.0,
                            grow: 0.0,
                            green: false,
                            ..Default::default()
                        });
                    }
                }
                if self.on_ground {
                    self.on_ground = false;
                    self.vy = -180.0;
                }
                self.squash(1.2, 0.85, 160.0, t);
            }
            Later::WaveBack(x, y) => self.wave_back(x, y, t),
            Later::Sparkle(n) => self.sparkle(n),
            Later::IfFree(a) => {
                if !self.acting(t) {
                    self.start_action(a, t);
                }
            }
            Later::EveningGreet => {
                if !self.acting(t) {
                    self.start_action("greet", t);
                    self.day.name_until = t + 2500.0;
                }
            }
            Later::WelcomeSpin => {
                self.start_action("spin", t);
                self.sparkle(8);
            }
            Later::Glare(n) => self.glare(n, t),
            Later::LookCorner => {
                self.start_action("look", t);
                self.look_target = Some((0.0, 0.0, t + 2000.0));
            }
            Later::FogRight => self.look_target = Some((self.x + self.dw + 300.0, self.y + self.dh / 2.0, t + 1100.0)),
            Later::FogSay => self.say("Wo bin ich? ❓", 2200.0, false, t),
            Later::Greet => {
                if self.dnd(t) {
                    return;
                }
                if self.front() {
                    self.start_action("wave", t);
                } else {
                    self.start_action("stretch", t);
                    self.after(t, 1300.0, Later::Hop);
                }
            }
            Later::Hop => self.start_action("hop", t),
            Later::Tickle(i) => {
                let odd = i % 2 == 1;
                self.squash(if odd { 1.1 } else { 0.92 }, if odd { 0.92 } else { 1.1 }, 100.0, t);
                let (x, y) = (self.x + self.dw * self.rand(0.1, 0.9), self.y + self.dh * self.rand(0.0, 0.4));
                self.spawn(if odd { Kind::Heart } else { Kind::Star }, x, y);
            }
            Later::Roll => self.roll_start = t,
            Later::Cheer => self.react("cheer", t),
            w @ (Later::Exhale
            | Later::Ring(..)
            | Later::Munchies
            | Later::VapeCloud
            | Later::Cough
            | Later::NoseSpray
            | Later::ShishaCloud
            | Later::MouthStar
            | Later::CalmDown
            | Later::CigReset
            | Later::RelightExhale) => self.smoke_later(w, t),
            w @ (Later::Bubble(_) | Later::BuddyCloud(_) | Later::Hyper | Later::Snus) => self.buddy_later(w, t),
            Later::PauseWave => self.start_action(if self.front() { "wave" } else { "hop" }, t),
            Later::MorningWave => {
                if !self.dnd(t) {
                    self.start_action(if self.front() { "wave" } else { "hop" }, t);
                    self.sparkle(4);
                }
            }
        }
    }

    /// Punkt im Figurraster → Bildschirm
    fn grid_point(&self, col: f64, row: f64) -> (f64, f64) {
        let c = if self.flipped() { self.fig.width as f64 - 1.0 - col } else { col };
        (self.x + c * self.scale, self.y + row * self.scale)
    }

    /// aufwecken (Maus bewegt, angeklickt)
    pub fn wake(&mut self, t: f64, day: i64) {
        if self.dnd(t) {
            return;
        }
        let away = t - self.last_activity;
        self.last_activity = t;
        let busy = self.priority_acting(t);
        if self.action == Some("nap") {
            self.action = None;
        }
        if self.state == State::Sleep {
            self.state = State::Idle;
            self.until = t + 2500.0;
            if !busy {
                self.start_action("stretch", t);
            }
            if self.hour >= 5.0 && self.hour < 11.0 && self.greeted_day != day {
                self.greeted_day = day;
                self.after(t, 1350.0, Later::MorningWave);
            }
        } else if away > 10.0 * 60000.0 && !busy {
            self.start_action(if self.front() { "wave" } else { "hop" }, t);
            self.hearts(2);
        }
    }

    fn cheer_up(&mut self, t: f64) {
        if self.action == Some("sad") {
            self.action = None;
            self.hearts(3);
        }
        self.last_attention = t;
    }

    // ---------- Bild ----------
    fn action_frame(&self, t: f64) -> &'static str {
        match self.act() {
            Some(a) if !a.frames.is_empty() => a.frames[(t / a.step).floor() as usize % a.frames.len()],
            _ => "idle",
        }
    }

    /// welche Pose gerade zu sehen ist (feste Rangfolge wie `currentFrame`)
    pub fn current_frame(&self, t: f64) -> &'static str {
        let alt = |ms: f64, a: &'static str, b: &'static str| if (t / ms).floor() as i64 % 2 == 1 { a } else { b };
        if self.dragging {
            if let Some(side) = self.win.edge_under {
                return if side == Side::Top { "happy" } else { "reach" };
            }
            return alt(140.0, "drag1", "drag2");
        }
        if self.sliding {
            return "slide";
        }
        if let Some(p) = self.win.perch.filter(|p| p.side != Side::Top) {
            if self.action == Some("nap") && self.acting(t) {
                return alt(1300.0, "sleep2", "sleep");
            }
            if p.climbing {
                return alt(300.0, "reach", "drag1");
            }
            return "reach";
        }
        if self.priority_acting(t) {
            return self.action_frame(t);
        }
        if !self.on_ground {
            return if self.beak_until > t { "quack" } else { "flap" };
        }
        if self.beak_until > t {
            return "quack";
        }
        if self.state == State::Sleep {
            return alt(1300.0, "sleep2", "sleep");
        }
        if self.is_typing(t) {
            if let Some(f) = self.typing_frame() {
                return f;
            }
        }
        match self.mic_mouth(t) {
            1 => return "quack",
            2 => return "talk",
            _ => {}
        }
        if self.walk_to.is_some() {
            return alt(200.0, "step1", "step2");
        }
        // sitzt auf einer Fensterkante und lässt die Beine baumeln
        if self.win.perch.is_some_and(|p| p.sit) && !self.acting(t) && self.happy_until <= t {
            return alt(650.0, "step1", "step2");
        }
        if self.happy_until > t {
            return "happy";
        }
        if self.hover_since > 0.0 && t - self.hover_since > 800.0 {
            return if self.front() { "reach" } else { "happy" };
        }
        if self.acting(t) && self.act().is_some_and(|a| !a.frames.is_empty()) {
            return self.action_frame(t);
        }
        if self.blink_until > t {
            return "blink";
        }
        let base = if self.mood(t) == "tired" { "sleepy" } else { "idle" };
        if self.frame_t % 3.4 < 1.5 { "breathe" } else { base }
    }

    /// Tipp-Pose (Flügel oben/unten); die Namen kommen aus der Figur
    fn typing_frame(&self) -> Option<&'static str> {
        let frames = self.fig.flag_list("typingFrames");
        let name = frames.get(self.day.wing_down as usize)?;
        TYPING_FRAMES.iter().find(|f| **f == name.as_str()).copied()
    }

    /// Pupillen Richtung Mauszeiger (−1…1), mit kurzer Verzögerung
    pub fn look_offset(&mut self, t: f64, flip: bool) -> (i32, i32) {
        let alt = |ms: f64| if (t / ms).floor() as i64 % 2 == 1 { 1 } else { -1 };
        if self.is_typing(t) {
            return (if self.front() { 0 } else { 1 }, 1);
        }
        if self.hard_save() {
            return (0, 0);
        }
        if self.acting(t) {
            match self.action {
                Some("look") => return (alt(500.0), 0),
                Some("mushroom") => return (1, 1),
                Some("phone") => return (if self.front() { -1 } else { 0 }, 1),
                Some("newspaper") => return (alt(700.0), 1),
                _ => {}
            }
        }
        let target = match self.look_target {
            Some((x, y, until)) if until > t => Some((x, y)),
            _ if self.friend_look(t).is_some() => self.friend_look(t),
            _ => {
                let Some(c) = self.cursor else { return (0, 0) };
                if t - self.last_cursor_move > 9000.0 && (t / 1000.0).floor() as i64 % 23 >= 2 {
                    return (0, 0);
                }
                Some(c)
            }
        };
        let Some((tx, ty)) = target else { return (0, 0) };
        let (col, row) = self.fig.eye.positions.first().map_or((0, 0), |p| (p[0], p[1]));
        let w = self.fig.width as f64;
        let ex = self.x
            + if self.front() {
                w / 2.0
            } else if flip {
                w - 1.0 - col as f64
            } else {
                col as f64
            } * self.scale;
        let ey = self.y + row as f64 * self.scale;
        let vx = (tx - ex) * if flip { -1.0 } else { 1.0 };
        let vy = ty - ey;
        let want = (
            if vx > 30.0 {
                1
            } else if vx < -30.0 {
                -1
            } else {
                0
            },
            if vy < -50.0 {
                -1
            } else if vy > 50.0 {
                1
            } else {
                0
            },
        );
        if want.0 != self.look.2 || want.1 != self.look.3 {
            self.look.2 = want.0;
            self.look.3 = want.1;
            self.look.4 = t;
        }
        if t - self.look.4 > 280.0 {
            self.look.0 = self.look.2;
            self.look.1 = self.look.3;
        }
        (self.look.0, self.look.1)
    }

    /// was zu malen ist
    pub fn scene(&mut self, t: f64) -> (Scene<'static>, &'static str) {
        let flip = self.flipped();
        let frame = self.current_frame(t);
        let look = self.look_offset(t, flip);
        let action = if self.acting(t) { self.action } else { None };
        let since = action.and_then(action_ms).map_or(0.0, |ms| t - (self.action_until - ms));
        let tint = if self.hard_save() { None } else { daylight_tint(self.hour) };
        let drops = self.drops.iter().map(|d| (d.0, d.1)).collect();
        let typing = self.is_typing(t).then_some((self.day.wing_down, if self.day.pressed_until > t { self.day.pressed_key } else { None }));
        let app = if self.day.app_reactions && self.state != State::Sleep && !self.hard_save() { self.day.app } else { None };
        let sweat = (self.day.sweat_until > t).then_some(1.0 - (self.day.sweat_until - t) / 2200.0);
        let stack = self.stack_now(self.day.stack_day);
        let scene = Scene {
            look,
            action,
            since,
            t,
            tint,
            flash: self.flash_until > t,
            fx: !self.hard_save(),
            drops,
            tab: t < self.tab_until,
            typing,
            app,
            sweat,
            stack,
            items: crate::scene::Items { hat: self.active_hat(t), ..self.items.clone() },
            sleep: self.state == State::Sleep,
            beak: self.beak_until > t,
            mouth_use: self.mouth_use_ms(t),
            stoned: self.smoke.stoned_until > t,
            munchies: self.smoke.munchies_until > t && self.day.chatty,
            snus: self.smoke.snus_until > t,
            season: self.season_scene(t),
            ..Scene::plain(frame, flip)
        };
        (scene, frame)
    }

    /// Lage des Figurbilds auf dem Bildschirm (Stauchen, Drehen, Kippeln)
    pub fn pose(&self, t: f64) -> Pose {
        let (mut sx, mut sy) = self.squash_now(t);
        if self.sliding {
            sx *= 1.18;
            sy *= 0.82;
        }
        let pad = self.pad();
        let (sw, sh) = (self.fig.width as f64 + pad * 2.0, self.fig.height as f64 + pad * 2.0);
        let (w, h) = (sw * self.scale * sx, sh * self.scale * sy);
        let foot_x = self.x + self.dw / 2.0;
        let foot_y = self.y + self.dh;
        let up = (self.fig.height as f64 + pad) * self.scale * sy;
        let roll = t - self.roll_start;
        if self.flip_until > t {
            let angle = std::f64::consts::PI + (t / 160.0).sin() * 0.06;
            return Pose { foot_x, foot_y, w, h, top: self.dh / 2.0 - up, pivot_up: self.dh / 2.0, angle };
        }
        if (0.0..900.0).contains(&roll) {
            let angle = roll / 900.0 * std::f64::consts::TAU;
            return Pose { foot_x, foot_y, w, h, top: self.dh / 2.0 - up, pivot_up: self.dh / 2.0, angle };
        }
        Pose { foot_x, foot_y, w, h, top: -up, pivot_up: 0.0, angle: self.can_tilt(t) + self.wetter_lean(t) }
    }

    fn can_tilt(&self, t: f64) -> f64 {
        if !self.fig.flag("fizzy") || self.fig.pm <= 1 || self.dragging || !self.on_ground {
            return 0.0;
        }
        if !self.acting(t) {
            return if self.day.pressed_until > t { if self.day.wing_down { 0.025 } else { -0.025 } } else { 0.0 };
        }
        CAN_SWAY.iter().find(|(n, _, _)| Some(*n) == self.action).map_or(0.0, |(_, amp, ms)| (t / ms * std::f64::consts::PI).sin() * amp)
    }

    /// Schatten: Mitte, Höhe, Halbachsen, Deckkraft
    pub fn shadow(&self) -> (f64, f64, f64, f64, f64) {
        let lift = (self.ground_y() - self.y).max(0.0);
        let k = (1.0 - lift / 400.0).max(0.35);
        let sp = self.scale * self.pm();
        (
            self.x + self.dw * if self.front() { 0.5 } else { 0.42 },
            self.ground_y() + self.dh - sp,
            self.dw * 0.36 * k,
            (sp * 1.6 * k).max(1.0),
            0.22 * k,
        )
    }

    pub fn sleeping_now(&self, t: f64) -> bool {
        self.state == State::Sleep || (self.action == Some("nap") && self.acting(t))
    }
    pub fn dizzy_now(&self, t: f64) -> bool {
        self.action == Some("dizzy") && self.acting(t)
    }

    // ---------- Ablauf ----------
    pub fn update(&mut self, dt: f64, t: f64) {
        self.clock = t;
        let due: Vec<Later> = {
            let mut due = Vec::new();
            self.later.retain(|(at, what)| {
                if *at <= t {
                    due.push(*what);
                    false
                } else {
                    true
                }
            });
            due
        };
        for what in due {
            self.run_later(what, t);
        }
        self.frame_t += dt;
        self.update_particles(dt);
        // Ball fliegt auch weiter, während man die Figur hält
        self.update_ball(dt, t);
        self.update_rps(t);
        self.update_wetter(dt, t);
        self.update_food(dt, t);
        self.update_meal(t);
        self.update_gift(dt, t);
        self.update_mouth(dt, t);
        self.update_buddy(t);
        self.update_reminders(t);
        self.pet_amount = (self.pet_amount - 500.0 * dt).max(0.0);
        if t > self.next_blink {
            let tired = self.mood(t) == "tired";
            self.blink_until = t + if tired { self.rand(320.0, 420.0) } else { self.rand(110.0, 170.0) };
            self.next_blink = if self.chance() < 0.15 { t + self.rand(260.0, 360.0) } else { t + self.rand(3000.0, 7000.0) };
        }
        if self.dragging {
            self.probe_edge(t);
            return;
        }
        self.check_perch_edge();
        // im Wetter-Spiel bleibt die Figur im Feld: kein Herumlaufen, Klettern, Ausflüge
        if self.spiel.wetter.is_none() {
            self.update_pounce(dt, t);
            self.update_return_home(t);
            self.update_app_life(t);
            self.update_claude(t);
            self.update_day_moments(t);
            self.update_trip(t);
            self.update_parkour(t);
            self.update_climb(dt, t);
            self.duo_tick(t);
            self.update_duo(t);
            self.update_welcome(t);
            self.update_sweep(t);
            self.update_walk(dt, t);
        }
        let k = self.opt.size.max(0.6);
        if self.acting(t) && self.on_ground {
            let (lo, hi) = (self.edge(), self.area_w - self.dw - self.edge());
            if self.action == Some("moonwalk") {
                self.x = (self.x + self.moon_dir * 34.0 * k * dt).clamp(lo, hi.max(lo));
            }
            if self.action == Some("roll") {
                self.x = (self.x + self.roll_dir * 110.0 * k * dt).clamp(lo, hi.max(lo));
            }
        }
        if self.sliding {
            self.update_slide(dt, t);
            return;
        }
        if !self.on_ground {
            self.vy += GRAVITY * dt;
            let prev_y = self.y;
            self.y += self.vy * dt * self.opt.size.max(0.4);
            if self.land_on_window(prev_y, t) {
                return;
            }
            if self.vx != 0.0 {
                self.x += self.vx * dt;
                let (lo, hi) = (self.edge(), (self.area_w - self.dw - self.edge()).max(self.edge()));
                if self.x < lo || self.x > hi {
                    self.x = self.x.clamp(lo, hi);
                    self.vx *= -0.55;
                    self.squash(0.8, 1.1, 120.0, t);
                }
                if self.y < 0.0 {
                    self.y = 0.0;
                    self.vy = self.vy.abs() * 0.3;
                }
            }
            if self.y >= self.ground_y() {
                self.land(t);
            }
            return;
        }
        self.y = self.ground_y();
        self.update_focus_typing(dt, t);
        self.update_season(dt, t);
        self.update_catch(t);
        self.update_ambient(dt, t);
        self.update_fizz(dt, t);
        if self.is_typing(t) || self.mic_mouth(t) > 0 {
            return;
        }
        if self.state == State::Sleep && !self.front() && self.chance() < dt / 25.0 {
            self.turn_to(-self.dir, t);
        }
        if self.state == State::Idle && self.mood(t) == "sleep" {
            self.until = 0.0;
        }
        if t > self.until {
            self.pick_state(t);
        }
        if self.state == State::Idle && !self.dnd(t) && self.walk_to.is_none() {
            self.face_cursor(t);
        }
    }

    fn land(&mut self, t: f64) {
        self.win.falling = false;
        let fell = self.fall_start_y.map_or(0.0, |y| self.ground_y() - y);
        self.fall_start_y = None;
        self.y = self.ground_y();
        if fell > 110f64.max(self.dh * 1.5) && !self.dnd(t) {
            self.vy = 0.0;
            self.vx = 0.0;
            self.on_ground = true;
            self.settle();
            self.react("dizzy", t);
            self.calm_down(2400.0 + 300.0, t);
            return;
        }
        if fell > 40.0 {
            self.calm_down(650.0, t);
        }
        let hit = (self.vy / 1400.0).min(1.0);
        if self.vy > 150.0 {
            let ms = 140.0 + 140.0 * hit;
            self.squash(1.0 + 0.2 * hit, 1.0 - 0.18 * hit, ms, t);
            self.after(t, ms * 0.7, Later::Squash(1.0 - 0.05 * hit, 1.0 + 0.06 * hit, 180.0));
        }
        if self.vy > 300.0 && !self.hard_save() {
            for i in 0..6 {
                let side = if i % 2 == 1 { 1.0 } else { -1.0 };
                let vx = side * self.rand(30.0, 90.0) * self.opt.size.max(0.4);
                let vy = self.rand(-25.0, -5.0);
                let p = Particle {
                    kind: Kind::Dust,
                    x: self.x + self.dw / 2.0,
                    y: self.ground_y() + self.dh - 4.0,
                    vx,
                    vy,
                    life: 1.0,
                    seed: 0.0,
                    r: 0.0,
                    grow: 0.0,
                    green: false,
                    ..Default::default()
                };
                self.particles.push(p);
            }
        }
        self.vy = 0.0;
        self.on_ground = true;
        self.vx = 0.0;
        if self.bounces > 0 {
            self.bounces -= 1;
            self.on_ground = false;
            self.vy = -200.0;
            self.squash(0.9, 1.1, 120.0, t);
        } else {
            self.settle();
        }
    }

    fn settle(&mut self) {
        if !self.thrown {
            return;
        }
        self.thrown = false;
        // auf einem Fenster: Stammplatz bleibt
        if self.perched() {
            return;
        }
        self.remember_home();
    }

    fn remember_home(&mut self) {
        if self.trip.visiting {
            return; // drüben ist nicht zu Hause
        }
        if !self.opt.gravity {
            self.rest_bottom = Some(js_round(self.y.min(self.bottom_y()) + self.dh));
        }
        self.home_x = js_round(self.x);
        self.save_home = Some((self.home_x, if self.opt.gravity { None } else { self.rest_bottom }));
    }

    fn update_slide(&mut self, dt: f64, t: f64) {
        self.x += self.vx * dt;
        self.vx *= (-1.4 * dt).exp();
        let (lo, hi) = (self.edge(), (self.area_w - self.dw - self.edge()).max(self.edge()));
        if !self.perched() && (self.x < lo || self.x > hi) {
            self.x = self.x.clamp(lo, hi);
            self.vx *= -0.6;
        }
        // auf einem Fenster über die Kante gerutscht: fällt runter
        if self.perched() {
            self.check_perch_edge();
            if !self.perched() {
                self.sliding = false;
                return;
            }
        }
        if self.chance() < dt * 12.0 && !self.hard_save() {
            let x = self.x + if self.vx > 0.0 { 0.0 } else { self.dw };
            let vx = -self.vx.signum() * self.rand(20.0, 50.0);
            let vy = self.rand(-15.0, -5.0);
            self.particles.push(Particle {
                kind: Kind::Dust,
                x,
                y: self.ground_y() + self.dh - 4.0,
                vx,
                vy,
                life: 1.0,
                seed: 0.0,
                r: 0.0,
                grow: 0.0,
                green: false,
                ..Default::default()
            });
        }
        if self.vx.abs() < 25.0 {
            self.sliding = false;
            self.vx = 0.0;
            self.start_action("stretch", t);
            self.settle();
        }
    }

    fn face_cursor(&mut self, t: f64) {
        let Some((cx, _)) = self.cursor else { return };
        if self.look_until > t {
            let d = if ((self.look_until - t) / 600.0).floor() as i64 % 2 == 1 { 1 } else { -1 };
            self.turn_to(d, t);
            return;
        }
        let d = cx - (self.x + self.dw / 2.0);
        if d.abs() > 30.0 {
            self.turn_to(if d > 0.0 { 1 } else { -1 }, t);
        }
    }

    fn walk_speed(&self) -> f64 {
        42.0 * self.opt.size.max(0.5)
            * if self.walk_run {
                2.6
            } else if self.walk_slow {
                0.55
            } else {
                1.0
            }
            * self.trait_speed()
    }

    fn update_walk(&mut self, dt: f64, t: f64) {
        let Some(to) = self.walk_to else { return };
        if (!self.opt.walking && !self.walk_forced) || self.state == State::Sleep || !self.on_ground {
            self.stop_walk();
            return;
        }
        if self.is_typing(t) || self.mic_mouth(t) > 0 || self.priority_acting(t) {
            return;
        }
        let d = to - self.x;
        self.turn_to(if d > 0.0 { 1 } else { -1 }, t);
        let step = self.walk_speed() * dt;
        if d.abs() <= step {
            self.x = to;
            if self.walked_out() {
                return; // ganz draußen: das Programm wechselt den Bildschirm
            }
            self.stop_walk();
            self.until = t + self.rand(3000.0, 8000.0);
        } else {
            self.x += d.signum() * step;
        }
    }

    fn stop_walk(&mut self) {
        self.trip.exit_side = 0;
        self.walk_to = None;
        self.walk_forced = false;
        self.walk_run = false;
        self.walk_slow = false;
    }

    fn maybe_walk(&mut self, t: f64, r: f64) -> bool {
        if !self.opt.walking
            || self.walk_to.is_some()
            || self.trip.exit_side != 0
            || self.hanging()
            || self.state != State::Idle
            || !self.on_ground
            || self.mood(t) != "awake"
        {
            return false;
        }
        let (lo, hi) = self.walk_bounds();
        if hi - lo < 10.0 {
            return false;
        }
        let to = if !self.perched() && (self.x - self.home_x).abs() > 12.0 && r < 0.7 {
            self.home_x
        } else if r < 0.32 {
            let dir = if self.chance() < 0.5 { -1.0 } else { 1.0 };
            self.x + dir * self.rand(60.0, 220.0) * self.opt.size.max(0.6)
        } else {
            return false;
        };
        self.walk_to = Some(to.clamp(lo, hi));
        self.action = None;
        true
    }

    fn pick_state(&mut self, t: f64) {
        let m = self.mood(t);
        if m == "sleep" {
            self.state = State::Sleep;
            if !self.act().is_some_and(|a| a.priority) {
                self.action = None;
            }
            self.until = t + self.rand(20000.0, 40000.0);
            return;
        }
        self.state = State::Idle;
        self.until = t + match self.opt.lively {
            Lively::Ruhig => self.rand(9000.0, 18000.0),
            Lively::Lebhaft => self.rand(2500.0, 5500.0),
            Lively::Normal => self.rand(4000.0, 8000.0),
        };
        if self.hanging() || self.calm_now() {
            return;
        }
        let mut list = self.fig.flag_list("idleActions");
        if list.is_empty() {
            list = DUCK_ACTIONS.iter().map(|s| s.to_string()).collect();
        }
        list.retain(|a| action(a).is_some());
        if self.personality(t, &list) {
            return;
        }
        let r = self.chance();
        let h = self.hour;
        if m == "awake" && t - self.last_attention > 45.0 * 60000.0 && r < 0.35 {
            self.start_action("sad", t);
        } else if m == "tired" && r < 0.45 {
            self.start_action("yawn", t);
        } else if self.fig.flag("laptop") && (6.0..11.0).contains(&h) && r < 0.2 {
            self.start_action("coffee", t);
        } else if (12.0..14.0).contains(&h) && r < 0.12 {
            self.start_action("nap", t);
        } else if ((18.0..21.0).contains(&h) && r < 0.18) || (night_amount(h) > 0.3 && r < 0.3) {
            // abends und nachts öfter müde
            self.start_action("yawn", t);
        } else if self.mood_action(r, t) {
            // traurig oder überglücklich
        } else if self.friends.two_pets && r < 0.62 && r > 0.5 && self.greet_friend(t) {
            // winkt der anderen Figur
        } else if !self.hard_save() && self.maybe_jump_to_window(t, r) {
            // springt aufs Fenster
        } else if !self.hard_save() && self.maybe_walk(t, r) {
            // läuft los
        } else if r < match self.opt.lively {
            Lively::Ruhig => 0.3,
            Lively::Lebhaft => 0.65,
            Lively::Normal => 0.45,
        } && !self.hard_save()
        {
            let pool: Vec<&String> = list
                .iter()
                .filter(|a| match self.opt.lively {
                    Lively::Ruhig => CALM_ACTIONS.contains(&a.as_str()),
                    Lively::Normal => a.as_str() != "idea",
                    Lively::Lebhaft => true,
                })
                .collect();
            if !pool.is_empty() {
                let i = (self.chance() * pool.len() as f64) as usize % pool.len();
                if let Some(a) = action(pool[i]) {
                    self.start_action(a.name, t);
                }
            }
        }
    }

    fn update_particles(&mut self, dt: f64) {
        if self.particles.len() > 250 {
            let n = self.particles.len() - 250;
            self.particles.drain(..n);
        }
        let ground = self.ground_y() + self.dh;
        // Rauch treibt mit: Wind aus dem Wetter-Spiel und Luftzug der Maus
        self.air *= (-2.5 * dt).exp();
        let wind = self.spiel.wetter.as_ref().map_or(0.0, |w| w.wind() * 110.0) + self.air;
        for p in &mut self.particles {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            match p.kind {
                Kind::Star => p.vy += 120.0 * dt,
                Kind::Heart => p.vx = (p.life * 9.0 + p.seed).sin() * 14.0,
                Kind::Cloud => {
                    p.r += dt * p.grow;
                    p.vx *= 0.95;
                    p.vy *= 0.97;
                }
                Kind::Dust => {
                    p.vy *= 0.9;
                    p.vx *= 0.94;
                }
                Kind::Drop | Kind::Rain => {
                    if p.y > ground {
                        p.life = 0.0;
                    }
                }
                Kind::Ember => {
                    p.vy += 90.0 * dt;
                    p.vx *= 0.98;
                }
                Kind::Bat => {}
                Kind::Tap => p.vy += 400.0 * dt,
                Kind::Smoke => {
                    p.vx += (wind - p.vx) * (1.0 - (-1.6 * dt).exp()) * (wind.abs() / 40.0).min(1.0);
                    if p.exhaled {
                        p.vx *= (-2.2 * dt).exp();
                        p.vy -= 14.0 * dt;
                        p.vx += (p.life * 7.0 + p.seed).sin() * 6.0 * dt;
                    }
                }
                Kind::Wisp => {
                    p.age += dt;
                    // Wind biegt den Rauchfaden zur Seite, oben stärker
                    p.x0 += wind * dt * (0.3 + p.age * 1.4).min(1.0);
                    let a = p.age;
                    let amp = p.px * (0.6 + a * 2.2);
                    let line = if p.shape == 1 { 1.0 } else { 0.0 };
                    p.x = p.x0 + (a * 5.5 + line * 2.6).sin() * amp + if p.shape == 1 { 1.0 } else { -1.0 } * a * p.px * 1.2;
                    p.y = p.y0 - a * p.px * 13.0;
                }
                Kind::Ring => {
                    p.r += dt * 9.0;
                    p.vx = p.vx * 0.97 + wind * 0.6 * dt;
                }
                Kind::Gold => p.vx = (p.life * 8.0 + p.seed).sin() * 8.0,
                Kind::Snow => {
                    if p.y > ground {
                        p.life = 0.0;
                    }
                }
                Kind::Bubble => p.vx = (p.life * 12.0).sin() * 6.0,
                Kind::Spark => {}
                Kind::Glint => {}
                Kind::Confetti => {
                    p.vy = (p.vy + 160.0 * dt).min(70.0);
                    p.vx = p.vx * 0.98 + (p.life * 18.0 + p.seed).sin() * 40.0 * dt;
                }
                Kind::Crumb => {
                    p.vy += 380.0 * dt;
                    p.vx *= 0.97;
                }
                Kind::Bang | Kind::Steam | Kind::Fizz | Kind::Food | Kind::Peel => {}
            }
            p.life -= dt
                * match p.kind {
                    Kind::Heart => 0.8,
                    Kind::Dust => 1.6,
                    Kind::Star => 0.9,
                    Kind::Bang => 1.1,
                    Kind::Cloud => 0.4,
                    Kind::Drop => 0.3,
                    Kind::Steam => 0.7,
                    Kind::Fizz => 2.4,
                    Kind::Tap | Kind::Food => 2.2,
                    Kind::Confetti => 0.35,
                    Kind::Crumb => 1.4,
                    Kind::Peel => 0.2,
                    Kind::Smoke => 0.5,
                    Kind::Wisp => 0.7,
                    Kind::Ring => 0.55,
                    Kind::Glint => 1.8,
                    Kind::Gold => 0.6,
                    Kind::Snow => 0.2,
                    Kind::Bubble => 2.2,
                    Kind::Spark => 4.0,
                    Kind::Rain => 0.3,
                    Kind::Ember => 1.2,
                    Kind::Bat => 0.33,
                };
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    /// Bilder pro Sekunde: ohne Energiesparen fest 60; mit Energiesparen je nach Stufe weniger (wie `targetFps`)
    pub fn target_fps(&self, t: f64) -> u32 {
        let busy = self.dragging
            || self.spiel.ball.on
            || self.spiel.rps.is_some()
            || self.spiel.wetter.is_some()
            || self.win.perch.is_some_and(|p| p.climbing)
            || self.sliding
            || self.walk_to.is_some()
            || !self.on_ground
            || self.particles.iter().any(|p| !matches!(p.kind, Kind::Steam | Kind::Fizz | Kind::Drop))
            || self.acting(t)
            || self.when.pause_until > t
            || self.happy_until > t
            || self.is_typing(t)
            || self.mic_mouth(t) > 0
            || self.day.label.until > t
            || self.gift.reveal.is_some()
            || self.beak_until > t
            || t - self.squash.start < self.squash.ms
            || (self.hover_since > 0.0 && t - self.hover_since < 1200.0);
        let pointer = t - self.last_cursor_move < 400.0;
        if self.opt.energy > 0 {
            let [moving, ptr, rest, sleep] = match self.opt.energy {
                1 => [30, 20, 10, 5],
                2 => [20, 12, 6, 3],
                _ => [10, 4, 2, 1],
            };
            return if busy {
                moving
            } else if pointer {
                ptr
            } else if self.state == State::Sleep {
                sleep
            } else {
                rest
            };
        }
        // ohne Energiesparen: flüssig, solange sich etwas tut; in Ruhe und im Schlaf reichen weniger Bilder
        if busy || pointer {
            60
        } else if self.state == State::Sleep {
            15
        } else {
            30
        }
    }

    // ---------- Maus ----------
    pub fn over(&self, x: f64, y: f64) -> bool {
        let grow = ((14.0 - self.dw.min(self.dh)) / 2.0).max(0.0);
        x >= self.x - grow && x <= self.x + self.dw + grow && y >= self.y - grow && y <= self.y + self.dh + grow
    }

    /// Mauszeiger (DIP im Arbeitsbereich), wird regelmäßig gemeldet; `None`: außerhalb
    pub fn pointer_move(&mut self, x: f64, y: f64, t: f64, day: i64) {
        if self.wetter_pointer_move(x, y) {
            return;
        }
        if self.ball_pointer_move(x, y, t) {
            self.cursor = Some((x, y));
            self.last_cursor_move = t;
            return;
        }
        let prev = self.cursor;
        if self.dragging {
            self.x = x - self.drag_dx;
            self.y = (y - self.drag_dy).min(self.bottom_y());
            self.drag_trail.push((x, y, t));
            if self.drag_trail.len() > 6 {
                self.drag_trail.remove(0);
            }
            if (x - self.down_at.0).abs() + (y - self.down_at.1).abs() > 6.0 {
                self.down_at.2 = true;
            }
        } else {
            self.mouse_reactions(x, y, t);
            self.track_circle(x, y, t, day);
            self.check_tickle(x, y, t);
        }
        let moved = prev.map_or(f64::INFINITY, |(px, py)| (x - px).abs() + (y - py).abs());
        // Maus fährt nah am Kopf vorbei: Luftzug für den Rauch
        if let Some((px, _)) = prev {
            let (cx, cy) = (self.x + self.dw / 2.0, self.y);
            let d = (x - cx).hypot(y - cy);
            let reach = 160.0 * self.opt.size.max(0.6);
            if d < reach {
                let push = (x - px).clamp(-60.0, 60.0) * 4.0 * (1.0 - d / reach);
                self.air = (self.air + push).clamp(-160.0, 160.0);
            }
        }
        if self.care.right_held && !self.dnd(t) && self.over(x, y) && prev.is_some() && moved > 0.0 {
            self.rub(moved, t, day);
        }
        if !self.dragging && !self.dnd(t) && self.over(x, y) && prev.is_some() {
            self.pet_amount += moved;
            if self.pet_amount > 600.0 {
                self.pet_amount = 0.0;
                self.happy_until = t + 1200.0;
                self.cheer_up(t);
                self.wake(t, day);
                self.hearts(2);
                self.petted(t);
                if self.fig.flag("cuddly") && !self.acting(t) {
                    self.start_action("nap", t);
                    self.until = t + 15000.0;
                }
            }
        }
        let still = moved <= 2.0;
        if self.over(x, y) && !self.dragging && !self.dnd(t) && self.opt.mouse_reactions {
            if self.hover_since == 0.0 || !still {
                self.hover_since = if still && self.hover_since > 0.0 { self.hover_since } else { t };
            }
        } else {
            self.hover_since = 0.0;
        }
        if moved > 2.0 && !self.dnd(t) {
            self.last_activity = t;
            self.last_cursor_move = t;
            if self.state == State::Sleep && prev.is_some() {
                // Maus bewegt: aufwachen (wie in Electron über das Hauptprogramm)
                self.wake(t, day);
            }
        }
        self.cursor = Some((x, y));
    }

    fn mouse_reactions(&mut self, x: f64, y: f64, t: f64) {
        let (at, mx, my, startle_at) = self.mouse_fx;
        if self.opt.mouse_reactions && mx >= 0.0 && !self.dnd(t) && self.state != State::Sleep && t > startle_at {
            let dtm = (t - at).max(1.0);
            let dist = (x - mx).hypot(y - my);
            let (cx, cy) = (self.x + self.dw / 2.0, self.y + self.dh / 2.0);
            let near = (x - cx).hypot(y - cy) < self.dw.max(self.dh) * 1.1 && !self.over(x, y);
            if near && dist / dtm > 4.0 && dist > 60.0 {
                self.mouse_fx.3 = t + 120000.0;
                self.react("startle", t);
            }
        }
        self.mouse_fx.0 = t;
        self.mouse_fx.1 = x;
        self.mouse_fx.2 = y;
    }

    fn track_circle(&mut self, x: f64, y: f64, t: f64, day: i64) {
        let (cx, cy) = (self.x + self.dw / 2.0, self.y + self.dh / 2.0);
        let d = (x - cx).hypot(y - cy);
        if d < self.dw.max(self.dh) * 0.6 || d > 220.0 || t - self.circle.2 > 700.0 || self.dnd(t) {
            self.circle = (None, 0.0, t, self.circle.3);
            return;
        }
        let a = (y - cy).atan2(x - cx);
        if let Some(prev) = self.circle.0 {
            let mut da = a - prev;
            if da > std::f64::consts::PI {
                da -= std::f64::consts::TAU;
            }
            if da < -std::f64::consts::PI {
                da += std::f64::consts::TAU;
            }
            self.circle.1 += da;
        }
        self.circle.0 = Some(a);
        self.circle.2 = t;
        if self.circle.1.abs() > std::f64::consts::PI * 4.0 && t > self.circle.3 {
            self.circle.1 = 0.0;
            self.circle.3 = t + 15000.0;
            self.wake(t, day);
            self.react("dizzy", t);
        }
    }

    /// linke Taste gedrückt; `true`, wenn die Figur getroffen wurde
    pub fn pointer_down(&mut self, x: f64, y: f64, t: f64, day: i64) -> bool {
        // Regler des Wetter-Spiels
        if self.wetter_pointer_down(x, y, t) {
            return true;
        }
        // Geschenk auspacken hat Vorrang (liegt nie über der Figur)
        if self.over_gift(x, y) {
            self.open_gift(t);
            return false;
        }
        // Ball festhalten (oder Klick: hochspielen) hat Vorrang vor der Figur
        if self.grab_ball(x, y, t) {
            return true;
        }
        if !self.over(x, y) {
            return false;
        }
        self.spiel.ball.carried = false;
        self.release_perch();
        self.dragging = true;
        self.on_ground = false;
        self.drag_dx = x - self.x;
        self.drag_dy = y - self.y;
        self.down_at = (x, y, false);
        self.action = None;
        self.sliding = false;
        self.vx = 0.0;
        self.drag_trail.clear();
        self.stop_walk();
        self.wake(t, day);
        true
    }

    /// linke Taste losgelassen: Klick = Hüpfer, Ziehen = neuer Stammplatz oder Wurf
    pub fn pointer_up(&mut self, t: f64) {
        if self.wetter_pointer_up() {
            return;
        }
        if self.ball_pointer_up(t) {
            return;
        }
        if !self.dragging {
            return;
        }
        self.dragging = false;
        self.until = t + self.rand(1500.0, 3000.0);
        if !self.down_at.2 {
            if self.dnd(t) {
                self.vy = 0.0;
                return;
            }
            self.cheer_up(t);
            if self.click_reminder(t) {
                return;
            }
            self.click_times.push(t);
            self.click_times.retain(|c| *c >= t - 2500.0);
            if self.click_times.len() >= 5 {
                self.click_times.clear();
                self.vy = 0.0;
                self.react("dizzy", t);
                return;
            }
            if self.hover_since > 0.0 && t - self.hover_since > 800.0 {
                self.hover_since = 0.0;
                self.react("cheer", t);
                self.hearts(4);
                return;
            }
            if self.front() && self.fig.flag("arms") {
                let local = (self.down_at.0 - self.x) / self.scale;
                let w = self.fig.width as f64;
                if local < w * 0.18 || local > w * 0.82 {
                    self.vy = 0.0;
                    self.on_ground = true;
                    self.start_action(if local < w / 2.0 { "waveL" } else { "wave" }, t);
                    return;
                }
            }
            // mit Mund-Teil: Klick benutzt es
            if self.use_mouth_item(t) || (self.items.mouth.is_none() && self.use_buddy(t)) {
                self.vy = 0.0;
                self.on_ground = true;
                return;
            }
            self.beak_until = t + 220.0;
            self.vy = -420.0;
            self.squash(0.88, 1.14, 160.0, t);
            self.happy_until = t + 600.0;
            return;
        }
        self.fall_start_y = Some(self.y);
        self.vy = 0.0;
        self.clamp_x();
        self.win.edge_under = None;
        // auf einer Fensterkante losgelassen: dort sitzen bleiben (hat Vorrang vor dem Werfen)
        if self.drop_on_window(t) {
            self.fall_start_y = None;
            return;
        }
        if let (Some(first), Some(last)) = (self.drag_trail.first().copied(), self.drag_trail.last().copied()) {
            let span = (last.2 - first.2) / 1000.0;
            if self.opt.gravity && span > 0.01 && t - last.2 < 80.0 {
                let vx = (last.0 - first.0) / span;
                let vy = (last.1 - first.1) / span;
                if vx.abs() > 250.0 || vy < -350.0 {
                    self.vx = vx.clamp(-1800.0, 1800.0);
                    self.vy = vy.clamp(-1400.0, 0.0);
                    self.thrown = true;
                    self.bounces = 0;
                    self.last_attention = t;
                    return;
                }
            }
        }
        self.remember_home();
    }

    /// Rechtsklick auf die Figur
    pub fn right_click(&mut self, x: f64, y: f64) -> bool {
        // gerade mit gedrückter rechter Taste gestreichelt: kein Menü
        let rubbed = std::mem::take(&mut self.care.right_rub) > 25.0;
        if self.over(x, y) && !rubbed {
            self.want_menu = true;
            return true;
        }
        false
    }

    /// Mausrad über der Figur: einmal im Kreis drehen; mit Strg: Größe
    pub fn wheel(&mut self, x: f64, y: f64, up: bool, ctrl: bool, t: f64, day: i64) {
        if !self.over(x, y) {
            return;
        }
        if !ctrl {
            if t - self.last_spin > 900.0 && !self.dnd(t) && !self.dragging {
                self.last_spin = t;
                self.wake(t, day);
                self.roll_start = t;
                self.happy_until = t + 900.0;
            }
            return;
        }
        let next = (js_round((self.opt.size + if up { 0.1 } else { -0.1 }) * 10.0) / 10.0).clamp(MIN_SIZE, MAX_SIZE);
        self.want_size = Some(next);
    }

    /// „Nicht stören“ an (bis Zeitpunkt) oder aus
    pub fn set_dnd(&mut self, until: f64, t: f64) {
        self.dnd_until = until;
        if until > t {
            self.until = 0.0;
        } else {
            self.last_activity = t;
            if self.state == State::Sleep {
                self.state = State::Idle;
                self.start_action("stretch", t);
            }
        }
    }

    /// zurück an den Platz unten rechts
    pub fn reset(&mut self, t: f64) {
        self.dragging = false;
        self.release_perch();
        self.sliding = false;
        self.stop_walk();
        self.rest_bottom = None;
        self.x = self.area_w - self.dw - self.edge().max(24.0);
        self.y = self.bottom_y() - 200.0;
        self.on_ground = false;
        self.vx = 0.0;
        self.vy = 0.0;
        self.home_x = js_round(self.x);
        self.save_home = Some((self.home_x, None));
        self.wake(t, -1);
    }
}

/// Tipp-Posen, die Figuren haben können
const TYPING_FRAMES: &[&str] = &["tapL", "tapR", "type1", "type2", "typeL", "typeR", "tap1", "tap2"];

fn action_ms(name: &str) -> Option<f64> {
    action(name).map(|a| a.ms)
}

/// Tönung je Tageszeit (wie `daylightTint`): Farbe und Deckkraft
/// wie dunkel die Nacht gerade ist (0…1, wie `daylightTint().night`)
pub fn night_amount(h: f64) -> f64 {
    let ramp = |a: f64, b: f64| ((h - a) / (b - a)).clamp(0.0, 1.0);
    let night = if h >= 20.5 {
        ramp(20.5, 22.5)
    } else if h < 6.0 {
        1.0 - ramp(5.0, 6.0)
    } else {
        0.0
    };
    if night > 0.01 { night } else { 0.0 }
}

pub fn daylight_tint(h: f64) -> Option<([u8; 3], f64)> {
    let ramp = |a: f64, b: f64| ((h - a) / (b - a)).clamp(0.0, 1.0);
    let morning = if (5.5..9.5).contains(&h) { ramp(5.5, 7.0).min(1.0 - ramp(8.0, 9.5)) } else { 0.0 };
    let evening = if (16.5..22.0).contains(&h) { ramp(16.5, 19.0).min(1.0 - ramp(20.5, 22.0)) } else { 0.0 };
    let night = if h >= 20.5 {
        ramp(20.5, 22.5)
    } else if h < 6.0 {
        1.0 - ramp(5.0, 6.0)
    } else {
        0.0
    };
    if night > 0.01 {
        Some(([28, 44, 110], 0.2 * night))
    } else if evening > 0.01 {
        Some(([255, 128, 48], 0.13 * evening))
    } else if morning > 0.01 {
        Some(([255, 214, 140], 0.09 * morning))
    } else {
        None
    }
}
