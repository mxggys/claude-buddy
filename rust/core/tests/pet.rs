//! Verhalten im Zeitraffer: landet, wird geworfen, hüpft beim Klick, schläft ein, malt jedes Bild ohne Fehler.
use buddy_core::pet::{Desk, Lively, Options, Pet, Platform, Rect, Side, State};
use buddy_core::screen::Screen;
use buddy_core::sprites::{Figure, keys};

fn pet(key: &str, lively: Lively) -> Pet {
    let opt = Options { lively, walking: true, ..Options::default() };
    Pet::new(Figure::load(key).unwrap(), opt, 1920.0, 1040.0, None, None, 0.0, 7)
}

#[test]
fn steht_unten_rechts_und_landet() {
    let mut p = pet("claude:original", Lively::Normal);
    assert!((p.y + p.dh - 1040.0).abs() < 0.01);
    assert!(p.x > 1500.0);
    // hochheben und loslassen: fällt zurück auf den Boden
    let (gx, gy) = (p.x + p.dw / 2.0, p.y + p.dh / 2.0);
    assert!(p.pointer_down(gx, gy, 1000.0, 1));
    for i in 1..=10 {
        p.pointer_move(gx, gy - 40.0 * i as f64, 1000.0 + i as f64 * 200.0, 1);
    }
    p.pointer_up(3100.0);
    assert!(!p.on_ground);
    let mut t = 3100.0;
    while t < 6000.0 {
        p.update(1.0 / 60.0, t);
        t += 1000.0 / 60.0;
    }
    assert!(p.on_ground, "nicht gelandet");
    assert!((p.y + p.dh - 1040.0).abs() < 0.01);
    assert!(p.save_home.is_some(), "Stammplatz nicht gemerkt");
}

#[test]
fn wurf_fliegt_seitwaerts() {
    let mut p = pet("igel:original", Lively::Normal);
    let (gx, gy) = (p.x + p.dw / 2.0, p.y + p.dh / 2.0);
    let x0 = p.x;
    p.pointer_down(gx, gy, 0.0, 1);
    for i in 1..=6 {
        p.pointer_move(gx - 30.0 * i as f64, gy - 30.0 * i as f64, i as f64 * 16.0, 1);
    }
    p.pointer_up(100.0);
    assert!(p.vx < -250.0, "kein Wurf: vx {}", p.vx);
    let mut t = 100.0;
    while t < 3000.0 {
        p.update(1.0 / 60.0, t);
        t += 1000.0 / 60.0;
    }
    assert!(p.x < x0 - 200.0, "nicht weit geflogen");
    assert!(p.on_ground);
}

#[test]
fn klick_huepft() {
    let mut p = pet("claude:original", Lively::Ruhig);
    let (gx, gy) = (p.x + p.dw / 2.0, p.y + p.dh / 2.0);
    p.pointer_down(gx, gy, 5000.0, 1);
    p.pointer_up(5050.0);
    assert!(p.vy < 0.0);
    assert_eq!(p.current_frame(5060.0), "quack");
}

#[test]
fn schlaeft_nach_pause_und_wacht_auf() {
    let mut p = pet("claude:original", Lively::Ruhig);
    p.hour = 14.5;
    let mut t = 0.0;
    while t < 13.0 * 60000.0 {
        p.update(0.1, t);
        t += 100.0;
    }
    assert_eq!(p.state, State::Sleep);
    p.pointer_move(100.0, 100.0, t, 1);
    p.pointer_move(400.0, 300.0, t + 50.0, 1);
    assert_eq!(p.state, State::Idle);
}

#[test]
fn alle_figuren_eine_stunde_im_zeitraffer() {
    // jede Figur in einem eigenen Thread (gleiche Prüfungen, nur schneller)
    let runs: Vec<_> = keys()
        .into_iter()
        .filter(|k| k.ends_with(":original"))
        .map(|key| {
            std::thread::spawn(move || {
                let mut actions = std::collections::HashSet::new();
                let mut p = pet(&key, Lively::Lebhaft);
                let mut s = Screen::new(1.0, 1.25);
                let mut t: f64 = 0.0;
                let mut frames = 0;
                while t < 60.0 * 60000.0 {
                    // Maus kreist ab und zu, damit sie wach bleibt
                    if (t as i64 / 1000) % 40 == 0 {
                        let a = t / 300.0;
                        p.pointer_move(1600.0 + a.cos() * 300.0, 800.0 + a.sin() * 200.0, t, 1);
                    }
                    p.update(1.0 / 30.0, t);
                    if let Some(a) = p.action {
                        actions.insert(a);
                    }
                    if (t as i64) % 2000 < 34 {
                        s.follow(&p);
                        s.render(&mut p, t);
                        frames += 1;
                        assert!(s.img.data.as_chunks::<4>().0.iter().any(|c| c[3] > 0), "{key}: leeres Bild bei {t}");
                    }
                    assert!(p.x.is_finite() && p.y.is_finite());
                    assert!(p.y + p.dh <= 1040.01, "{key}: unter dem Boden");
                    t += 1000.0 / 30.0;
                }
                assert!(frames > 100);
                actions
            })
        })
        .collect();
    let mut actions = std::collections::HashSet::new();
    for r in runs {
        actions.extend(r.join().expect("Figur im Zeitraffer"));
    }
    assert!(actions.len() > 15, "zu wenige Aktionen: {actions:?}");
}

#[test]
fn tippt_mit_und_stapelt_dosen() {
    let mut p = pet("claude:original", Lively::Normal);
    let mut t = 2000.0;
    while t < 4000.0 {
        p.update(1.0 / 60.0, t);
        t += 1000.0 / 60.0;
    }
    // ruhig tippen: 3 Tasten pro Sekunde
    for _ in 0..40 {
        p.on_key(t, 1);
        p.update(1.0 / 60.0, t);
        t += 333.0;
    }
    assert!(p.is_typing(t - 300.0));
    let (scene, frame) = p.scene(t - 300.0);
    assert!(scene.typing.is_some());
    assert!(frame.starts_with("tap") || frame.starts_with("type"), "Pose {frame}");
    let screen = Screen::new(1.0, 1.0);
    // nach der Pause wieder da: Freude und Sprechblase (nur mit Sprüchen)
    p.day.chatty = true;
    t += 25.0 * 60000.0;
    p.on_key(t, 1);
    let label = screen.label(&p, t + 10.0).expect("Sprechblase");
    assert_eq!(label.text, "👋");
    assert!(label.symbol);

    // Dose: alle 300 Tasten eine leer
    let mut d = pet("orangi:original", Lively::Ruhig);
    for i in 0..650 {
        d.on_key(10000.0 + i as f64 * 400.0, 5);
    }
    assert_eq!(d.stack_now(5), 2);
    assert_eq!(d.stack_now(6), 0);
    let (scene, _) = d.scene(10000.0 + 649.0 * 400.0);
    assert_eq!(scene.stack, 2);
}

