//! Feiertage, Saison und Wetter (das Wetter kommt von DesktopFlora):
//! Feiertags-Hüte, Uhrzeit-Outfits, Laterne, Wunderkerze, Feuerwerk, Fledermäuse, Konfetti,
//! Regen und Schnee, Gewitter, Frost, Schneemann, Feierabend.

use super::{Kind, Particle, Pet, State};
use crate::kalender::{self, Date, Extras};
use crate::scene::{Season, sparkler_tip};

/// Schnee: liegt mit der Zeit am Boden, Haube auf dem Kopf, Schneemann
#[derive(Clone, Debug, Default)]
pub struct Snow {
    /// liegender Schnee 0…1
    pub depth: f64,
    /// Schneehaube 0…1
    pub cap: f64,
    /// Schneemann: 0 = keiner, bis 1 = fertig gebaut
    pub man: f64,
    /// Lage des Schneemanns (linke Kante, DIP)
    pub man_x: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct Saison {
    pub extras: Extras,
    /// lokales Datum und Uhrzeit (setzt das Programm)
    pub date: Date,
    /// „Extras kurz zeigen“ läuft bis
    pub preview_until: f64,
    pub snow: Snow,
    ember_acc: f64,
    next_firework: f64,
    next_bat: f64,
    next_confetti: f64,
    drop_acc: f64,
    /// Feierabend schon gefeiert (Tag) und wann die Figur gestartet ist
    feierabend_day: i64,
    pub started: Option<Date>,
}

impl Pet {
    pub fn preview(&self, t: f64) -> Option<&'static str> {
        kalender::preview_phase(t, self.saison.preview_until)
    }
    /// „Extras kurz zeigen“: alle Feiertage und Wetter nacheinander (je 3 Sekunden)
    pub fn start_preview(&mut self, t: f64) {
        self.saison.preview_until = t + kalender::PREVIEW_MS;
        self.saison.next_confetti = 0.0;
    }
    /// was DesktopFlora gerade fallen lässt („rain“, „snow“, „hail“, „fog“ …; „none“ ohne Flora)
    pub fn flora_weather(&self, t: f64) -> &str {
        if self.saison.extras.wetter && t - self.env.flora_at < 10000.0 { &self.env.flora_weather } else { "none" }
    }
    /// DesktopFlora hat sich in den letzten Sekunden gemeldet
    pub fn env_flora_fresh(&self, t: f64) -> bool {
        self.env.flora_at > 0.0 && t - self.env.flora_at < 10000.0
    }
    pub fn rainy(&self, t: f64) -> bool {
        self.preview(t) == Some("rain") || matches!(self.flora_weather(t), "rain" | "hail")
    }
    pub fn sunny(&self, t: f64) -> bool {
        self.preview(t) == Some("sun")
    }
    pub fn snow_falls(&self, t: f64) -> bool {
        self.flora_weather(t) == "snow" || kalender::winter_snow(&self.saison.date, &self.saison.extras, self.preview(t))
    }
    pub fn season_on(&self, what: &str, t: f64) -> bool {
        kalender::season_on(what, &self.saison.date, &self.saison.extras, self.preview(t))
    }
    fn party(&self, t: f64) -> bool {
        let (d, e) = (&self.saison.date, &self.saison.extras);
        self.preview(t) == Some("party") || d.birthday(e) || (e.silvester && d.new_year())
    }

