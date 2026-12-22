//! Fokus-Timer, Trinken-Erinnerung, Pausen-Schild und Wecker (aus `08-zubehoer.js`, `09-anzeige.js`, `11-start.js`).
//! Die Uhr (Runden, Ablauf, Speichern) läuft im Programm; hier nur, was die Figur dabei tut.

use super::{Kind, Later, Pet, State};

/// Fokus-Phase: arbeiten oder Pause
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Work,
    Break,
}

/// was am Fokus-Timer gerade passiert ist
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusEvent {
    Start,
    Done,
    Resume,
    Stop,
    Restore,
}

#[derive(Debug, Clone, Copy)]
pub struct Focus {
    pub phase: Phase,
    /// Ende und Länge der Phase (Uhr der Figur, ms)
    pub until: f64,
    pub total: f64,
    pub round: u32,
}

#[derive(Debug, Default)]
pub struct Termine {
    pub focus: Option<Focus>,
    /// Trinken-Erinnerung an, nächstes Glas
    pub drink_on: bool,
    water_at: f64,
    /// Pausen-Erinnerung an, Schild sichtbar bis
    pub pauses: bool,
    pub pause_until: f64,
    /// Wecker klingelt
    pub ringing: bool,
    ring_at: f64,
}

impl Termine {
    pub fn new() -> Self {
        Termine { drink_on: true, pauses: true, ..Default::default() }
    }
}

impl Pet {
    /// Fokus-Timer vom Programm: neue Phase (oder None = aus)
    pub fn on_focus(&mut self, phase: Option<(Phase, f64, u32)>, event: FocusEvent, t: f64) {
        let was = self.when.focus.is_some();
        self.when.focus = phase.map(|(phase, until, round)| Focus { phase, until, total: (until - t).max(1.0), round });
        match event {
            FocusEvent::Start => {
                self.say("Fokus 🍅", 1800.0, true, t);
                self.until = self.until.min(t + 300.0);
            }
            FocusEvent::Done => {
                self.react("cheer", t);
                self.sparkle(6);
                self.say("Geschafft! 🎉", 3000.0, true, t);
            }
            FocusEvent::Resume => {
                self.start_action("stretch", t);
                self.say("Weiter 💪", 2000.0, true, t);
            }
            FocusEvent::Stop if was => self.say("Fokus aus", 1500.0, true, t),
            _ => {}
        }
    }

    /// Fokus läuft gerade (Arbeitsphase): still sitzen
    pub fn focus_work(&self) -> bool {
        self.when.focus.is_some_and(|f| f.phase == Phase::Work && f.until > self.clock)
    }

    /// Ring am Fokus-Timer: (Anteil übrig 0…1, Arbeitsphase)
    pub fn focus_ring(&self, t: f64) -> Option<(f64, bool)> {
        let f = self.when.focus?;
        let left = f.until - t;
        (left > 0.0 && !self.dragging).then_some((left / f.total, f.phase == Phase::Work))
    }

    /// Wecker oder Timer klingelt: hüpft und klingelt (höchstens 30 s), bis man auf die Figur klickt
    pub fn ring(&mut self, t: f64) {
        self.when.ringing = true;
        self.when.ring_at = t;
        self.start_action("alarm", t);
    }

    pub fn stop_ring(&mut self) {
        self.when.ringing = false;
        if self.action == Some("alarm") {
            self.action = None;
        }
    }

    /// Pausen-Schild sofort zeigen (Menü „Pause zeigen“)
    pub fn show_pause(&mut self, t: f64) {
        self.day.work_start = 1.0;
        self.day.work_next_at = 0.0;
        self.day.last_key_at = t;
        self.update_pause(t);
    }

    /// Klick auf die Figur: Pausen-Schild weg oder Wecker aus (true = Klick erledigt)
    pub(super) fn click_reminder(&mut self, t: f64) -> bool {
        if self.when.pause_until > t {
            self.when.pause_until = 0.0;
        } else if self.when.ringing {
            self.stop_ring();
            self.vy = 0.0;
            self.on_ground = true;
        } else {
            return false;
        }
        self.happy_until = t + 1500.0;
        for _ in 0..3 {
            let (x, y) = (self.x + self.rand(0.0, self.dw), self.y + self.rand(0.0, self.dh * 0.3));
            self.spawn(Kind::Heart, x, y);
        }
        true
    }

    pub(super) fn update_reminders(&mut self, t: f64) {
        self.update_water(t);
        self.update_pause(t);
        self.update_ring(t);
    }

    fn update_ring(&mut self, t: f64) {
        if !self.when.ringing {
            return;
        }
        if self.action != Some("alarm") || !self.acting(t) {
            self.stop_ring();
            return;
        }
        if t - self.when.ring_at < 650.0 {
            return;
        }
        self.when.ring_at = t;
        if self.on_ground && !self.dragging {
            self.on_ground = false;
            self.vy = -260.0;
            self.squash(0.9, 1.1, 120.0, t);
        }
        self.spawn(Kind::Bang, self.x + self.dw * 0.5, self.y - 6.0);
    }