#[test]
fn ohne_sprueche_nur_claude_und_fokus() {
    let mut p = pet("claude:original", Lively::Lebhaft);
    assert!(!p.day.chatty, "Sprüche sind standardmäßig aus");
    p.say("Ab ins Bett! 🌙", 3000.0, false, 1000.0);
    assert!(p.label_now(1100.0).is_none());
    p.show_summary("Heute 3 Std. am PC", 1200.0);
    assert!(p.label_now(1300.0).is_none(), "keine Tagesbilanz");
    p.say("🍪", 3000.0, false, 1400.0);
    assert!(p.label_now(1500.0).is_none());
    p.say("Claude ist fertig! 🎉", 3000.0, false, 2000.0);
    assert_eq!(p.label_now(2100.0).unwrap().0, "Claude ist fertig!");
    p.say("Fokus 🍅", 3000.0, true, 6000.0);
    assert_eq!(p.label_now(6100.0).unwrap().0, "Fokus");
}

#[test]
fn programme_und_ruhe() {
    let mut p = pet("claude:original", Lively::Lebhaft);
    p.day.chatty = true;
    p.set_app(Some("meeting"), false, 1000.0);
    assert!(p.calm_now());
    p.say("Pause? ☕", 3000.0, false, 1100.0);
    assert!(p.label_now(1200.0).is_none(), "im Meeting still");
    p.set_app(Some("code"), false, 2000.0);
    assert!(!p.calm_now());
    p.say("Pause? ☕", 3000.0, false, 2100.0);
    assert_eq!(p.label_now(2200.0).unwrap().0, "☕");
    p.day.symbols = false;
    p.say("Pause? ☕", 3000.0, false, 2300.0);
    assert_eq!(p.label_now(2400.0).unwrap().0, "Pause? ☕");
}

#[test]
fn fuettern_kitzeln_streicheln() {
    for key in ["claude:original", "igel:original", "orangi:original", "monsti:original", "kuschel:original", "mokka:original"] {
        let mut p = pet(key, Lively::Normal);
        let mut screen = Screen::new(1.0, 1.25);
        let mut t = 2000.0;
        while t < 4000.0 {
            p.update(1.0 / 60.0, t);
            t += 1000.0 / 60.0;
        }
        p.feed(t, 1);
        assert!(p.eating());
        let end = t + 8000.0;
        while t < end {
            p.update(1.0 / 60.0, t);
            screen.follow(&p);
            screen.render(&mut p, t);
            t += 1000.0 / 60.0;
        }
        assert!(!p.eating(), "{key}: isst noch");
        assert_eq!(p.care.want_stat, vec!["gefuettert"], "{key}");
        assert!(p.care.want_mood[0] >= 15.0);
        p.care.want_stat.clear();
        // kitzeln: schnell hin und her über der Figur
        let (cx, cy) = (p.x + p.dw / 2.0, p.y + p.dh / 2.0);
        for i in 0..12 {
            let dx = if i % 2 == 0 { -p.dw * 0.3 } else { p.dw * 0.3 };
            p.pointer_move(cx + dx, cy, t, 1);
            t += 60.0;
        }
        assert_eq!(p.action, Some("tickle"), "{key}");
        assert!(p.care.want_stat.contains(&"gestreichelt"));
    }
    // mit gedrückter rechter Taste streicheln
    let mut p = pet("claude:original", Lively::Normal);
    p.set_right_button(true);
    let (cx, cy) = (p.x + p.dw / 2.0, p.y + p.dh / 2.0);
    let mut t = 5000.0;
    for i in 0..40 {
        p.pointer_move(cx + (i % 4) as f64 * 3.0, cy + (i % 3) as f64 * 3.0, t, 1);
        t += 400.0;
    }
    assert!(p.care.want_stat.contains(&"gestreichelt"));
}

#[test]
fn geschenk_auspacken() {
    let mut p = pet("claude:original", Lively::Normal);
    p.gift.ready = true;
    let mut screen = Screen::new(1.0, 1.0);
    let mut t = 2000.0;
    while t < 3000.0 {
        p.update(1.0 / 60.0, t);
        t += 1000.0 / 60.0;
    }
    let (gx, gy, w, h, _) = p.gift_box().expect("Päckchen liegt da");
    assert!(gx + w < p.x || gx > p.x + p.dw, "nicht über der Figur");
    assert!(!p.pointer_down(gx + w / 2.0, gy + h / 2.0, t, 1), "kein Ziehen");
    assert!(p.gift.want_open);
    p.gift.want_open = false;
    p.on_gift(Some("CROWN"), false, t);
    let end = t + 3000.0;
    while t < end {
        p.update(1.0 / 60.0, t);
        screen.follow(&p);
        screen.render(&mut p, t);
        t += 1000.0 / 60.0;
    }
    assert_eq!(p.items.hat, Some("CROWN"));
    assert!(p.gift_box().is_none());
}

#[test]
fn rauchen_und_effekte() {
    use buddy_core::pet::Kind;
    let mut p = pet("claude:original", Lively::Ruhig);
    p.items.mouth = Some("CIGARETTE");
    p.items.buddy = Some("ASHTRAY");
    p.smoke.by_itself = false;
    let mut screen = Screen::new(1.0, 1.5);
    let mut t = 2000.0;
    let step = |p: &mut Pet, screen: &mut Screen, t: &mut f64, ms: f64| {
        let end = *t + ms;
        while *t < end {
            p.update(1.0 / 30.0, *t);
            screen.follow(p);
            screen.render(p, *t);
            *t += 1000.0 / 30.0;
        }
    };
    step(&mut p, &mut screen, &mut t, 1000.0);
    // Klick: Zug nehmen, danach ausatmen
    assert!(p.use_mouth_item(t));
    assert_eq!(p.action, Some("drag"));
    step(&mut p, &mut screen, &mut t, 1500.0);
    assert!(p.particles.iter().any(|q| q.kind == Kind::Smoke), "kein Rauch");
    // nach dem Zug: feine Rauchfäden aus der Glut
    step(&mut p, &mut screen, &mut t, 1500.0);
    assert!(p.particles.iter().any(|q| q.kind == Kind::Wisp), "keine Rauchfäden");
    // abgebrannt: ausdrücken, Kippe in den Aschenbecher, neue anzünden
    p.items.cig_left = 0.4;
    step(&mut p, &mut screen, &mut t, 3500.0);
    assert_eq!(p.items.butts, 1);
    assert_eq!(p.items.cig_left.ceil(), 9.0);
    // Vape und alle Effekte zeichnen ohne Fehler
    for fx in ["SMOKEAURA", "RINGPRO", "GOLDDUST", "GLITTER", "GOLDOUTLINE", "SNOWAROUND", "COZYGLOW", "AURORA"] {
        p.smoke.effect = Some(fx);
        p.items.effect = Some(fx);
        p.items.mouth = Some(if fx == "RINGPRO" { "CIGAR" } else { "FRUITVAPE" });
        p.action = None;
        p.use_mouth_item(t);
        step(&mut p, &mut screen, &mut t, 2500.0);
    }
}

