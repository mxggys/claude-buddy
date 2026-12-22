//! Was um die Figur herum passiert (Teile von `05-verhalten.js`, `08-zubehoer.js`, `09-anzeige.js`):
//! Claude-Code-Begleiter, Wiedersehensfreude, Morgengruß, Feierabend, Persönlichkeit, Desktop voll (fegen),
//! neue Datei auf dem Desktop, fertiger Download, DesktopFlora (Schnee abschütteln, Blätter fangen) und der
//! Mund beim Reden ins Mikrofon. Die Meldungen kommen vom Programm.

use super::{CALM_ACTIONS, Kind, Later, Lively, Particle, Pet, State, action};

/// Claude Code bei dir: arbeitet, wartet auf dich oder nichts
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Claude {
    #[default]
    Idle,
    Working,
    Question,
}

/// Persönlichkeit aus den Zählern des Programms (Anteile 0…1, Ausprägung 0…1, stärkste Seite)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Trait {
    pub spiel: f64,
    pub kuschel: f64,
    pub fleiss: f64,
    pub strength: f64,
    pub top: Option<&'static str>,
}

#[derive(Debug, Default)]
pub struct Umwelt {
    pub claude: Claude,
    phase_until: f64,
    cc_typing: bool,
    key_at: f64,
    next_tap: f64,
    taps: u32,
    evening_day: i64,
    pub trait_: Trait,
    next_line: f64,
    /// Lautstärke am Mikrofon (0…1, vom Programm); Mund geht mit
    pub mic_on: bool,
    pub mic_level: f64,
    /// Wiedersehen: läuft entgegen, dann freuen (bis, Stufe)
    welcome: Option<(f64, u8)>,
    // DesktopFlora
    pub(super) flora_weather: String,
    flora_snow: f64,
    flora_leaves: f64,
    flora_at: f64,
    shake_at: f64,
    look_at: f64,
    hail_at: f64,
    fog_at: f64,
    /// kurz „nirgends“ melden, damit der Schnee herunterfällt
    pub surface_hold_until: f64,
}

const TRAIT_ACTIONS: [(&str, &[&str]); 3] = [
    ("spiel", &["hop", "bounce", "spin", "dance", "roll", "moonwalk", "breakdance"]),
    ("kuschel", &["yawn", "stretch", "preen", "wink", "nap"]),
    ("fleiss", &["look", "idea", "newspaper", "pushups", "phone"]),
];
const TRAIT_LINES: [(&str, [&str; 3]); 3] = [
    ("spiel", ["Spielen wir was? ⚽", "Fang mich! 🤸", "Mir ist langweilig… 🎲"]),
    ("kuschel", ["Kuscheln? 🤗", "Gemütlich hier ☕", "Noch fünf Minuten… 😴"]),
    ("fleiss", ["Weiter geht’s! 💪", "Schon was geschafft? 📈", "Läuft bei uns 🚀"]),
];

impl Pet {
    // ---------- Claude Code ----------

    /// tippt gerade für Claude mit
    pub(super) fn cc_typing(&self, t: f64) -> bool {
        self.env.claude == Claude::Working && self.env.cc_typing && self.state != State::Sleep && !self.dnd(t)
    }

    /// Claude Code arbeitet, wartet auf dich oder ist nicht aktiv
    pub fn on_claude(&mut self, state: Claude, t: f64) {
        let was = self.env.claude;
        self.env.claude = state;
        if state == Claude::Working && was != Claude::Working {
            self.env.phase_until = 0.0;
            if self.action == Some("nap") {
                self.action = None;
            }
        }
        if state == Claude::Question && was != Claude::Question {
            self.env.next_tap = t + 400.0;
            self.env.taps = 0;
        }
    }

    /// Claude ist fertig (nach `ms` Arbeit)
    pub fn claude_done(&mut self, ms: f64, t: f64) {
        if self.dnd(t) || self.dragging {
            return;
        }
        self.env.claude = Claude::Idle;
        if self.state == State::Sleep {
            self.state = State::Idle;
            self.until = t + 4000.0;
        }
        let big = ms >= 5.0 * 60000.0;
        if self.calm_now() {
            self.happy_until = t + 1500.0; // in Meetings und beim Fokus nur still freuen
            return;
        }
        self.react("cheer", t);
        if big {
            self.after(t, 600.0, Later::Sparkle(10));
        }
        self.say(if big { "Claude ist fertig! 🎉" } else { "Claude ist fertig ✅" }, 2600.0, false, t);
    }

