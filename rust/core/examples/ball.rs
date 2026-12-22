//! Bild: Ballspiel mit Korb im breiten Fenster
#[path = "bilder.rs"]
#[allow(dead_code)]
mod bilder;
use buddy_core::pet::{Options, Pet};
use buddy_core::screen::Screen;
use buddy_core::sprites::Figure;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "ball.png".into());
    let mut p = Pet::new(Figure::load("claude:original").unwrap(), Options::default(), 900.0, 700.0, None, None, 0.0, 3);
    let mut t = 1000.0;
    p.start_hoop(t);
    for _ in 0..40 {
        p.update(1.0 / 30.0, t);
        t += 33.3;
    }
    let mut s = Screen::new_wide(1.0, 1.0, p.area_w);
    s.follow(&p);
    s.render(&mut p, t);
    for l in s.labels(&p, t) {
        println!("Schild: {} bei {:.0},{:.0}", l.text, l.cx, l.cy);
    }
    bilder::png(&s.img, &out);
}
