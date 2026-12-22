//! Tägliches Geschenk (aus `09-anzeige.js`): Päckchen neben der Figur, Klick packt aus, das Teil springt heraus.
//! Was drin ist, bestimmt das Programm (`stats::open_gift`).

use super::{Kind, Pet};
use crate::scene::ITEMS;

#[derive(Debug, Default)]
pub struct Gift {
    /// heute liegt eins bereit (golden: seltenes Päckchen)
    pub ready: bool,
    pub gold: bool,
    placed: bool,
    /// Auspacken: Teil (Vorschau), Ort, Ende, golden
    pub reveal: Option<(Option<&'static str>, f64, f64, f64, bool)>,
    /// fürs Programm: Geschenk öffnen
    pub want_open: bool,
    /// nach dem Auspacken anziehen: (wann, Platz, Teil)
    pending: Option<(f64, &'static str, &'static str)>,
}

/// Lage des Päckchens: x, y, Breite, Höhe, Pixelgröße
pub type GiftBox = (f64, f64, f64, f64, f64);

impl Pet {
    pub fn gift_rows(&self) -> &'static str {
        if self.gift.gold { "GIFTGOLD" } else { "GIFT" }
    }

    /// Päckchen neben der Figur, nie außerhalb des sichtbaren Ausschnitts und nie über ihr
    pub fn gift_box(&self) -> Option<GiftBox> {
        if !self.gift.ready || !self.gift.placed {
            return None;
        }
        let rows = &self.fig.props.get(self.gift_rows())?.rows;
        let px = (self.scale * 0.9).max(12.0 / rows[0].chars().count() as f64);
        let (w, h) = (rows[0].chars().count() as f64 * px, rows.len() as f64 * px);
        let gap = (3.0 * self.scale * self.fig.pm as f64).max(4.0);
        let (vw, _) = crate::screen::window_size(self.opt.size);
        let vx0 = crate::scene::js_round((self.x + self.dw / 2.0 - vw / 2.0).min(self.area_w - vw).max(0.0));
        let vx1 = vx0 + vw;
        let (left, right) = (self.x - gap - w, self.x + self.dw + gap);
        let x = if left >= vx0 + 2.0 {
            left
        } else if right + w <= vx1 - 2.0 {
            right
        } else if left >= vx0 {
            left
        } else {
            (vx0 + 2.0).max((vx1 - w - 2.0).min(right))
        };
        Some((x, self.bottom_y() + self.dh - h, w, h, px))
    }

    pub fn over_gift(&self, x: f64, y: f64) -> bool {
        let Some((gx, gy, w, h, _)) = self.gift_box() else { return false };
        let (px, py) = (((28.0 - w) / 2.0).max(4.0), ((28.0 - h) / 2.0).max(4.0));
        x >= gx - px && x <= gx + w + px && y >= gy - py && y <= gy + h + py
    }

    pub(super) fn update_gift(&mut self, dt: f64, t: f64) {
        if self.gift.ready && !self.gift.placed && self.on_ground && self.walk_to.is_none() {
            self.gift.placed = true;
        }
        if let Some((x, y, w, h, _)) = self.gift_box() {
            // goldenes Päckchen funkelt
            if self.gift.gold && self.chance() < dt * 4.8 {
                let (sx, sy) = (x + self.rand(0.0, w), y + self.rand(-4.0, h * 0.5));
                self.spawn(Kind::Star, sx, sy);
            }
        }
        if let Some((item, rx, ry, until, _)) = self.gift.reveal {
            if until <= t {
                self.gift.reveal = None;
            } else if item.is_some() {
                let fade = self.reveal_fade(t);
                if self.chance() < dt * 21.0 * fade {
                    let r = 30.0 * self.opt.size.max(0.6);
                    let (sx, sy) = (rx + self.rand(-r, r), ry - r + self.rand(-r, r) * 0.8);
                    self.spawn(Kind::Star, sx, sy);
                }
            }
        }
        if let Some((at, slot, item)) = self.gift.pending {
            if at <= t {
                self.gift.pending = None;
                self.react("cheer", t);
                match slot {
                    "mund" => self.items.mouth = Some(item),
                    "hand" => self.items.hand = Some(item),
                    "hals" => self.items.hals = Some(item),
                    "begleiter" => self.items.buddy = Some(item),
                    "kopf" => self.items.hat = Some(item),
                    _ => {}
                }
            }
        }
    }

    pub fn reveal_fade(&self, t: f64) -> f64 {
        let Some((_, _, _, until, _)) = self.gift.reveal else { return 0.0 };
        let k = 1.0 - (until - t) / 2500.0;
        if k > 0.8 { (1.0 - k) / 0.2 } else { 1.0 }
    }

    /// Klick aufs Päckchen
    pub(super) fn open_gift(&mut self, t: f64) {
        let Some((x, y, w, _, _)) = self.gift_box() else { return };
        self.gift.ready = false;
        self.gift.placed = false;
        self.confetti(24, x + w / 2.0 - 10.0, 20.0, y, 0.0, 0.0);
        self.squash(0.9, 1.1, 140.0, t);
        self.look_target = Some((x + w / 2.0, y, t + 2500.0));
        self.gift.reveal = Some((None, x + w / 2.0, y - 6.0, t + 2500.0, false));
        self.gift.want_open = true;
    }

    /// das Programm sagt, was drin war
    pub fn on_gift(&mut self, item: Option<&'static str>, golden: bool, t: f64) {
        let slot = item.and_then(|i| ITEMS.iter().find(|x| x.0 == i)).map(|x| x.2);
        let preview = match item {
            Some("NEONVAPE") => Some("VAPE"),
            Some("BED") => Some("MINITEDDY"),
            Some(_) if slot == Some("effekt") => Some("STAR"),
            other => other,
        };
        if let Some(r) = self.gift.reveal.as_mut() {
            r.0 = preview.filter(|p| self.fig.props.contains_key(*p));
            r.4 = golden;
        }
        if golden {
            let k = self.opt.size.max(0.5);
            self.confetti(30, self.x - self.dw * 0.5, self.dw * 2.0, self.y, 0.0, 60.0 * k);
        }
        if let (Some(item), Some(slot)) = (item, slot) {
            self.gift.pending = Some((t + 1600.0, slot, item));
        } else {
            self.gift.pending = None;
            self.after(t, 1600.0, super::Later::Cheer);
        }
    }
}