#[test]
fn begleiter_benutzen() {
    use buddy_core::pet::Kind;
    let mut p = pet("claude:original", Lively::Ruhig);
    p.smoke.by_itself = false;
    let mut screen = Screen::new(1.0, 1.5);
    let mut t = 2000.0;
    let step = |p: &mut Pet, screen: &mut Screen, t: &mut f64, ms: f64| {
        let end = *t + ms;
        while *t < end {
            p.update(1.0 / 30.0, *t);
            screen.follow(p);
            screen.render(p, *t);
            *t += 1000.0 / 30.0;
        }
    };
    step(&mut p, &mut screen, &mut t, 1000.0);
    // ohne Begleiter: nichts zu tun
    assert!(!p.use_buddy(t));
    // Bong: blubbern, Wolke, rote Augen, danach Heißhunger
    p.items.buddy = Some("BONG");
    p.action = None;
    assert!(p.use_buddy(t));
    assert_eq!(p.action, Some("bong"));
    step(&mut p, &mut screen, &mut t, 1200.0);
    assert!(p.particles.iter().any(|q| q.kind == Kind::Bubble), "keine Blasen");
    step(&mut p, &mut screen, &mut t, 1000.0);
    assert!(p.particles.iter().any(|q| q.kind == Kind::Cloud), "keine Wolke");
    assert!(p.smoke.stoned_until > t);
    step(&mut p, &mut screen, &mut t, 7500.0);
    assert!(p.smoke.munchies_until > t, "kein Heißhunger");
    // Energy-Dose: danach kurz hyper mit Funken
    p.items.buddy = Some("ENERGYCAN");
    p.action = None;
    assert!(p.use_buddy(t));
    step(&mut p, &mut screen, &mut t, 2000.0);
    assert!(p.particles.iter().any(|q| q.kind == Kind::Spark), "keine Funken");
    // Snus unter die Lippe
    p.items.buddy = Some("SNUSCAN");
    p.action = None;
    step(&mut p, &mut screen, &mut t, 1500.0);
    assert!(p.use_buddy(t));
    step(&mut p, &mut screen, &mut t, 1000.0);
    assert!(p.smoke.snus_until > t);
    // von selbst: irgendwann benutzt er den Begleiter
    p.items.buddy = Some("SHISHA");
    p.smoke.by_itself = true;
    p.smoke.rate = 2.2;
    p.action = None;
    let mut used = false;
    for _ in 0..60 {
        step(&mut p, &mut screen, &mut t, 1000.0);
        used |= p.action == Some("shisha");
    }
    assert!(used, "Shisha nie von selbst benutzt");
}

#[test]
fn fokus_trinken_pause_wecker() {
    use buddy_core::pet::{FocusEvent, Phase};
    let mut p = pet("claude:original", Lively::Normal);
    let mut screen = Screen::new(1.0, 1.5);
    let mut t = 2000.0;
    let step = |p: &mut Pet, screen: &mut Screen, t: &mut f64, ms: f64, typing: bool| {
        let end = *t + ms;
        while *t < end {
            if typing && (*t as i64 / 33) % 6 == 0 {
                p.on_key(*t, 1);
            }
            p.update(1.0 / 30.0, *t);
            screen.follow(p);
            screen.render(p, *t);
            *t += 1000.0 / 30.0;
        }
    };
    let click = |p: &mut Pet, t: f64| {
        let (gx, gy) = (p.x + p.dw / 2.0, p.y + p.dh / 2.0);
        assert!(p.pointer_down(gx, gy, t, 1));
        p.pointer_up(t + 50.0);
    };
    step(&mut p, &mut screen, &mut t, 3000.0, false);
    // Fokus: Arbeitsphase hält still, Ring wird gezeichnet
    p.on_focus(Some((Phase::Work, t + 25.0 * 60000.0, 1)), FocusEvent::Start, t);
    step(&mut p, &mut screen, &mut t, 500.0, false);
    assert!(p.focus_work());
    let (left, work) = p.focus_ring(t).unwrap();
    assert!(work && left > 0.99);
    p.on_focus(Some((Phase::Break, t + 5.0 * 60000.0, 1)), FocusEvent::Done, t);
    step(&mut p, &mut screen, &mut t, 500.0, false);
    assert!(!p.focus_work());
    p.on_focus(None, FocusEvent::Stop, t);
    assert!(p.focus_ring(t).is_none());
    // Wecker: klingelt und hüpft, Klick macht ihn aus
    p.ring(t);
    step(&mut p, &mut screen, &mut t, 2000.0, false);
    assert_eq!(p.action, Some("alarm"));
    assert!(p.when.ringing);
    while !p.on_ground {
        step(&mut p, &mut screen, &mut t, 33.0, false);
    }
    click(&mut p, t);
    assert!(!p.when.ringing);
    assert_ne!(p.action, Some("alarm"));
    // Pause: nach einer Stunde Tippen am Stück erscheint das Schild, Klick nimmt es weg
    step(&mut p, &mut screen, &mut t, 1000.0, true);
    p.day.work_start = t - 61.0 * 60000.0;
    p.day.work_next_at = t;
    step(&mut p, &mut screen, &mut t, 500.0, true);
    assert!(p.when.pause_until > t, "kein Pausen-Schild");
    let label = screen.label(&p, t).unwrap();
    assert!(label.sign && label.text == "Pause?");
    step(&mut p, &mut screen, &mut t, 1500.0, false);
    while !p.on_ground || p.dragging {
        step(&mut p, &mut screen, &mut t, 33.0, false);
    }
    click(&mut p, t);
    assert!(p.when.pause_until <= t);
    // Trinken: beim Arbeiten nach spätestens 100 Minuten ein Glas Wasser
    p.when.pauses = false;
    let mut drank = false;
    // nur rechnen, nicht zeichnen: jede Sekunde eine Taste und ein Schritt
    for _ in 0..(110 * 60) {
        p.on_key(t, 1);
        p.update(1.0 / 30.0, t);
        t += 1000.0;
        if p.action == Some("water") {
            drank = true;
            break;
        }
    }
    assert!(drank, "kein Glas Wasser");
}

