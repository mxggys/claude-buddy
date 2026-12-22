//! Mischfarben (Tageszeit-Tönung, Gold-/Mitternacht-Glitzern, Dosen-Tropfen und Lasche) wie in Electron,
//! Pixel für Pixel mit kleiner Toleranz (Rundung beim Mischen).
use std::collections::HashMap;

use buddy_core::pet::daylight_tint;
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
    for (k, (w, h, data)) in &refs {
        let (key, name) = k.split_once('|').unwrap();
        let fig = Figure::load(key).unwrap();
        let fig = &fig;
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
            _ => panic!("{name}"),
        }
        let c = paint_figure(fig, &s);
        let want = b64(data);
        assert_eq!((c.width, c.height), (*w, *h), "{k}");
        let diff = c.data.iter().zip(&want).map(|(a, b)| (*a as i32 - *b as i32).abs()).max().unwrap_or(0);
        if diff > 3 {
            let at = c.data.iter().zip(&want).position(|(a, b)| (*a as i32 - *b as i32).abs() > 3).unwrap();
            wrong.push(format!(
                "{k}: Abweichung {diff} bei Punkt {} ({:?} statt {:?})",
                at / 4,
                &c.data[at / 4 * 4..at / 4 * 4 + 4],
                &want[at / 4 * 4..at / 4 * 4 + 4]
            ));
        }
    }
    assert!(refs.len() > 40);
    wrong.sort();
    assert!(wrong.is_empty(), "{} von {} anders:\n{}", wrong.len(), refs.len(), wrong.join("\n"));
}