    pub(super) fn update_claude(&mut self, t: f64) {
        if self.env.claude == Claude::Working {
            self.last_activity = self.last_activity.max(t - 3.0 * 60000.0); // bleibt wach, solange Claude arbeitet
            if t > self.env.phase_until {
                // abwechselnd ein paar Sekunden mittippen und gespannt schauen
                self.env.cc_typing = !self.env.cc_typing;
                self.env.phase_until = t + if self.env.cc_typing { self.rand(3000.0, 7000.0) } else { self.rand(1500.0, 3500.0) };
                if !self.env.cc_typing && self.state == State::Idle && !self.acting(t) && self.chance() < 0.35 && !self.calm_now() {
                    self.start_action(if self.fig.flag("thinks") { "idea" } else { "look" }, t);
                }
            }
            if self.cc_typing(t) && t > self.env.key_at {
                self.env.key_at = t + self.rand(90.0, 220.0);
                self.day.wing_down = !self.day.wing_down;
                let cells = self.key_cells();
                if !cells.is_empty() {
                    let i = (self.chance() * cells.len() as f64) as usize % cells.len();
                    self.day.pressed_key = Some(cells[i]);
                }
                self.day.pressed_until = t + 100.0;
            }
        } else {
            self.env.cc_typing = false;
        }
        // Claude wartet auf dich: winken und ein „?“, alle 30 s wieder (höchstens dreimal)
        if self.env.claude == Claude::Question && t > self.env.next_tap && self.env.taps < 3 && !self.dnd(t) && !self.dragging {
            self.env.next_tap = t + 30000.0;
            self.env.taps += 1;
            if self.state == State::Sleep {
                self.state = State::Idle;
                self.until = t + 4000.0;
            }
            if !self.calm_now() {
                self.start_action(if self.front() { "wave" } else { "hop" }, t);
                let k = if self.front() { 0.5 } else { 0.62 };
                self.spawn(Kind::Bang, self.x + self.dw * k, self.y - 4.0);
            }
            self.say("Claude wartet auf dich ❓", 3000.0, true, t);
        }
    }

    // ---------- Begrüßung, Feierabend, Wiedersehen ----------

    /// Morgengruß (beim Start zwischen 5 und 11 Uhr, nach kurzer Abwesenheit)
    pub fn greet(&mut self, t: f64) {
        if self.friends.second || self.dnd(t) || self.state == State::Sleep {
            return;
        }
        self.start_action("greet", t);
        self.day.name_until = t + 2500.0;
        self.hearts(3);
    }

    /// Feierabend: abends einmal strecken, gähnen und winken
    pub(super) fn update_day_moments(&mut self, t: f64) {
        if self.calm_now() || self.friends.second || self.hard_save() || self.dnd(t) || self.state != State::Idle || self.acting(t) || !self.on_ground
        {
            return;
        }
        let day = self.saison.date.days();
        if (17.0..20.0).contains(&self.hour) && self.env.evening_day != day && t - self.day.last_key_at > 60000.0 {
            self.env.evening_day = day;
            self.start_action("stretch", t);
            let stretch = action("stretch").map_or(1500.0, |a| a.ms);
            let yawn = action("yawn").map_or(1500.0, |a| a.ms);
            self.after(t, stretch + 100.0, Later::IfFree("yawn"));
            self.after(t, stretch + yawn + 300.0, Later::EveningGreet);
        }
    }

    /// PC entsperrt oder aufgewacht: je länger du weg warst, desto größer die Freude
    pub fn on_welcome(&mut self, away_ms: f64, t: f64) {
        let min = away_ms / 60000.0;
        if min < 10.0 {
            self.greet(t);
            return;
        }
        self.last_activity = t;
        if self.dnd(t) {
            return;
        }
        if self.action == Some("nap") {
            self.action = None;
        }
        if self.state == State::Sleep {
            self.state = State::Idle;
            self.until = t + 6000.0;
        }
        let level = if min >= 240.0 {
            3
        } else if min >= 60.0 {
            2
        } else {
            1
        };
        self.env.welcome = None;
        // ab einer Stunde: ein Stück in Richtung Bildschirmmitte laufen, dann freuen
        if level >= 2 && self.on_ground && !self.perched() && !self.spiel.ball.on && !self.dragging && !self.hard_save() {
            let center = self.area_w / 2.0 - self.dw / 2.0;
            let dist = (center - self.x).abs().min(360.0 * self.opt.size.max(0.6));
            if dist > 30.0 {
                let to = self.x + (center - self.x).signum() * dist;
                self.walk_to_forced(to, "run");
                self.env.welcome = Some((t + 8000.0, level));
                return;
            }
        }
        self.celebrate_welcome(level, t);
    }

