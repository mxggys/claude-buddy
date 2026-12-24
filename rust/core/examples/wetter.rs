//! Wetter-Spiel ansehen: `cargo run -p buddy-core --example wetter -- ordner`
#[path = "bilder.rs"]
#[allow(dead_code)]
mod bilder;
use buddy_core::canvas::Canvas;
use buddy_core::pet::{Options, Pet};
use buddy_core::screen::Screen;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or("wetter".into());
    std::fs::create_dir_all(&dir).unwrap();
    let cases: &[(&str, [f64; 4], f64)] = &[
        ("start", [0.4, 0.0, 0.0, 0.0], 3000.0),
        ("schneesturm", [1.0, 0.0, 0.8, 0.0], 14000.0),
        ("regen", [0.0, 0.7, 0.1, 0.0], 9000.0),
        ("regenbogen", [0.0, 0.3, 0.0, 0.8], 6000.0),
        ("gewitter", [0.0, 1.0, 0.8, 0.0], 9000.0),
        ("hitze", [0.0, 0.0, 0.0, 1.0], 6000.0),
    ];
    for (name, level, ms) in cases {
        let mut p =
            Pet::new(buddy_core::settings::figure_for("claude", "original", 1.0), Options::default(), 1200.0, 700.0, Some(560.0), None, 0.0, 3);
        p.hour = 12.0;
        let mut t = 10000.0;
        for _ in 0..30 {
            p.update(1.0 / 60.0, t);
            t += 1000.0 / 60.0;
        }
        p.toggle_wetter(t);
        p.spiel.wetter.as_mut().unwrap().level = *level;
        let mut s = Screen::new_wide(1.0, 1.5, 1200.0);
        let steps = (ms / (1000.0 / 60.0)) as i32;
        for k in 0..steps {
            p.update(1.0 / 60.0, t);
            if *name == "gewitter" && k == steps - 3 {
                let w = p.spiel.wetter.as_mut().unwrap();
                w.bolt_until = t + 200.0;
                w.bolt_x = 0.3;
            }
            t += 1000.0 / 60.0;
        }
        s.follow(&p);
        s.render(&mut p, t);
        let l = p.wetter_layout();
        let (vx, vy) = (s.view.0, s.view.1);
        let crop = |v: f64, o: f64| ((v - o) * 1.5).max(0.0) as usize;
        let (x0, y0) = (crop(l.panel.0 - 10.0, vx), crop(l.panel.1 - 10.0, vy));
        let (x1, y1) = (crop(l.field.2 + 10.0, vx).min(s.img.width), crop(l.field.3 + 10.0, vy).min(s.img.height));
        let mut c = Canvas::new(x1 - x0, y1 - y0);
        for y in y0..y1 {
            for x in x0..x1 {
                let bg = if ((x / 12) + (y / 12)) % 2 == 0 { [70, 90, 120] } else { [60, 78, 105] };
                c.set((x - x0) as i32, (y - y0) as i32, bg);
                let px = s.img.get(x as i32, y as i32);
                c.blend((x - x0) as i32, (y - y0) as i32, [px[0], px[1], px[2]], px[3] as f64 / 255.0);
            }
        }
        bilder::png(&c, &format!("{dir}/{name}.png"));
        let labels = s.labels(&p, t);
        println!("{name}: action {:?}, {} labels", p.action, labels.len());
    }
}
