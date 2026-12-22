//! Fokus-Ring und Wecker zum Anschauen: `cargo run -p buddy-core --example fokus -- ausgabe.png`
use buddy_core::canvas::Canvas;
use buddy_core::pet::{FocusEvent, Options, Pet, Phase};
use buddy_core::screen::Screen;

#[path = "bilder.rs"]
#[allow(dead_code)]
mod bilder;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("fokus.png".into());
    let (cw, ch) = (450usize, 300usize);
    let mut sheet = Canvas::new(cw * 3, ch);
    for i in 0..3 {
        let fig = buddy_core::settings::figure_for(["claude", "igel", "mokka"][i], "original", 1.0);
        let mut p = Pet::new(fig, Options { walking: false, ..Options::default() }, 1000.0, 600.0, Some(500.0), None, 0.0, 5);
        p.hour = 12.0;
        let mut s = Screen::new(1.0, 1.5);
        let mut t = 3000.0;
        for _ in 0..30 {
            p.update(1.0 / 30.0, t);
            t += 33.0;
        }
        match i {
            0 => p.on_focus(Some((Phase::Work, t + 60000.0, 1)), FocusEvent::Restore, t - 40000.0),
            1 => p.on_focus(Some((Phase::Break, t + 20000.0, 1)), FocusEvent::Restore, t - 60000.0),
            _ => p.ring(t),
        }
        for _ in 0..20 {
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