    fn celebrate_welcome(&mut self, level: u8, t: f64) {
        self.look_target = Some((self.area_w / 2.0, self.y - 200.0, t + 2500.0));
        if level == 1 {
            self.start_action(if self.front() { "wave" } else { "hop" }, t);
        } else {
            self.react("cheer", t);
        }
        if level == 3 {
            self.after(t, 1500.0, Later::WelcomeSpin);
        }
        self.hearts([2, 4, 9][level as usize - 1]);
        self.say(if level == 3 { "Endlich wieder da! 🥳" } else { "Da bist du ja wieder! 👋" }, 2600.0, false, t);
        self.day.name_until = t + 2500.0;
    }

    pub(super) fn update_welcome(&mut self, t: f64) {
        let Some((until, level)) = self.env.welcome else { return };
        if self.walk_to.is_some() && t < until {
            return;
        }
        self.env.welcome = None;
        self.celebrate_welcome(level, t);
        self.set_return_home(t + 25000.0);
    }

    // ---------- Persönlichkeit ----------

    /// passende Leerlauf-Animation zur Persönlichkeit (aus `pick_state`), ab und zu ein Spruch
    pub(super) fn personality(&mut self, t: f64, list: &[String]) -> bool {
        let tr = self.env.trait_;
        let Some(k) = tr.top else { return false };
        let Some((_, acts)) = TRAIT_ACTIONS.iter().find(|(n, _)| *n == k) else { return false };
        if self.hard_save() {
            return false;
        }
        if self.env.next_line == 0.0 {
            self.env.next_line = t + self.rand(20.0, 40.0) * 60000.0;
        }
        if t > self.env.next_line && !self.quiet_now() {
            self.env.next_line = t + self.rand(25.0, 50.0) * 60000.0;
            if let Some((_, lines)) = TRAIT_LINES.iter().find(|(n, _)| *n == k) {
                let i = ((self.chance() * 3.0) as usize).min(2);
                self.say(lines[i], 2600.0, false, t);
            }
        }
        let share = match k {
            "spiel" => tr.spiel,
            "kuschel" => tr.kuschel,
            _ => tr.fleiss,
        };
        if self.chance() > share * tr.strength * 0.55 {
            return false;
        }
        // nur, was die Figur kann: aus ihrer eigenen Liste oder überall vorhandene Bewegungen
        const SAFE: [&str; 11] = ["hop", "spin", "bounce", "yawn", "stretch", "look", "idea", "wink", "nap", "newspaper", "phone"];
        let mut pool: Vec<&str> = acts.iter().copied().filter(|a| action(a).is_some() && (list.iter().any(|l| l == a) || SAFE.contains(a))).collect();
        if self.opt.lively == Lively::Ruhig {
            pool.retain(|a| CALM_ACTIONS.contains(a) || k != "spiel" || *a == "hop");
        }
        if pool.is_empty() {
            return false;
        }
        let i = ((self.chance() * pool.len() as f64) as usize).min(pool.len() - 1);
        if let Some(a) = action(pool[i]) {
            self.start_action(a.name, t);
        }
        true
    }

    /// Persönlichkeit wirkt aufs Lauftempo
    pub(super) fn trait_speed(&self) -> f64 {
        match self.env.trait_.top {
            Some("spiel") => 1.15,
            Some("kuschel") => 0.85,
            _ => 1.0,
        }
    }

    // ---------- Desktop und Downloads ----------

    /// Desktop voll (`n` Sachen): fegen, dann vorwurfsvoll gucken
    pub fn on_messy(&mut self, n: usize, t: f64) {
        if self.dnd(t) || self.calm_now() || self.state == State::Sleep || self.dragging || self.hanging() || self.acting(t) || !self.on_ground {
            return;
        }
        self.stop_walk();
        self.start_action("sweep", t);
        let ms = action("sweep").map_or(3800.0, |a| a.ms);
        self.after(t, ms + 100.0, Later::Glare(n as u32));
    }

    pub(super) fn glare(&mut self, n: u32, t: f64) {
        if self.dragging || self.priority_acting(t) {
            return;
        }
        self.start_action("glare", t);
        if let Some((cx, cy)) = self.cursor {
            self.look_target = Some((cx, cy, t + 2000.0));
        }
        self.say(&format!("{n} Sachen auf dem Desktop… 🧹"), 2800.0, false, t);
    }

    /// beim Fegen staubt es
    pub(super) fn update_sweep(&mut self, t: f64) {
        if self.action != Some("sweep") || !self.acting(t) || self.hard_save() || self.chance() >= 0.3 {
            return;
        }
        let x = self.x + self.dw * if self.flipped() { 0.75 } else { 0.25 } + self.rand(-6.0, 6.0);
        let (vx, vy) = (self.rand(-50.0, 50.0), self.rand(-25.0, -5.0));
        let y = self.y + self.dh - 2.0;
        self.particles.push(Particle { kind: Kind::Dust, x, y, vx, vy, life: 0.8, ..Default::default() });
    }

