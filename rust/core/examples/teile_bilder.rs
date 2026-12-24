//! Bilder aller Zubehör-Teile an Mini-Claude: `cargo run -p buddy-core --example teile_bilder -- ordner`
#[path = "bilder.rs"]
#[allow(dead_code)]
mod bilder;
use buddy_core::canvas::Canvas;
use buddy_core::pet::{Options, Pet};
use buddy_core::scene::ITEMS;
use buddy_core::screen::Screen;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or("teile".into());
    std::fs::create_dir_all(&dir).unwrap();
    let dpr = 3.0;
    let mut manifest = Vec::new();
    for (name, label, slot, gold) in ITEMS {
        let mut p =
            Pet::new(buddy_core::settings::figure_for("claude", "original", 1.0), Options::default(), 1000.0, 600.0, Some(500.0), None, 0.0, 3);
        p.hour = 12.0;
        p.cursor = Some((300.0, 300.0));
        let n: &'static str = name;
        match *slot {
            "kopf" => p.items.hat = Some(n),
            "mund" => p.items.mouth = Some(n),
            "hand" => p.items.hand = Some(n),
            "hals" => p.items.hals = Some(n),
            "begleiter" => p.items.buddy = Some(n),
            _ => {
                p.items.effect = Some(n);
                p.smoke.effect = Some(n);
                if n == "RINGPRO" {
                    p.items.mouth = Some("CIGAR");
                }
            }
        }
        // Effekte entstehen mit der Zeit: 4 Sekunden laufen lassen (Bild für Bild wie im Programm)
        let t = 10000.0;
        let mut s = Screen::new(1.0, dpr);
        for k in 0..240 {
            let tk = t - 4000.0 + k as f64 * 1000.0 / 60.0;
            if n == "RINGPRO" && k == 130 {
                p.action = None;
                p.use_mouth_item(tk);
            }
            p.update(1.0 / 60.0, tk);
            if *slot == "effekt" {
                s.follow(&p);
                s.render(&mut p, tk);
            }
        }
        p.action = None;
        s.follow(&p);
        s.render(&mut p, t);
        // auf das Gezeichnete zuschneiden
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        for y in 0..s.img.height {
            for x in 0..s.img.width {
                if s.img.get(x as i32, y as i32)[3] > 0 {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x);
                    y1 = y1.max(y);
                }
            }
        }
        let m = 12;
        let (x0, y0) = (x0.saturating_sub(m), y0.saturating_sub(m));
        let (x1, y1) = ((x1 + m).min(s.img.width - 1), (y1 + m).min(s.img.height - 1));
        let mut c = Canvas::new(x1 - x0 + 1, y1 - y0 + 1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                c.set_rgba((x - x0) as i32, (y - y0) as i32, s.img.get(x as i32, y as i32));
            }
        }
        bilder::png(&c, &format!("{dir}/{name}.png"));
        manifest.push(serde_json::json!({ "id": name, "name": label, "slot": slot, "gold": gold }));
    }
    std::fs::write(format!("{dir}/teile.json"), serde_json::to_string_pretty(&manifest).unwrap()).unwrap();
    println!("{} Teile", manifest.len());
}
