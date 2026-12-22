//! Begleiter benutzen (aus `08-zubehoer.js`): Klick ohne Mund-Teil oder ab und zu von selbst.
//! Bong und Shisha blubbern und geben eine dicke Wolke, Dosen machen kurz hyper, Bubble-Tea schlürfen,
//! Kühlschrank auf und eine Dose raus, Snus unter die Lippe, Sturmfeuerzeug auf, Teddy kuscheln.

use super::{Kind, Later, Particle, Pet, State};

impl Pet {
    /// Begleiter benutzen; false, wenn es nichts zu tun gibt
    pub fn use_buddy(&mut self, t: f64) -> bool {
        let Some(item) = self.items.buddy else { return false };
        if self.acting(t) || self.state == State::Sleep || self.dnd(t) {
            return false;
        }
        match item {
            "ZIPPO" => {
                self.smoke.zippo_open_until = t + 2500.0;
                let (x, y) = self.grid_point(self.fig.width as f64 + 5.0, self.fig.height as f64 - 8.0);
                for _ in 0..3 {
                    let (vx, vy) = (self.rand(-30.0, 30.0), self.rand(-60.0, -20.0));
                    self.particles.push(Particle { kind: Kind::Crumb, x, y, vx, vy, life: 0.6, color: [0xff, 0xd0, 0x4a], ..Default::default() });
                }
                return true;
            }
            "MINITEDDY" => {
                self.happy_until = t + 1500.0;
                for i in 0..4 {
                    self.after(t, i as f64 * 180.0, Later::BuddyHeart);
                }
                return true;
            }
            "FRIDGE" => {
                self.start_action("fridge", t);
                self.after(t, 1200.0, Later::FridgeCan);
                return true;
            }
            _ => {}
        }
        let action = match item {
            "BLACKCAN" | "ORANGECAN" | "LIMECAN" | "ENERGYCAN" => "energy",
            "SHISHA" => "shisha",
            "BONG" => "bong",
            "SNUSCAN" => "snus",
            "BUBBLETEA" => "boba",
            _ => return false,
        };
        self.start_action(action, t);
        match action {
            "shisha" | "bong" => {
                let bong = action == "bong";
                for i in 0..8 {
                    self.after(t, 300.0 + i as f64 * 140.0, Later::Bubble(bong));
                }
                self.after(t, if bong { 1950.0 } else { 1650.0 }, Later::BuddyCloud(bong));
            }
            "energy" => self.after(t, 1900.0, Later::Hyper),
            "snus" => self.after(t, 900.0, Later::Snus),
            _ => {}
        }
        self.care.want_stat.push("gestreichelt");
        true
    }

    /// von selbst benutzen (Einstellung „Raucht von selbst“, gleicher Takt)
    pub(super) fn update_buddy(&mut self, t: f64) {
        let Some(item) = self.items.buddy else { return };
        if !self.smoke.by_itself || self.hard_save() || self.state != State::Idle || self.acting(t) || self.is_typing(t) || !self.on_ground {
            return;
        }
        let every = match item {
            "BLACKCAN" | "ORANGECAN" | "LIMECAN" | "BONG" => 90.0,
            "SHISHA" | "MINITEDDY" => 60.0,
            "ENERGYCAN" => 100.0,
            "SNUSCAN" => 150.0,
            "ZIPPO" => 30.0,
            "BUBBLETEA" => 80.0,
            "FRIDGE" => 140.0,
            _ => return,
        };
        let gap = every * 1000.0 / self.smoke.rate.max(0.1);
        if self.smoke.next_buddy == 0.0 {
            self.smoke.next_buddy = t + gap * self.rand(0.3, 1.0);
        }
        if t < self.smoke.next_buddy {
            return;
        }
        self.smoke.next_buddy = t + gap * self.rand(0.7, 1.3);
        self.use_buddy(t);
    }

    pub(super) fn buddy_later(&mut self, w: Later, t: f64) {
        match w {
            Later::BuddyHeart => {
                let (x, y) = (self.x + self.dw * self.rand(0.5, 1.1), self.y + self.dh * 0.3);
                self.spawn(Kind::Heart, x, y);
            }
            Later::FridgeCan => {
                if self.on_ground && !self.dragging {
                    self.start_action("energy", t);
                    self.after(t, 1900.0, Later::BounceAfter);
                }
            }
            Later::BounceAfter => {
                if self.on_ground {
                    self.start_action("bounce", t);
                }
            }
            Later::Bubble(bong) => {
                let (x, y) = if bong {
                    let (mx, my) = self.fig.anchor("mug").unwrap_or((-9, (self.fig.height as f64 * 0.45).round() as i32));
                    let dx = self.rand(-2.0, 2.0);
                    self.grid_point(mx as f64 + 4.0 + dx, my as f64 + 2.0)
                } else {
                    let dx = self.rand(-2.0, 2.0);
                    self.grid_point(self.fig.width as f64 + 5.0 + dx, self.fig.height as f64 - 3.0)
                };
                let (vx, vy) = (self.rand(-4.0, 4.0), self.rand(-22.0, -14.0));
                self.particles.push(Particle { kind: Kind::Bubble, x, y, vx, vy, life: 1.0, ..Default::default() });
            }
            Later::BuddyCloud(bong) => {
                self.smoke_later(Later::ShishaCloud, t);
                if bong && self.smoke.high {
                    self.smoke.stoned_until = t + 120000.0;
                    if self.smoke.munchies_until < t {
                        self.after(t, 7000.0, Later::Munchies);
                    }
                }
            }
            Later::Hyper => {
                if !self.on_ground || self.dragging {
                    return;
                }
                self.start_action("bounce", t);
                for _ in 0..6 {
                    let (x, y) = (self.x + self.dw * self.rand(0.1, 0.9), self.y + self.dh * self.rand(0.1, 0.6));
                    let (vx, vy, seed) = (self.rand(-60.0, 60.0), self.rand(-60.0, 0.0), self.rand(0.0, 6.0));
                    let spin = self.rand(0.0, std::f64::consts::TAU);
                    self.particles.push(Particle { kind: Kind::Spark, x, y, vx, vy, life: 1.0, seed, spin, ..Default::default() });
                }
            }
            Later::Snus => self.smoke.snus_until = t + 90000.0,
            _ => {}
        }
    }
}