    /// Trinken: alle 80–110 Minuten (nur wenn gerade gearbeitet wird) still ein Glas Wasser
    fn update_water(&mut self, t: f64) {
        if !self.when.drink_on {
            return;
        }
        if self.when.water_at == 0.0 {
            self.when.water_at = t + self.rand(80.0, 100.0) * 60000.0;
        }
        if t < self.when.water_at {
            return;
        }
        if self.dnd(t)
            || self.auto_quiet()
            || self.state == State::Sleep
            || self.dragging
            || self.acting(t)
            || !self.on_ground
            || t - self.day.last_key_at > 5.0 * 60000.0
        {
            return;
        }
        self.when.water_at = t + self.rand(80.0, 110.0) * 60000.0;
        self.start_action("water", t);
    }

    /// Pause: nach 60 Minuten Tippen am Stück (dann alle 30 Minuten) Schild „Pause?“, strecken, winken
    fn update_pause(&mut self, t: f64) {
        if !self.when.pauses || self.day.work_start == 0.0 || t < self.day.work_next_at || t - self.day.last_key_at > 120000.0 || self.dnd(t) {
            return;
        }
        self.day.work_next_at = t + 30.0 * 60000.0;
        self.when.pause_until = t + 12000.0;
        self.start_action("stretch", t);
        self.after(t, 1400.0, Later::PauseWave);
    }
}

/// Fokus-Timer: 25 Minuten Fokus, 5 Minuten Pause, nach 4 Runden 15 Minuten
pub fn phase_minutes(phase: Phase, round: u32) -> f64 {
    match phase {
        Phase::Work => 25.0,
        Phase::Break if round.is_multiple_of(4) => 15.0,
        Phase::Break => 5.0,
    }
}

/// „1 Minute“, „2,5 Minuten“
pub fn minutes_text(m: f64) -> String {
    if m == 1.0 {
        return "1 Minute".into();
    }
    let n = (m * 10.0).round() / 10.0;
    let s = if n.fract() == 0.0 { format!("{n:.0}") } else { format!("{n:.1}").replace('.', ",") };
    format!("{s} Minuten")
}

/// Minuten aus der Eingabe (Komma erlaubt, höchstens ein Tag)
pub fn parse_minutes(text: &str) -> Option<f64> {
    let m: f64 = text.trim().replace(',', ".").parse().ok()?;
    (m.is_finite() && m > 0.0 && m <= 24.0 * 60.0).then_some(m)
}

/// Uhrzeit aus der Eingabe: „7:30“, „7.30“ oder „14“
pub fn parse_clock(text: &str) -> Option<(u32, u32)> {
    let text = text.trim();
    let (h, m) = match text.split_once([':', '.']) {
        Some((h, m)) if m.len() == 2 => (h, m),
        Some(_) => return None,
        None => (text, "0"),
    };
    if h.is_empty() || h.len() > 2 || !h.chars().all(|c| c.is_ascii_digit()) || !m.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (h <= 23 && m <= 59).then_some((h, m))
}

/// in wie vielen Minuten der Wecker klingelt (beim nächsten Mal, wenn es so spät ist)
pub fn minutes_until(now_min: f64, h: u32, m: u32) -> f64 {
    let target = (h * 60 + m) as f64;
    let d = target - now_min;
    if d <= 0.0 { d + 1440.0 } else { d }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eingaben_lesen() {
        assert_eq!(parse_minutes("25"), Some(25.0));
        assert_eq!(parse_minutes(" 2,5 "), Some(2.5));
        assert_eq!(parse_minutes("0"), None);
        assert_eq!(parse_minutes("abc"), None);
        assert_eq!(parse_minutes("2000"), None);
        assert_eq!(parse_clock("7:30"), Some((7, 30)));
        assert_eq!(parse_clock("7.05"), Some((7, 5)));
        assert_eq!(parse_clock("14"), Some((14, 0)));
        assert_eq!(parse_clock("24"), None);
        assert_eq!(parse_clock("7:5"), None);
        assert_eq!(parse_clock("7:60"), None);
        assert_eq!(minutes_text(1.0), "1 Minute");
        assert_eq!(minutes_text(2.5), "2,5 Minuten");
        assert_eq!(minutes_text(30.0), "30 Minuten");
        assert_eq!(minutes_until(7.0 * 60.0, 7, 30), 30.0);
        assert_eq!(minutes_until(8.0 * 60.0, 7, 30), 1410.0);
        assert_eq!(minutes_until(7.5 * 60.0, 7, 30), 1440.0);
        assert_eq!(phase_minutes(Phase::Work, 4), 25.0);
        assert_eq!(phase_minutes(Phase::Break, 3), 5.0);
        assert_eq!(phase_minutes(Phase::Break, 4), 15.0);
    }
}
