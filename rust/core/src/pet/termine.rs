//! Trinken-Erinnerung und Pausen-Schild (aus `08-zubehoer.js` und `09-anzeige.js`).

use super::{Kind, Later, Pet, State};

#[derive(Debug, Default)]
pub struct Termine {
    /// Trinken-Erinnerung an, nächstes Glas
    pub drink_on: bool,
    water_at: f64,
    /// Pausen-Erinnerung an, Schild sichtbar bis
    pub pauses: bool,
    pub pause_until: f64,
}

impl Termine {
    pub fn new() -> Self {
        Termine { drink_on: true, pauses: true, ..Default::default() }
    }
}

impl Pet {
    /// Pausen-Schild sofort zeigen (Menü „Pause zeigen“)
    pub fn show_pause(&mut self, t: f64) {
        self.day.work_start = 1.0;
        self.day.work_next_at = 0.0;
        self.day.last_key_at = t;
        self.update_pause(t);
    }

    /// Klick auf die Figur: Pausen-Schild weg (true = Klick erledigt)
    pub(super) fn click_reminder(&mut self, t: f64) -> bool {
        if self.when.pause_until <= t {
            return false;
        }
        self.when.pause_until = 0.0;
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
