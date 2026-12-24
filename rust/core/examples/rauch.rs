//! Bogen mit Rauchen und Effekten zum Anschauen: `cargo run -p buddy-core --example rauch -- ausgabe.png`
use buddy_core::canvas::Canvas;
use buddy_core::pet::{Options, Pet};
use buddy_core::screen::Screen;

#[path = "bilder.rs"]
#[allow(dead_code)]
mod bilder;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("rauch.png".into());
    let shots: &[(&str, &str, Option<&str>, f64)] = &[
        ("claude", "CIGARETTE", None, 1700.0),
        ("claude", "FRUITVAPE", Some("SMOKEAURA"), 1700.0),
        ("igel", "CIGARXXL", Some("AURORA"), 4000.0),
        ("mokka", "JOINT", Some("GOLDOUTLINE"), 4000.0),
        ("orangi", "VAPEXXL", Some("SMOKEAURA"), 1500.0),
    ];
    let (cw, ch) = (450usize, 300usize);
    let mut sheet = Canvas::new(cw * shots.len(), ch);
    for (i, (id, mouth, fx, wait)) in shots.iter().enumerate() {
        let fig = buddy_core::settings::figure_for(id, "original", 1.0);
        let mut p = Pet::new(fig, Options { walking: false, ..Options::default() }, 1000.0, 600.0, Some(500.0), None, 0.0, 5);
        p.hour = 12.0;
        p.items.mouth = buddy_core::scene::item(mouth);
        p.items.effect = *fx;
        p.smoke.effect = *fx;
        p.smoke.by_itself = false;
        let mut s = Screen::new(1.0, 1.5);
        let mut t = 3000.0;
        for _ in 0..60 {
            p.update(1.0 / 30.0, t);
            t += 33.0;
        }
        p.action = None;
        p.use_mouth_item(t);
        let end = t + wait;
        while t < end {
            p.update(1.0 / 30.0, t);
            s.follow(&p);
            s.render(&mut p, t);
            t += 33.0;
        }
        for y in 0..ch {
            for x in 0..cw {
                let bg = if ((x / 10) + (y / 10)) % 2 == 0 { [60, 66, 80] } else { [50, 56, 70] };
                sheet.set((i * cw + x) as i32, y as i32, bg);
                let c = s.img.get(x as i32, y as i32);
                sheet.blend((i * cw + x) as i32, y as i32, [c[0], c[1], c[2]], c[3] as f64 / 255.0);
            }
        }
    }
    bilder::png(&sheet, &path);
}