    /// Hut für heute (wie `activeHat`): eigenes Zubehör vor Feiertagen, nachts Schlafmütze, im Frühling Blumenkranz
    pub fn active_hat(&self, t: f64) -> Option<&'static str> {
        match self.preview(t) {
            Some("santa") => return Some("SANTA"),
            Some("party") => return Some("PARTY"),
            Some("easter") => return Some("EARS"),
            Some("halloween") => return Some("PUMPKIN"),
            Some(_) => return None,
            None => {}
        }
        if let Some(own) = self.items.hat.filter(|h| self.fig.props.contains_key(*h)) {
            return Some(own);
        }
        let (d, e) = (&self.saison.date, &self.saison.extras);
        if (e.silvester && d.new_year()) || d.birthday(e) {
            return Some("PARTY");
        }
        if e.weihnachten && d.month == 12 {
            return Some("SANTA");
        }
        if e.ostern && d.easter() {
            return Some("EARS");
        }
        if e.halloween && d.halloween() {
            return Some("PUMPKIN");
        }
        if (self.state == State::Sleep && self.late()) || (self.day.pc_reactions && self.hour < 5.0) || (e.outfits && self.hour >= 22.0) {
            return Some("NIGHTCAP");
        }
        if self.season_on("spring", t) {
            return Some("WREATH");
        }
        None
    }

    /// was zur Jahres- und Tageszeit ins Figurbild kommt
    pub(super) fn season_scene(&self, t: f64) -> Season {
        let e = &self.saison.extras;
        let preview = self.preview(t);
        let night = if self.hard_save() { 0.0 } else { super::night_amount(self.hour) };
        let martin = preview == Some("martin") || self.season_on("martin", t);
        let awake = self.state != State::Sleep;
        let busy = self.acting(t);
        let h = self.hour;
        Season {
            lights: self.season_on("lights", t),
            sparkler: self.season_on("sparkler", t),
            sunflower: self.season_on("summer", t),
            morning_mug: e.outfits && (6.0..9.5).contains(&h) && awake && !busy && self.items.hand.is_none() && !self.is_typing(t),
            lantern: e.laterne && (martin || night > 0.5),
            martin,
            lamp: false,
            night,
            egg: preview == Some("easter") || (e.ostern && self.saison.date.easter()),
            glasses: (self.sunny(t) || self.spiel.wetter.as_ref().is_some_and(|w| w.glasses())) && awake,
            snowcap: self.saison.snow.cap > 0.5,
            wet: if self.hard_save() { 0.0 } else { self.look_wet(t) },
            frost: if self.hard_save() { 0.0 } else { self.look_frost(t) },
        }
    }

    /// nass: im Wetter-Spiel nach Regen, sonst bei Regen aus DesktopFlora
    fn look_wet(&self, t: f64) -> f64 {
        let game = self.spiel.wetter.as_ref().map(|w| w.wet);
        game.unwrap_or(if matches!(self.flora_weather(t), "rain") { 0.55 } else { 0.0 })
    }

    /// durchgefroren: im Wetter-Spiel nach Kälte, sonst bei Schnee (Winter oder DesktopFlora)
    fn look_frost(&self, t: f64) -> f64 {
        let game = self.spiel.wetter.as_ref().map(|w| ((w.cold - 0.2) / 0.6).clamp(0.0, 1.0));
        game.unwrap_or(if self.snow_falls(t) { 0.5 } else { 0.0 })
    }

    /// Wetter, Feiertage, Schnee, Feierabend (einmal je Bild, wenn die Figur am Boden ist)
    pub(super) fn update_season(&mut self, dt: f64, t: f64) {
        self.update_weather(dt, t);
        self.update_halloween(t);
        self.update_extras(dt, t);
        self.update_party(t);
        self.update_snow(dt, t);
        self.check_feierabend(t);
    }

    fn update_weather(&mut self, dt: f64, t: f64) {
        // Frost: bei Schnee ab und zu schütteln
        if self.snow_falls(t) && self.state == State::Idle && !self.acting(t) && self.chance() < dt / 20.0 {
            self.start_action("shake", t);
        }
        // DesktopFlora malt ihr Wetter selbst über den ganzen Bildschirm: eigene Tropfen nur ohne Flora
        let flora = self.flora_weather(t) != "none";
        let winter = kalender::winter_snow(&self.saison.date, &self.saison.extras, self.preview(t));
        let falling = !flora && (self.preview(t) == Some("rain") || winter);
        if !falling || self.hard_save() || (self.state == State::Sleep && self.opt.energy >= 2) {
            return;
        }
        let snow = winter;
        let k = self.opt.size.max(0.6);
        self.saison.drop_acc += dt
            * if self.opt.energy >= 2 {
                6.0
            } else if snow {
                10.0
            } else {
                22.0
            };
        while self.saison.drop_acc >= 1.0 {
            self.saison.drop_acc -= 1.0;
            let x = self.x + self.rand(-self.dw * 0.8, self.dw * 1.8);
            let y = self.y - self.rand(30.0, 70.0) * k;
            let p = if snow {
                let (vx, vy) = (self.rand(-12.0, 12.0), self.rand(25.0, 45.0));
                Particle { kind: Kind::Snow, x, y, vx, vy, life: 1.0, ..Default::default() }
            } else {
                let vy = self.rand(260.0, 340.0);
                Particle { kind: Kind::Rain, x, y, vx: -20.0, vy, life: 1.0, ..Default::default() }
            };
            self.particles.push(p);
        }
    }

    /// Halloween-Abend: ab und zu flattert eine Fledermaus vorbei
    fn update_halloween(&mut self, t: f64) {
        let preview = self.preview(t) == Some("halloween");
        let on = preview || (self.saison.extras.halloween && self.saison.date.halloween() && self.hour >= 17.0);
        if !on || t < self.saison.next_bat || self.dnd(t) || self.hard_save() {
            return;
        }
        self.saison.next_bat = t + if preview { 900.0 } else { self.rand(20000.0, 45000.0) };
        let left = self.chance() < 0.5;
        let x = self.x + if left { -self.dw } else { self.dw * 2.0 };
        let y = self.y - self.rand(10.0, 40.0) * self.opt.size.max(0.6);
        let (vx, vy) = ((if left { 1.0 } else { -1.0 }) * self.rand(70.0, 110.0), self.rand(-12.0, 6.0));
        self.particles.push(Particle { kind: Kind::Bat, x, y, vx, vy, life: 1.0, ..Default::default() });
    }

    /// Wunderkerze sprüht, Feuerwerk um Mitternacht, Herzen am Valentinstag
    fn update_extras(&mut self, dt: f64, t: f64) {
        if self.hard_save() || self.dnd(t) {
            return;
        }
        if self.season_on("sparkler", t) && self.state != State::Sleep && !self.acting(t) {
            let (c, r) = sparkler_tip(&self.fig);
            let (sx, sy) = self.grid_point(c as f64, r as f64);
            self.saison.ember_acc += dt * 40.0;
            while self.saison.ember_acc >= 1.0 {
                self.saison.ember_acc -= 1.0;
                let (a, v) = (self.rand(0.0, std::f64::consts::TAU), self.rand(20.0, 70.0));
                let life = self.rand(0.3, 0.6);
                let color = if self.chance() < 0.5 { [0xff, 0xf4, 0xc4] } else { [0xff, 0xd0, 0x4a] };
                self.particles.push(Particle {
                    kind: Kind::Ember,
                    x: sx,
                    y: sy,
                    vx: a.cos() * v,
                    vy: a.sin() * v - 10.0,
                    life,
                    color,
                    ..Default::default()
                });
            }
        }
        if self.season_on("fireworks", t) && t > self.saison.next_firework {
            self.saison.next_firework = t + self.rand(900.0, 2200.0);
            let k = self.opt.size.max(0.6);
            let cx = self.x + self.dw / 2.0 + self.rand(-self.dw, self.dw);
            let cy = self.y - self.rand(40.0, 90.0) * k;
            let hue = self.rand(0.0, 360.0).floor();
            for i in 0..26 {
                let a = i as f64 / 26.0 * std::f64::consts::TAU;
                let v = self.rand(50.0, 80.0) * k;
                let life = self.rand(0.8, 1.2);
                let color = hsl(hue + self.rand(-20.0, 20.0), 0.95, 0.65);
                self.particles.push(Particle {
                    kind: Kind::Ember,
                    x: cx,
                    y: cy,
                    vx: a.cos() * v,
                    vy: a.sin() * v,
                    life,
                    color,
                    ..Default::default()
                });
            }
            if self.state == State::Idle && !self.acting(t) && self.chance() < 0.3 {
                self.happy_until = t + 800.0;
            }
        }
        if self.season_on("valentine", t) && self.state != State::Sleep && self.chance() < dt / 8.0 {
            let x = self.x + self.rand(self.dw * 0.2, self.dw * 0.8);
            self.spawn(Kind::Heart, x, self.y + self.dh * 0.2);
        }
    }

    /// Geburtstag und Silvester: ab und zu Konfetti
    fn update_party(&mut self, t: f64) {
        if !self.party(t) || t < self.saison.next_confetti || self.dnd(t) {
            return;
        }
        self.saison.next_confetti = t + if self.preview(t).is_some() { 1200.0 } else { self.rand(15000.0, 30000.0) };
        let k = self.opt.size.max(0.5);
        for _ in 0..14 {
            let x = self.x + self.rand(-self.dw * 0.3, self.dw * 1.3);
            let y = self.y - self.rand(10.0, 40.0) * k;
            self.spawn(Kind::Confetti, x, y);
        }
    }

    /// Schnee liegt mit der Zeit am Boden, dann baut sie einen Schneemann (wie `updateSnow`)
    fn update_snow(&mut self, dt: f64, t: f64) {
        if self.spiel.wetter.is_some() {
            return;
        }
        let falling = self.snow_falls(t) && !self.hard_save();
        let s = &mut self.saison.snow;
        if falling {
            s.depth = (s.depth + dt / 150.0).min(1.0);
            s.cap = (s.cap + dt / 40.0).min(1.0);
        } else {
            s.depth = (s.depth - dt / 900.0).max(0.0);
            s.cap = (s.cap - dt / 20.0).max(0.0);
        }
        if self.state == State::Sleep {
            self.saison.snow.cap = self.saison.snow.cap.min(0.4);
        }
        let man_w = self.fig.props.get("SNOWMAN").map_or(0.0, |p| p.rows.first().map_or(0, |r| r.len()) as f64) * self.scale;
        let s = &self.saison.snow;
        if s.depth > 0.6
            && s.man == 0.0
            && self.state == State::Idle
            && self.on_ground
            && !self.spiel.ball.on
            && !self.acting(t)
            && !self.dnd(t)
            && man_w > 0.0
        {
            let gap = 4.0 * self.scale * self.pm();
            let right = self.x + self.dw + gap;
            self.saison.snow.man_x = Some(if right + man_w < self.area_w { right } else { self.x - man_w - gap });
            self.saison.snow.man = 0.01;
            self.start_action("build", t);
        }
        if self.action == Some("build") && self.acting(t) {
            self.saison.snow.man = (self.saison.snow.man + dt / 4.5).min(1.0);
        } else if self.saison.snow.man > 0.0 && self.saison.snow.man < 1.0 {
            // fertig: Freude
            self.saison.snow.man = 1.0;
            self.happy_until = t + 1500.0;
            self.sparkle(3);
            self.mood_ping("snowman", 3.0, 3600000.0, t);
        }
        // kein Schnee mehr: Schneemann schmilzt langsam
        let s = &mut self.saison.snow;
        if !falling && s.depth == 0.0 && s.man > 0.0 {
            s.man = (s.man - dt / 600.0).max(0.0);
        }
    }

    /// Feierabend: um 18 Uhr einmal am Tag feiern, wenn die Figur schon vorher lief
    fn check_feierabend(&mut self, t: f64) {
        let d = self.saison.date;
        let today = d.days();
        if d.year == 0 || d.hour < 18.0 || d.hour >= 23.0 || self.saison.feierabend_day == today {
            return;
        }
        if self.dnd(t) || self.calm_now() || self.state == State::Sleep || self.dragging || self.acting(t) {
            return;
        }
        self.saison.feierabend_day = today;
        if self.saison.started.is_none_or(|s| s.days() != today || s.hour >= 18.0) {
            return;
        }
        let text = if self.fig.flag("fizzy") { "Pssst … Feierabend! 🍻" } else { "Feierabend! 🎉" };
        self.say(text, 3500.0, false, t);
        self.react("cheer", t);
    }
}

/// HSL → RGB (Feuerwerksfarben)
fn hsl(h: f64, s: f64, l: f64) -> [u8; 3] {
    let h = h.rem_euclid(360.0) / 360.0;
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |t: f64| {
        let t = t.rem_euclid(1.0);
        let v = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        (v * 255.0).round() as u8
    };
    [f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0)]
}
