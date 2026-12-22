//! Figurbild mit Zubehör (Lupe, Glühbirne, Pilz, Kaffee, Handy, Zeitung …) wie in Electron (Prüfsummen aus refs.json).
use std::collections::HashMap;

use buddy_core::scene::{Scene, paint_figure};
use buddy_core::sprites::Figure;

#[test]
fn szenen_wie_in_electron() {
    let refs: HashMap<String, (usize, usize, u32)> = serde_json::from_str(include_str!("../../sprites/refs.json")).unwrap();
    let t = 100000.0;
    let (mut checked, mut wrong) = (0, Vec::new());
    let mut fresh = Vec::new();
    let mut figs: HashMap<String, Figure> = HashMap::new();
    for (k, r) in refs.iter().filter(|(k, _)| k.contains("|@")) {
        let parts: Vec<&str> = k.split('|').collect();
        let fig = figs.entry(parts[0].to_string()).or_insert_with(|| Figure::load(parts[0]).unwrap());
        let front = fig.flag("front");
        let name = &parts[1][1..];
        let (frame, action, since, look) = match name {
            "idle" => ("idle", None, 0.0, (0, 0)),
            "look" => ("idle", Some("look"), 300.0, (-1, 0)),
            "idea-aus" => ("idle", Some("idea"), 130.0, (0, 0)),
            "idea" => ("idle", Some("idea"), 900.0, (0, 0)),
            "mushroom" => ("idle", Some("mushroom"), 1600.0, (1, 1)),
            "coffee" => ("sip", Some("coffee"), 200.0, (0, 0)),
            "coffee-sip" => ("sip", Some("coffee"), 1900.0, (0, 0)),
            "phone" => ("idle", Some("phone"), 400.0, (if front { -1 } else { 0 }, 1)),
            "newspaper" => ("idle", Some("newspaper"), 900.0, (-1, 1)),
            "newspaper-tief" => ("idle", Some("newspaper"), 3000.0, (-1, 1)),
            "selfie" => ("wink", Some("selfie"), 100.0, (0, 0)),
            "wave" => ("wave1", Some("wave"), 230.0, (0, 0)),
            "sleep" => ("sleep", None, 0.0, (0, 0)),
            "dizzy" => ("dizzy1", Some("dizzy"), 50.0, (0, 0)),
            _ => panic!("unbekannte Szene {name}"),
        };
        let s = Scene { look, action, since, t, fx: false, ..Scene::plain(frame, parts[2] == "f") };
        let c = paint_figure(fig, &s);
        checked += 1;
        fresh.push((k.clone(), (c.width, c.height, c.hash())));
        if (c.width, c.height, c.hash()) != *r {
            wrong.push(k.clone());
        }
    }
    if std::env::var("NEUE_REFS").is_ok() {
        // nach einer gewollten Änderung an sprites/quelle/ (siehe frames.rs)
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../sprites/refs.json");
        let mut all: std::collections::BTreeMap<String, (usize, usize, u32)> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        all.extend(fresh);
        std::fs::write(path, serde_json::to_string(&all).unwrap()).unwrap();
        println!("refs.json: Szenen neu geschrieben ({} anders)", wrong.len());
        return;
    }
    wrong.sort();
    assert!(checked > 900, "zu wenige Szenen: {checked}");
    let other: Vec<&String> = wrong.iter().filter(|k| !k.contains(":gold") && !k.contains(":mitternacht")).collect();
    assert!(wrong.is_empty(), "{} von {checked} Szenen anders, z. B. {:?}", wrong.len(), &other[..other.len().min(12)]);
}

#[test]
fn teile_als_bild() {
    let fig = buddy_core::sprites::Figure::load("claude:original").unwrap();
    for (name, _, slot, _) in buddy_core::scene::ITEMS {
        if *slot == "effekt" || matches!(*name, "BED") {
            continue;
        }
        // ohne eigenes Bild (Schlauch, Grillz …): die Kachel zeigt nur den Namen
        let Some(c) = buddy_core::scene::item_picture(&fig, name, false) else {
            println!("ohne Bild: {name}");
            continue;
        };
        assert!(c.data.chunks(4).any(|p| p[3] > 0), "{name} leer");
        let g = buddy_core::scene::item_picture(&fig, name, true).unwrap();
        assert_ne!(c, g, "{name}: Gold sieht gleich aus");
    }
}
