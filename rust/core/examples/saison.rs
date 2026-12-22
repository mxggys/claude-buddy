//! Bild: Winterabend mit Laterne, Schnee, Schneemann, Wetter-Schild; Silvester mit Wunderkerze
#[path = "bilder.rs"]
#[allow(dead_code)]
mod bilder;

use buddy_core::kalender::{Date, Extras};
use buddy_core::pet::{Options, Pet};
use buddy_core::screen::Screen;
use buddy_core::sprites::Figure;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "saison".into());
    for (name, date, hour) in [
        ("winterabend", Date { year: 2026, month: 12, day: 24, hour: 21.5 }, 21.5),
        ("silvester", Date { year: 2026, month: 12, day: 31, hour: 19.0 }, 19.0),
    ] {
        let mut p = Pet::new(Figure::load("claude:original").unwrap(), Options::default(), 1200.0, 700.0, None, None, 0.0, 3);
        p.hour = hour;
        p.saison.date = date;
        p.saison.extras = Extras { wetter: true, ..Extras::default() };
        p.saison.weather = buddy_core::wetter::parse_weather(
            r#"{"current":{"temperature_2m":-2,"weather_code":71,"is_day":0,"snowfall":0.3,"cloud_cover":100},"hourly":{"precipitation_probability":[60]}}"#,
        );
        let mut t = 1000.0;
        for _ in 0..(if name == "winterabend" { 3000 } else { 60 }) {
            p.update(0.1, t);
            t += 100.0;
        }
        let mut s = Screen::new(1.0, 2.0);
        s.follow(&p);
        s.render(&mut p, t);
        bilder::png(&s.img, &format!("{out}-{name}.png"));
    }
}
