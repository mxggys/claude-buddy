//! Jede Pose jeder Figur in jeder Farbe muss Pixel für Pixel so aussehen wie in Electron (Prüfsummen aus refs.json).
//! Nach einer gewollten Änderung an `sprites/quelle/`: `NEUE_REFS=1 cargo test --release -p buddy-core` schreibt die
//! Prüfsummen neu (danach die Bilder mit `cargo run -p buddy-core --example bilder` ansehen).
use std::collections::HashMap;

use buddy_core::sprites::{Figure, keys};

#[test]
fn alle_posen_wie_in_electron() {
    let refs: HashMap<String, (usize, usize, u32)> = serde_json::from_str(include_str!("../../sprites/refs.json")).unwrap();
    let mut checked = 0;
    let mut wrong = Vec::new();
    let mut fresh = std::collections::BTreeMap::new();
    for key in keys() {
        let fig = Figure::load(&key).unwrap_or_else(|| panic!("{key} lässt sich nicht laden"));
        for (name, frame) in &fig.frames {
            for flip in [false, true] {
                let id = format!("{key}|{name}|{}", if flip { 'f' } else { 'n' });
                let c = fig.paint_frame(frame, flip, None);
                checked += 1;
                fresh.insert(id.clone(), (c.width, c.height, c.hash()));
                if refs.get(&id) != Some(&(c.width, c.height, c.hash())) {
                    wrong.push(format!("{key} {name} {flip}"));
                }
            }
        }
    }
    if std::env::var("NEUE_REFS").is_ok() {
        // Szenen (`|@`) gehören scenes.rs und bleiben
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../sprites/refs.json");
        let mut all: std::collections::BTreeMap<String, (usize, usize, u32)> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        all.retain(|k, _| k.contains("|@"));
        all.extend(fresh);
        std::fs::write(path, serde_json::to_string(&all).unwrap()).unwrap();
        println!("refs.json neu geschrieben ({} Posen anders)", wrong.len());
        return;
    }
    assert_eq!(checked, refs.keys().filter(|k| !k.contains("|@")).count(), "nicht alle Posen geprüft");
    assert!(wrong.is_empty(), "{} von {checked} Posen anders, z. B. {:?}", wrong.len(), &wrong[..wrong.len().min(5)]);
}