#[test]
fn feiertage_wetter_schnee() {
    use buddy_core::kalender::{Date, Extras};
    use buddy_core::pet::Kind;
    let mut p = pet("claude:original", Lively::Ruhig);
    let mut screen = Screen::new(1.0, 1.0);
    p.hour = 12.0;
    // Heiligabend: Weihnachtsmütze, Lichterkette
    p.saison.date = Date { year: 2026, month: 12, day: 24, hour: 12.0 };
    let (s, _) = p.scene(1000.0);
    assert_eq!(s.items.hat, Some("SANTA"));
    assert!(s.season.lights && !s.season.lantern);
    // eigenes Zubehör geht vor
    p.items.hat = Some("CROWN");
    assert_eq!(p.scene(1000.0).0.items.hat, Some("CROWN"));
    p.items.hat = None;
    // abends Laterne und Schlafmütze
    p.hour = 22.5;
    p.saison.date = Date { year: 2026, month: 6, day: 10, hour: 22.5 };
    let (s, _) = p.scene(1000.0);
    assert_eq!(s.items.hat, Some("NIGHTCAP"));
    assert!(s.season.lantern && !s.season.martin && s.season.night > 0.9);
    // Ostern: Hasenohren und Ei; im Frühling sonst Blumenkranz
    p.hour = 12.0;
    p.saison.date = Date { year: 2026, month: 4, day: 5, hour: 12.0 };
    let (s, _) = p.scene(1000.0);
    assert!(s.items.hat == Some("EARS") && s.season.egg);
    p.saison.date = Date { year: 2026, month: 5, day: 2, hour: 12.0 };
    assert_eq!(p.scene(1000.0).0.items.hat, Some("WREATH"));
    // ausgeschaltet: nichts
    p.saison.extras = Extras { saison: false, weihnachten: false, ..Extras::default() };
    p.saison.date = Date { year: 2026, month: 12, day: 24, hour: 12.0 };
    let (s, _) = p.scene(1000.0);
    assert!(s.items.hat.is_none() && !s.season.lights);
    // Vorschau: nacheinander Mütze … Sonne
    p.start_preview(2000.0);
    assert_eq!(p.scene(2500.0).0.items.hat, Some("SANTA"));
    assert!(p.scene(2000.0 + 11.0 * 3000.0 + 10.0).0.season.umbrella);
    assert!(p.scene(2000.0 + 12.0 * 3000.0 + 10.0).0.season.glasses);
    p.saison.preview_until = 0.0;

    // Regen mit Wetter-Ort: Schirm, Tropfen fallen (im Sommer, sonst schneit es)
    p.saison.date = Date { year: 2026, month: 6, day: 10, hour: 12.0 };
    p.saison.extras.wetter = true;
    p.saison.weather = buddy_core::wetter::parse_weather(
        r#"{"current":{"temperature_2m":8,"weather_code":63,"is_day":1,"rain":0.6,"snowfall":0,"cloud_cover":100}}"#,
    );
    let mut t = 10000.0;
    for _ in 0..120 {
        p.update(1.0 / 30.0, t);
        t += 1000.0 / 30.0;
    }
    assert!(p.scene(t).0.season.umbrella);
    assert!(p.particles.iter().any(|q| q.kind == Kind::Rain));
    screen.follow(&p);
    screen.render(&mut p, t);

    // Schnee im Winter: liegt, Haube, Schneemann wird gebaut und schmilzt
    p.saison.weather = None;
    p.saison.extras = Extras::default();
    p.saison.date = Date { year: 2026, month: 12, day: 24, hour: 12.0 };
    assert!(p.snow_falls(t), "24.12.2026 ist ein Schneetag");
    for _ in 0..(200 * 10) {
        p.update(0.1, t);
        t += 100.0;
    }
    assert!(p.saison.snow.depth > 0.99 && p.scene(t).0.season.snowcap);
    assert!(p.saison.snow.man >= 1.0, "kein Schneemann: {:?}", p.saison.snow);
    screen.follow(&p);
    screen.render(&mut p, t);
    p.saison.date.day = 25;
    for _ in 0..(1500 * 2) {
        p.update(0.5, t);
        t += 500.0;
    }
    assert_eq!(p.saison.snow.depth, 0.0);
    assert!(p.saison.snow.man < 1.0);

    // Silvester um Mitternacht: Feuerwerk, Wunderkerze vorher
    p.saison.date = Date { year: 2026, month: 12, day: 31, hour: 23.97 };
    p.hour = 23.97;
    p.particles.clear();
    for _ in 0..100 {
        // (wach und ohne andere Aktion, sonst ruht die Wunderkerze)
        p.state = State::Idle;
        p.action = None;
        p.update(1.0 / 30.0, t);
        t += 1000.0 / 30.0;
    }
    assert!(p.particles.iter().filter(|q| q.kind == Kind::Ember).count() > 10);
    // Halloween-Abend: Fledermaus
    p.saison.date = Date { year: 2026, month: 10, day: 31, hour: 20.0 };
    p.hour = 20.0;
    p.particles.clear();
    for _ in 0..(60 * 30) {
        p.update(1.0 / 30.0, t);
        t += 1000.0 / 30.0;
        if p.particles.iter().any(|q| q.kind == Kind::Bat) {
            break;
        }
    }
    assert!(p.particles.iter().any(|q| q.kind == Kind::Bat));
    // Wetter-Schild malen
    p.saison.extras.wetter = true;
    p.saison.weather = buddy_core::wetter::parse_weather(r#"{"current":{"temperature_2m":-3,"weather_code":0,"is_day":0,"cloud_cover":0}}"#);
    screen.follow(&p);
    screen.render(&mut p, t);
}

#[test]
fn ball_korb_anschleichen_fangen() {
    let mut p = pet("claude:original", Lively::Ruhig);
    let mut t = 1000.0;
    let step = |p: &mut Pet, t: &mut f64, secs: f64| {
        let n = (secs * 30.0) as usize;
        for _ in 0..n {
            p.update(1.0 / 30.0, *t);
            *t += 1000.0 / 30.0;
        }
    };
    // Ball holen: Fenster soll breit werden, Ball fällt auf den Boden
    p.toggle_ball(t);
    assert!(p.ball_on() && p.spiel.want_wide.take() == Some(true));
    let mut wide = Screen::new_wide(1.0, 1.0, p.area_w);
    step(&mut p, &mut t, 3.0);
    let floor = p.ball_floor();
    assert!((p.spiel.ball.y - floor).abs() < 1.0, "Ball liegt nicht am Boden");
    // Klick auf den Ball: fliegt hoch, zählt als Ballkontakt
    let (bx, by) = (p.spiel.ball.x, p.spiel.ball.y);
    assert!(p.pointer_down(bx, by, t, 1));
    p.pointer_up(t + 50.0);
    assert!(p.spiel.ball.vy < -500.0);
    assert!(p.care.want_stat.contains(&"ball"));
    // die Figur jagt den Ball (rennt hin) und spielt ihn
    step(&mut p, &mut t, 20.0);
    wide.follow(&p);
    wide.render(&mut p, t);
    // Ball festhalten und werfen
    let (bx, by) = (p.spiel.ball.x, p.spiel.ball.y);
    p.pointer_down(bx, by, t, 1);
    assert!(p.holding());
    for i in 1..=5 {
        p.pointer_move(bx - 30.0 * i as f64, by - 25.0 * i as f64, t + 16.0 * i as f64, 1);
    }
    p.pointer_up(t + 90.0);
    assert!(p.spiel.ball.vx < -500.0 && p.spiel.ball.vy < -500.0, "Wurf: {} {}", p.spiel.ball.vx, p.spiel.ball.vy);
    // Korbwerfen: Spielstand zählt Treffer (Ball von oben durch den Ring fallen lassen)
    p.start_hoop(t);
    assert!(p.spiel.hoop.on);
    let h = p.hoop_pos();
    p.spiel.ball.held = false;
    p.spiel.ball.carried = false;
    p.spiel.ball.x = h.x;
    p.spiel.ball.y = h.y - 30.0;
    p.spiel.ball.vx = 0.0;
    p.spiel.ball.vy = 50.0;
    step(&mut p, &mut t, 0.5);
    assert_eq!(p.spiel.hoop.you + p.spiel.hoop.pet, 1, "kein Korb");
    let labels = wide.labels(&p, t);
    assert!(labels.iter().any(|l| l.score && l.text.starts_with("Du ")));
    wide.follow(&p);
    wide.render(&mut p, t);
    // keiner spielt mehr: Ball verschwindet von selbst
    p.spiel.hoop.on = false;
    // (trägt sie ihn gerade nach Hause, erst danach)
    step(&mut p, &mut t, 65.0);
    for _ in 0..60 {
        if !p.ball_on() {
            break;
        }
        step(&mut p, &mut t, 1.0);
    }
    assert!(!p.ball_on() && p.spiel.want_wide == Some(false));

    // Anschleichen: Zeiger ruht neben der Figur am Boden
    let mut p = pet("claude:original", Lively::Ruhig);
    let mut t = 30000.0;
    let (cx, cy) = (p.x - 250.0, p.y + p.dh * 0.5);
    p.pointer_move(cx, cy, t, 1);
    let x0 = p.x;
    let mut jumped = false;
    for _ in 0..(60 * 30) {
        p.update(1.0 / 30.0, t);
        t += 1000.0 / 30.0;
        if !p.on_ground {
            jumped = true;
            break;
        }
    }
    assert!(jumped && p.x < x0 - 100.0, "nicht angeschlichen: {} → {}", x0, p.x);

    // Fangen: rennt dem bewegten Zeiger hinterher
    let mut p = pet("claude:original", Lively::Ruhig);
    p.spiel.catch_on = true;
    let mut t = 5000.0;
    let x0 = p.x;
    // (winkt beim Aufwachen erst kurz)
    for i in 0..150 {
        p.pointer_move(x0 - 400.0 + (i % 2) as f64 * 3.0, p.y + 10.0, t, 1);
        p.update(1.0 / 30.0, t);
        t += 1000.0 / 30.0;
    }
    assert!(p.x < x0 - 150.0, "rennt nicht: {} → {}", x0, p.x);
}

struct Fake(Vec<Platform>);
impl Desk for Fake {
    fn edge_near(&self, x: f64, y: f64, w: f64, h: f64) -> Option<(u64, Rect, Side)> {
        let feet = y + h;
        self.0
            .iter()
            .find(|p| (feet - p.rect.top).abs() < 40.0 && x + w / 2.0 > p.rect.left && x + w / 2.0 < p.rect.left + p.rect.width)
            .map(|p| (p.id, p.rect, Side::Top))
    }
    fn foreground(&self) -> Option<(u64, Rect)> {
        self.0.first().map(|p| (p.id, p.rect))
    }
    fn platforms(&self) -> Vec<Platform> {
        self.0.clone()
    }
}
fn window(id: u64, left: f64, top: f64, width: f64, height: f64) -> Platform {
    Platform { id, rect: Rect { left, top, width, height }, segs: vec![(left, left + width)] }
}

#[test]
fn fenster_sitzen_parkour_klettern() {
    let mut p = pet("claude:original", Lively::Lebhaft);
    let mut t = 1000.0;
    let step = |p: &mut Pet, t: &mut f64, secs: f64| {
        let n = (secs * 30.0) as usize;
        for _ in 0..n {
            if (*t as i64 / 1000) % 120 == 0 {
                p.on_key(*t, 1);
            } // jemand arbeitet am Rechner
            p.update(1.0 / 30.0, *t);
            *t += 1000.0 / 30.0;
        }
    };
    let a = window(1, 300.0, 500.0, 700.0, 400.0);
    let b = window(2, 1100.0, 300.0, 600.0, 500.0);
    p.win.desk = Some(Box::new(Fake(vec![a.clone(), b.clone()])));
    p.win.sit_on_windows = true;
    // auf die Oberkante von Fenster 1 ziehen und loslassen: bleibt dort sitzen
    let (gx, gy) = (p.x + p.dw / 2.0, p.y + p.dh / 2.0);
    assert!(p.pointer_down(gx, gy, t, 1));
    let (tx, ty) = (600.0, 500.0 - p.dh / 2.0);
    for i in 1..=10 {
        let k = i as f64 / 10.0;
        p.pointer_move(gx + (tx - gx) * k, gy + (ty - gy) * k, t + i as f64 * 200.0, 1);
    }
    t += 2400.0;
    step(&mut p, &mut t, 0.3);
    assert_eq!(p.win.edge_under, Some(Side::Top), "Kante beim Ziehen nicht erkannt");
    p.pointer_up(t);
    assert!(p.perched() && p.on_ground, "sitzt nicht auf dem Fenster");
    assert!((p.y + p.dh - 500.0).abs() < 0.5);
    step(&mut p, &mut t, 2.0);
    assert!((p.y + p.dh - 500.0).abs() < 0.5, "fällt vom Fenster");
    assert!(!p.hanging());
    // Fenster wird verschoben: fährt mit
    let x0 = p.x;
    p.on_window(Some(Rect { left: 340.0, top: 520.0, width: 700.0, height: 400.0 }), t);
    assert!((p.x - x0 - 40.0).abs() < 0.01 && (p.y + p.dh - 520.0).abs() < 0.5);
    // geschüttelt: purzelt runter
    for i in 0..6 {
        let left = if i % 2 == 0 { 300.0 } else { 360.0 };
        p.on_window(Some(Rect { left, top: 520.0, width: 700.0, height: 400.0 }), t + i as f64 * 50.0);
    }
    assert!(!p.perched() && !p.on_ground, "nicht runtergefallen");
    step(&mut p, &mut t, 3.0);
    assert!(p.on_ground);
    // seitlich ans Fenster gehängt: hält sich fest, kein Schatten, Bild „reach“
    p.state = State::Idle;
    p.action = None;
    p.x = 1700.0;
    p.y = 400.0;
    p.win.perch = Some(buddy_core::pet::Perch { id: 2, rect: b.rect, side: Side::Right, dy: 100.0, sit: false, climbing: false });
    p.on_ground = true;
    step(&mut p, &mut t, 1.0);
    assert!(p.hanging() && p.current_frame(t) == "reach");
    assert!((p.y - 400.0).abs() < 0.5);
    // Fenster geschlossen: springt ab
    p.on_window(None, t);
    assert!(!p.perched() && !p.on_ground);
    step(&mut p, &mut t, 6.0);
    assert!(p.on_ground);
    // Parkour: klettert/springt irgendwann von selbst auf ein Fenster und läuft dort herum
    p.win.parkour_on = true;
    let mut up = false;
    let mut climbed = false;
    for _ in 0..(40 * 60) {
        step(&mut p, &mut t, 1.0);
        climbed |= p.win.perch.is_some_and(|q| q.climbing);
        if p.perched() && !p.hanging() && p.on_ground {
            up = true;
            break;
        }
    }
    assert!(up, "kein Parkour");
    let _ = climbed;
    let id = p.win.perch.unwrap().id;
    let top = if id == 1 { 500.0 } else { 300.0 };
    assert!((p.y + p.dh - top).abs() < 0.5 || p.win.perch.unwrap().sit);
    // auf dem Fenster: sitzt, läuft oder springt weiter; bleibt aber auf Fenstern, bis es wieder heimgeht
    let mut moved_on = false;
    for _ in 0..(6 * 60) {
        step(&mut p, &mut t, 1.0);
        if p.win.perch.is_some_and(|q| q.id != id) {
            moved_on = true;
        }
        if !p.perched() && p.on_ground {
            break;
        }
    }
    assert!(moved_on || !p.perched(), "Parkour bleibt stehen");
    // Aktives Fenster: springt drauf
    p.win.parkour_on = false;
    p.win.window_jumps = true;
    p.hour = 16.0; // nachmittags: kein Mittagsschlaf
    let (cx, cy) = (p.x + p.dw / 2.0, p.y + p.dh / 2.0);
    p.pointer_down(cx, cy, t, 1); // kurz beachtet: nicht traurig
    p.pointer_up(t + 50.0);
    for _ in 0..(25 * 60) {
        if p.perched() {
            break;
        }
        step(&mut p, &mut t, 1.0);
    }
    assert!(p.perched(), "springt nie aufs aktive Fenster");
}

#[test]
fn ausflug_auf_den_nachbar_bildschirm() {
    let mut p = pet("claude:original", Lively::Ruhig);
    let mut t = 1000.0;
    let step = |p: &mut Pet, t: &mut f64, secs: f64| {
        let n = (secs * 30.0) as usize;
        for _ in 0..n {
            if (*t as i64 / 1000) % 120 == 0 {
                p.on_key(*t, 1);
            }
            p.update(1.0 / 30.0, *t);
            *t += 1000.0 / 30.0;
        }
    };
    p.hour = 16.0;
    let home = p.home_x;
    p.trip.neighbors = vec![1];
    p.trip.next_at = t + 1000.0;
    for _ in 0..600 {
        step(&mut p, &mut t, 1.0);
        if p.trip.want_visit.is_some() {
            break;
        }
    }
    assert_eq!(p.trip.want_visit, Some(1), "läuft nicht hinüber");
    assert!(p.x > p.area_w, "nicht ganz draußen: {} {}", p.x, t);
    // drüben: anderer Bildschirm, kommt von links herein
    p.set_area(1280.0, 1000.0);
    p.enter_from(-1, true, t);
    assert!(p.x < 0.0);
    step(&mut p, &mut t, 30.0);
    assert!(p.x > 100.0 && p.x < 1280.0 * 0.5, "nicht hereingelaufen: {}", p.x);
    assert!(p.save_home.is_none_or(|h| h.0 == home), "drüben ist nicht zu Hause");
    // Zeit um: läuft links wieder hinaus und nach Hause
    p.trip.until = t;
    for _ in 0..300 {
        step(&mut p, &mut t, 1.0);
        if p.trip.want_visit.is_some() {
            break;
        }
    }
    assert_eq!(p.trip.want_visit, Some(0));
    assert!(p.x < 0.0);
    p.set_area(1920.0, 1040.0);
    p.enter_from(1, false, t);
    step(&mut p, &mut t, 30.0);
    assert!((p.x - home).abs() < 1.0, "nicht heimgekommen: {} statt {home}", p.x);
    assert!(!p.trip.visiting);
}

#[test]
fn zwei_figuren_spielen_zusammen() {
    use buddy_core::pet::{DuoKind, DuoPlan};
    let mut a = pet("claude:original", Lively::Ruhig);
    let mut b = pet("claude:original", Lively::Ruhig);
    b.x = (b.x - b.dw - 60.0).max(0.0);
    b.home_x = b.x;
    for (p, second) in [(&mut a, false), (&mut b, true)] {
        p.friends.two_pets = true;
        p.friends.second = second;
        p.friends.play_together = true;
        p.hour = 16.0;
    }
    let mut t = 1000.0;
    // beide laufen nebeneinander her: Zustand austauschen, nach ein paar Minuten plant a ein Spiel
    let run = |a: &mut Pet, b: &mut Pet, t: &mut f64, secs: f64| {
        let mut plans = Vec::new();
        for i in 0..(secs * 30.0) as usize {
            if (*t as i64 / 1000) % 120 == 0 {
                a.on_key(*t, 1);
                b.on_key(*t, 1);
            }
            a.update(1.0 / 30.0, *t);
            b.update(1.0 / 30.0, *t);
            if i % 8 == 0 {
                let (sa, sb) = (a.friend_state(*t), b.friend_state(*t));
                a.on_friend(sb, *t);
                b.on_friend(sa, *t);
            }
            if let Some(plan) = a.friends.want_duo.take() {
                b.play_duo(plan, false, *t);
                plans.push(plan.kind);
            }
            assert!(b.friends.want_duo.is_none(), "die zweite Figur plant nicht");
            *t += 1000.0 / 30.0;
        }
        plans
    };
    let mut plans = Vec::new();
    for _ in 0..40 {
        plans.extend(run(&mut a, &mut b, &mut t, 60.0));
        if plans.len() >= 2 {
            break;
        }
    }
    assert!(!plans.is_empty(), "kein gemeinsames Spiel");
    // High-Five direkt: beide laufen zum Treffpunkt, jubeln, Herz
    for p in [&mut a, &mut b] {
        p.state = State::Idle;
        p.action = None;
        p.walk_to = None;
    }
    run(&mut a, &mut b, &mut t, 15.0);
    let meet = (a.x + b.x) / 2.0 + a.dw / 2.0;
    let plan = DuoPlan { kind: DuoKind::HighFive, id: 999, ax: a.x, bx: b.x, meet, winner_a: true };
    for p in [&mut a, &mut b] {
        p.state = State::Idle;
        p.action = None;
        p.walk_to = None;
    }
    a.play_duo(plan, true, t);
    b.play_duo(plan, false, t);
    assert!(a.walk_to.is_some() && b.walk_to.is_some(), "laufen nicht los");
    let mut cheered = false;
    for _ in 0..(5 * 30) {
        a.update(1.0 / 30.0, t);
        b.update(1.0 / 30.0, t);
        cheered |= a.action == Some("cheer") && b.action == Some("cheer");
        t += 1000.0 / 30.0;
    }
    assert!(cheered, "kein High-Five");
    assert!((a.x - b.x).abs() < a.dw * 1.3, "nicht beieinander: {} {}", a.x, b.x);
    // die andere winkt: zurückwinken
    let mut s = b.friend_state(t);
    s.action = None;
    a.on_friend(s, t);
    a.state = State::Idle;
    a.action = None;
    s.action = Some("wave");
    a.on_friend(s, t + 100.0);
    let mut waved = false;
    for _ in 0..60 {
        t += 1000.0 / 30.0;
        a.update(1.0 / 30.0, t);
        waved |= matches!(a.action, Some("wave") | Some("hop"));
    }
    assert!(waved, "winkt nicht zurück");
}

#[test]
fn claude_code_wiedersehen_aufraeumen_flora_mikrofon() {
    use buddy_core::pet::{Claude, Trait};
    let mut p = pet("claude:original", Lively::Normal);
    p.hour = 16.0;
    let mut t = 1000.0;
    let step = |p: &mut Pet, t: &mut f64, secs: f64| {
        for _ in 0..(secs * 30.0) as usize {
            p.update(1.0 / 30.0, *t);
            *t += 1000.0 / 30.0;
        }
    };
    step(&mut p, &mut t, 3.0);
    // Claude arbeitet: tippt zwischendurch mit und bleibt wach
    p.on_claude(Claude::Working, t);
    let mut typed = false;
    for _ in 0..(20 * 30) {
        p.update(1.0 / 30.0, t);
        t += 1000.0 / 30.0;
        typed |= p.is_typing(t);
    }
    assert!(typed, "tippt nicht mit");
    // fertig nach langer Arbeit: jubelt
    p.claude_done(6.0 * 60000.0, t);
    assert_eq!(p.action, Some("cheer"));
    assert!(p.label_now(t + 100.0).is_none(), "freut sich ohne Text");
    assert!(!p.is_typing(t + 2000.0));
    step(&mut p, &mut t, 4.0);
    // Claude wartet: winkt (höchstens dreimal)
    p.on_claude(Claude::Question, t);
    step(&mut p, &mut t, 1.0);
    assert!(matches!(p.action, Some("wave") | Some("hop")), "meldet sich nicht: {:?}", p.action);
    p.on_claude(Claude::Idle, t);
    step(&mut p, &mut t, 4.0);

    // Wiedersehen nach 5 Stunden: läuft zur Mitte, jubelt, Herzregen
    let x0 = p.x;
    p.on_welcome(5.0 * 3600.0 * 1000.0, t);
    assert!(p.walk_to.is_some(), "läuft nicht entgegen");
    let mut cheered = false;
    for _ in 0..(10 * 30) {
        p.update(1.0 / 30.0, t);
        t += 1000.0 / 30.0;
        cheered |= p.action == Some("cheer");
    }
    assert!(cheered && p.x < x0, "keine Wiedersehensfreude: {cheered} {} {x0} {:?}", p.x, p.action);
    step(&mut p, &mut t, 40.0);

    // Desktop voll: fegt, dann vorwurfsvoller Blick
    p.state = State::Idle;
    p.action = None;
    p.walk_to = None;
    p.on_messy(42, t);
    assert_eq!(p.action, Some("sweep"));
    let mut screen = Screen::new(1.0, 1.0);
    screen.follow(&p);
    screen.render(&mut p, t + 500.0);
    let mut glare = false;
    for _ in 0..(5 * 30) {
        p.update(1.0 / 30.0, t);
        t += 1000.0 / 30.0;
        glare |= p.action == Some("glare");
    }
    assert!(glare, "guckt nicht vorwurfsvoll");
    step(&mut p, &mut t, 3.0);

    // Download fertig: Hüpfer; neue Datei auf dem Desktop: guckt
    p.download_done(t);
    assert!(!p.on_ground);
    step(&mut p, &mut t, 2.0);
    p.desktop_file(t);
    step(&mut p, &mut t, 2.0);

    // DesktopFlora: viel Schnee auf dem Kopf → abschütteln
    p.state = State::Idle;
    p.action = None;
    p.on_flora("snow", 8.0, 0.0, t);
    assert_eq!(p.action, Some("shake"));
    assert!(p.env.surface_hold_until > t);
    step(&mut p, &mut t, 2.0);

    // Mikrofon: Mund geht mit
    p.state = State::Idle;
    p.action = None;
    p.env.mic_on = true;
    p.set_mic_level(0.1);
    assert_eq!(p.mic_mouth(t), 2);
    assert_eq!(p.current_frame(t), "talk");
    for _ in 0..40 {
        p.set_mic_level(0.0);
    }
    assert_eq!(p.mic_mouth(t), 0);

    // Persönlichkeit: sehr verspielt → öfter verspielte Bewegungen
    p.env.trait_ = Trait { spiel: 1.0, kuschel: 0.0, fleiss: 0.0, strength: 1.0, top: Some("spiel") };
    p.env.mic_on = false;
    let mut playful = 0;
    for _ in 0..(10 * 60) {
        p.on_key(t - 100_000.0, 1); // (wach halten, ohne mitzutippen)
        p.update(1.0 / 30.0, t);
        t += 1000.0 / 30.0;
        if matches!(p.action, Some("hop") | Some("bounce") | Some("spin") | Some("dance") | Some("roll") | Some("moonwalk") | Some("breakdance")) {
            playful += 1;
        }
    }
    assert!(playful > 0, "keine verspielten Bewegungen");
}

#[test]
fn schere_stein_papier_und_flora_schirm() {
    use buddy_core::pet::rps_result;
    assert_eq!(rps_result(0, 2), 1, "Schere schlägt Papier");
    assert_eq!(rps_result(1, 0), 1, "Stein schlägt Schere");
    assert_eq!(rps_result(2, 1), 1, "Papier schlägt Stein");
    assert_eq!(rps_result(2, 0), -1);
    assert_eq!(rps_result(1, 1), 0);
    let mut p = pet("claude:original", Lively::Normal);
    p.hour = 16.0;
    let mut t = 1000.0;
    let mut screen = Screen::new_wide(1.0, 1.0, p.area_w);
    p.update(1.0 / 30.0, t);
    // Figur gewinnt: erst wippt die Faust, dann jubelt sie
    p.play_rps(0, 1, t);
    assert_eq!(p.action, Some("rps"));
    assert!(screen.labels(&p, t + 100.0).iter().any(|l| l.ink && l.text == "Schnick"));
    screen.follow(&p);
    screen.render(&mut p, t);
    let mut cheered = false;
    for _ in 0..(5 * 30) {
        p.update(1.0 / 30.0, t);
        t += 1000.0 / 30.0;
        cheered |= p.action == Some("cheer");
        if p.spiel.rps.as_ref().is_some_and(|r| t - r.start > 1500.0 && t - r.start < 1600.0) {
            let labels = screen.labels(&p, t);
            assert!(labels.iter().any(|l| l.ink && l.text == "Ich gewinne!") && labels.iter().any(|l| l.text == "vs"));
        }
    }
    assert!(cheered, "jubelt nicht beim Gewinnen");
    assert!(p.spiel.rps.is_none(), "Blase bleibt stehen");
    // DesktopFlora meldet Regen: Schirm
    p.on_flora("rain", 0.0, 0.0, t);
    let (scene, _) = p.scene(t);
    assert!(scene.season.umbrella, "kein Schirm bei Flora-Regen");
}

#[test]
fn wetter_spiel() {
    let mut p = pet("claude:original", Lively::Normal);
    let mut screen = Screen::new_wide(1.0, 1.5, p.area_w);
    let mut t = 2000.0;
    let step = |p: &mut Pet, screen: &mut Screen, t: &mut f64, ms: f64| {
        let end = *t + ms;
        while *t < end {
            p.update(1.0 / 30.0, *t);
            screen.follow(p);
            screen.render(p, *t);
            *t += 1000.0 / 30.0;
        }
    };
    step(&mut p, &mut screen, &mut t, 500.0);
    p.toggle_wetter(t);
    assert!(p.wetter_on());
    assert_eq!(p.spiel.want_wide.take(), Some(true));
    let home = p.x;
    // Regler „Regen“ auf etwa 80 % ziehen
    let l = p.wetter_layout();
    let (a, b, y) = l.tracks[1];
    assert!(p.over_wetter(a, y));
    assert!(p.pointer_down(a, y, t, 0));
    assert!(p.holding());
    p.pointer_move(a + (b - a) * 0.8, y, t, 0);
    p.pointer_up(t);
    assert!(!p.holding());
    let rain = p.spiel.wetter.as_ref().unwrap().level[1];
    assert!((rain - 0.8).abs() < 0.02, "Regen {rain}");
    step(&mut p, &mut screen, &mut t, 3000.0);
    let (scene, _) = p.scene(t);
    assert!(scene.season.umbrella, "kein Schirm bei Regen");
    // alle Regentropfen bleiben im Feld
    let (x0, _, x1, _) = p.wetter_layout().field;
    assert!(p.particles.iter().any(|q| q.kind == buddy_core::pet::Kind::Rain));
    assert!(p.particles.iter().filter(|q| q.kind == buddy_core::pet::Kind::Rain).all(|q| q.x >= x0 - 1.0 && q.x <= x1 + 1.0));
    // Schneesturm: Haube auf dem Kopf, Schnee am Boden, Figur friert und neigt sich
    p.spiel.wetter.as_mut().unwrap().level = [1.0, 0.0, 0.9, 0.0];
    step(&mut p, &mut screen, &mut t, 12000.0);
    let w = p.spiel.wetter.as_ref().unwrap();
    assert!(w.cap > 0.5 && w.pile > 0.3 && w.cold > 0.5, "Schnee {} {} {}", w.cap, w.pile, w.cold);
    assert!(p.scene(t).0.season.snowcap);
    assert!(p.wetter_lean(t) > 0.03);
    // die Figur bleibt im Feld stehen
    assert!((p.x - home).abs() < 1.0, "weggelaufen: {} → {}", home, p.x);
    // Beschriftung: Titel, vier Namen, vier Prozente
    assert_eq!(screen.labels(&p, t).iter().filter(|l| l.light).count(), 9);
    // Schließen-Knopf beendet das Spiel und räumt auf
    let (cx, cy, _) = p.wetter_layout().close;
    assert!(!p.pointer_down(cx, cy, t, 0));
    assert!(!p.wetter_on());
    assert_eq!(p.spiel.want_wide.take(), Some(false));
    step(&mut p, &mut screen, &mut t, 500.0);
    assert!(!p.scene(t).0.season.snowcap);
}