    /// neue Datei auf dem Desktop: neugierig hingucken
    pub fn desktop_file(&mut self, t: f64) {
        if self.dnd(t) || self.state == State::Sleep || self.dragging {
            return;
        }
        self.spawn(Kind::Bang, self.x + self.dw / 2.0, self.y - 4.0);
        if self.on_ground && !self.hanging() {
            self.on_ground = false;
            self.vy = -260.0;
        }
        self.after(t, 450.0, Later::LookCorner);
    }

    /// Download fertig: Hüpfer und Glitzern
    pub fn download_done(&mut self, t: f64) {
        if self.dnd(t) || self.state == State::Sleep || self.dragging || self.hanging() {
            return;
        }
        if self.on_ground {
            self.on_ground = false;
            self.vy = -330.0;
            self.squash(0.88, 1.15, 160.0, t);
        }
        self.happy_until = t + 1200.0;
        self.sparkle(3);
    }

    // ---------- DesktopFlora ----------

    /// DesktopFlora meldet, was fällt (`weather`) und was auf der Figur liegt (Schnee, Blätter)
    pub fn on_flora(&mut self, weather: &str, snow: f64, leaves: f64, t: f64) {
        let (before_weather, before_leaves) = (std::mem::replace(&mut self.env.flora_weather, weather.to_string()), self.env.flora_leaves);
        self.env.flora_snow = snow;
        self.env.flora_leaves = leaves;
        self.env.flora_at = t;
        if self.dnd(t) || self.calm_now() || self.dragging || self.state == State::Sleep {
            return;
        }
        let idle = !self.acting(t) && self.on_ground;
        // Hagel: ducken, wenn es prasselt
        if weather == "hail" && t > self.env.hail_at && !self.hard_save() {
            self.env.hail_at = t + self.rand(4000.0, 9000.0);
            self.squash(1.14, 0.78, 900.0, t);
            self.look_target = Some((self.x + self.dw / 2.0, self.y - 300.0, t + 900.0));
            for _ in 0..4 {
                let x = self.x + self.rand(self.dw * 0.1, self.dw * 0.9);
                let (vx, vy) = (self.rand(-60.0, 60.0), self.rand(-70.0, -30.0));
                self.particles.push(Particle { kind: Kind::Dust, x, y: self.y - 4.0, vx, vy, life: 0.6, ..Default::default() });
            }
        }
        // Nebel: guckt verwirrt nach links und rechts
        if weather == "fog" && idle && t > self.env.fog_at {
            self.env.fog_at = t + self.rand(45000.0, 90000.0);
            self.look_target = Some((self.x - 300.0, self.y + self.dh / 2.0, t + 1100.0));
            self.after(t, 1100.0, Later::FogRight);
            self.after(t, 2200.0, Later::FogSay);
        }
        // es fängt an zu schneien, Blätter oder Blüten fallen: schaut kurz nach oben
        if weather != before_weather && ["snow", "leaves", "blossoms"].contains(&weather) && idle && t > self.env.look_at {
            self.env.look_at = t + 60000.0;
            self.look_target = Some((self.x + self.dw / 2.0, self.y - 400.0, t + 2500.0));
        }
        // ein Blatt oder eine Blüte ist gelandet: freut sich kurz
        if leaves > before_leaves && idle {
            self.happy_until = t + 1200.0;
        }
        // viel Schnee oder viele Blätter: abschütteln (höchstens alle 40 s)
        if (snow >= 6.0 || leaves >= 5.0) && idle && t > self.env.shake_at {
            self.env.shake_at = t + 40000.0;
            self.start_action("shake", t);
            self.env.surface_hold_until = t + 700.0; // DesktopFlora lässt fallen, was auf ihr lag
        }
    }

    // ---------- Mikrofon ----------

    /// Mund beim Reden: 0 zu, 1 halb offen, 2 weit offen
    pub fn mic_mouth(&self, t: f64) -> u8 {
        if !self.env.mic_on || self.dragging || !self.on_ground || self.state == State::Sleep || self.dnd(t) {
            return 0;
        }
        if self.env.mic_level > 0.06 {
            2
        } else if self.env.mic_level > 0.02 {
            1
        } else {
            0
        }
    }

    /// neue Lautstärke vom Programm: schnell auf, langsam zu
    pub fn set_mic_level(&mut self, rms: f64) {
        self.env.mic_level = rms.max(self.env.mic_level * 0.85);
    }
}
