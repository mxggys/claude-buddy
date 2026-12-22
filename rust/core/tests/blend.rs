//! Mischfarben (Tageszeit-Tönung, Gold-/Mitternacht-Glitzern, Dosen-Tropfen und Lasche) wie in Electron,
//! Pixel für Pixel mit kleiner Toleranz (Rundung beim Mischen).
use std::collections::HashMap;

use buddy_core::pet::{daylight_tint, night_amount};
use buddy_core::scene::{Scene, paint_figure};
use buddy_core::sprites::Figure;

fn b64(s: &str) -> Vec<u8> {
    let val = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        _ => 63,
    };
    let b: Vec<u8> = s.bytes().filter(|c| *c != b'=').collect();
    let mut out = Vec::with_capacity(b.len() * 3 / 4);
    for ch in b.chunks(4) {
        let n = ch.iter().enumerate().fold(0u32, |n, (i, c)| n | (val(*c) as u32) << (18 - 6 * i));
        for i in 0..ch.len() - 1 {
            out.push((n >> (16 - 8 * i)) as u8);
        }
    }
    out
}

fn b64_encode(data: &[u8]) -> String {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for ch in data.chunks(3) {
        let n = ch.iter().enumerate().fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= ch.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

fn leak(s: &str) -> &'static str {
    Box::leak(s.to_string().into_boxed_str())
}

#[test]
fn mischfarben_wie_in_electron() {
    let packed = include_bytes!("../../sprites/refs-blend.bin");
    let json = miniz_oxide::inflate::decompress_to_vec(packed).unwrap();
    let refs: HashMap<String, (usize, usize, String)> = serde_json::from_slice(&json).unwrap();
    let t0 = 100000.0;
    let mut wrong = Vec::new();
    let mut fresh = std::collections::BTreeMap::new();
    for (k, (w, h, data)) in &refs {
        let (key, name) = k.split_once('|').unwrap();
        let fig_plain = Figure::load(key).unwrap();
        let mut gold_fig: Option<Figure> = None;
        let fig = &fig_plain;
        let mut s = Scene { t: t0, ..Scene::plain("idle", false) };
        match name {
            "abend" => s.tint = daylight_tint(19.5),
            "nacht" => s.tint = daylight_tint(23.5),
            "morgen" => s.tint = daylight_tint(7.0),
            "tropfen" => {
                s.drops = vec![(6, 20.4), (15, 40.0)];
                s.tab = true;
            }
            g if g.starts_with("glitzer") => s.t = t0 + g[7..].parse::<f64>().unwrap(),
            "schweiss" => s.sweat = Some(0.5),
            n if n.starts_with("dosenturm:") => s.stack = n[10..].parse().unwrap(),
            n if n.starts_with("tippen:") || n == "app:chat:tippen" => {
                let parts: Vec<&str> = n.split(':').collect();
                let wing = parts.get(1) == Some(&"1");
                let pressed = parts.get(2).and_then(|k| k.split_once(',')).map(|(c, r)| (c.parse().unwrap(), r.parse().unwrap()));
                let frames = fig.flag_list("typingFrames");
                s.frame = frames.get(wing as usize).map(|f| leak(f)).unwrap_or("idle");
                s.look = (if fig.flag("front") { 0 } else { 1 }, 1);
                s.typing = Some((wing, if n.starts_with("app") { None } else { pressed }));
                if n.starts_with("app") {
                    s.app = Some("chat");
                }
            }
            n if n.starts_with("app:") => s.app = Some(leak(&n[4..])),
            n if n.starts_with("rauch:") => {
                let parts: Vec<&str> = n.split(':').collect();
                s.items.mouth = Some(leak(parts[1]));
                s.mouth_use = parts[2].parse().unwrap();
                s.grin = parts[1] == "GRILLZ";
            }
            n if n.starts_with("anzuenden:") => {
                let parts: Vec<&str> = n.split(':').collect();
                s.items.mouth = Some("CIGARETTE");
                s.action = Some("relight");
                s.since = parts[1].parse().unwrap();
                s.frame = leak(parts[2]);
            }
            n if n.starts_with("beg:") => {
                let parts: Vec<&str> = n.split(':').collect();
                s.items.buddy = Some(leak(parts[1]));
                s.action = Some(leak(parts[2]));
                s.since = parts[3].parse().unwrap();
                s.frame = leak(parts[4]);
            }
            n if n.starts_with("akt:") => {
                let parts: Vec<&str> = n.split(':').collect();
                s.action = Some(leak(parts[1]));
                s.since = parts[2].parse().unwrap();
                s.frame = leak(parts[3]);
            }
            "snus" => {
                s.items.buddy = Some("SNUSCAN");
                s.snus = true;
            }
            "zippo" => {
                s.items.buddy = Some("ZIPPO");
                s.zippo_open = true;
            }
            "hunger" => s.munchies = true,
            "goldumriss" => s.items.effect = Some("GOLDOUTLINE"),
            "gold:CROWN" => {
                gold_fig = Some(Figure::load(key).unwrap());
                buddy_core::scene::apply_gold(gold_fig.as_mut().unwrap(), &["CROWN".to_string(), "DRINK".to_string()]);
                s.items.hat = Some("CROWN");
                s.items.hand = Some("DRINK");
            }
            n if n.starts_with("zub:") => {
                let parts: Vec<&str> = n.split(':').collect();
                let item = Some(leak(parts[2]));
                match parts[1] {
                    "kopf" => s.items.hat = item,
                    "hals" => s.items.hals = item,
                    "hand" => s.items.hand = item,
                    "mund" => s.items.mouth = item,
                    _ => s.items.buddy = item,
                }
                let ms: f64 = parts[3].parse().unwrap();
                s.t = t0 + ms;
                if parts[2] == "ASHTRAY" && parts.len() == 4 {
                    s.items.butts = 3;
                }
                if parts[2] == "CIGARETTE" && ms > 0.0 {
                    s.items.cig_left = 4.0;
                }
                match parts.get(4) {
                    Some(&"schlaf") => {
                        s.sleep = true;
                        s.frame = if (s.t / 1300.0).floor() as i64 % 2 == 1 { "sleep2" } else { "sleep" };
                    }
                    Some(&"happy") => s.frame = "happy",
                    _ => {}
                }
            }
            n if n.starts_with("saison:") => match &n[7..] {
                "santa" => s.items.hat = Some("SANTA"),
                "party" => s.items.hat = Some("PARTY"),
                "halloween" => s.items.hat = Some("PUMPKIN"),
                "easter" => {
                    s.items.hat = Some("EARS");
                    s.season.egg = true;
                }
                "lights" => s.season.lights = true,
                "sparkler" => s.season.sparkler = true,
                "summer" => s.season.sunflower = true,
                "martin" => {
                    s.season.lantern = true;
                    s.season.martin = true;
                }
                "rain" => s.season.umbrella = true,
                "sun" => s.season.glasses = true,
                _ => {}
            },
            n if n.starts_with("zeit:") => {
                let parts: Vec<&str> = n.split(':').collect();
                let hour: f64 = parts[1].parse().unwrap();
                let flags = parts[2];
                s.tint = daylight_tint(hour);
                s.season.night = night_amount(hour);
                if flags.contains('o') {
                    s.season.morning_mug = (6.0..9.5).contains(&hour);
                    if hour >= 22.0 {
                        s.items.hat = Some("NIGHTCAP");
                    }
                }
                s.season.lantern = flags.contains('l') && s.season.night > 0.5;
                if flags.contains('b') {
                    s.items.buddy = Some("BED");
                }
            }
            "schneehaube" => s.season.snowcap = true,
            _ => panic!("{name}"),
        }
        let c = paint_figure(gold_fig.as_ref().unwrap_or(fig), &s);
        fresh.insert(k.clone(), (c.width, c.height, b64_encode(&c.data)));
        if std::env::var("NEUE_REFS").is_ok() {
            continue;
        }
        let want = b64(data);
        assert_eq!((c.width, c.height), (*w, *h), "{k}");
        // vormultipliziert vergleichen (so landet es auf dem Bildschirm; bei fast durchsichtigen Punkten zählt die Farbe kaum)
        let pm = |d: &[u8]| -> Vec<i32> {
            d.chunks(4).flat_map(|p| [p[0], p[1], p[2]].map(|v| (v as i32 * p[3] as i32 + 127) / 255).into_iter().chain([p[3] as i32])).collect()
        };
        let (got, exp) = (pm(&c.data), pm(&want));
        // weiche Ränder (Bodenschatten, Deckkraft unter 25 %): Kantenglättung des Browsers rechnet etwas anders
        let tol = |i: usize| if exp[i / 4 * 4 + 3] < 64 && got[i / 4 * 4 + 3] < 64 { 8 } else { 3 };
        let diff = got.iter().zip(&exp).enumerate().map(|(i, (a, b))| (a - b).abs() - tol(i) + 3).max().unwrap_or(0);
        if diff > 3 {
            let at = got.iter().zip(&exp).enumerate().position(|(i, (a, b))| (a - b).abs() > tol(i)).unwrap();
            wrong.push(format!(
                "{k}: Abweichung {diff} bei Punkt {} ({:?} statt {:?})",
                at / 4,
                &c.data[at / 4 * 4..at / 4 * 4 + 4],
                &want[at / 4 * 4..at / 4 * 4 + 4]
            ));
        }
    }
    if std::env::var("NEUE_REFS").is_ok() {
        // nach einer gewollten Änderung an sprites/quelle/ (siehe frames.rs)
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../sprites/refs-blend.bin");
        std::fs::write(path, miniz_oxide::deflate::compress_to_vec(&serde_json::to_vec(&fresh).unwrap(), 9)).unwrap();
        println!("refs-blend.bin neu geschrieben");
        return;
    }
    assert!(refs.len() > 40);
    wrong.sort();
    assert!(wrong.is_empty(), "{} von {} anders:\n{}", wrong.len(), refs.len(), wrong.join("\n"));
}
