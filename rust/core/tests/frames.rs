//! Jede Pose jeder Figur in jeder Farbe muss Pixel für Pixel so aussehen wie in Electron (Prüfsummen aus refs.json).
use std::collections::HashMap;

use buddy_core::sprites::{Figure, keys};

#[test]
fn alle_posen_wie_in_electron() {
    let refs: HashMap<String, (usize, usize, u32)> = serde_json::from_str(include_str!("../../sprites/refs.json")).unwrap();
    let mut checked = 0;
    let mut wrong = Vec::new();
    for key in keys() {
        let fig = Figure::load(&key).unwrap_or_else(|| panic!("{key} lässt sich nicht laden"));
        for (name, frame) in &fig.frames {
            for flip in [false, true] {
                let r = &refs[&format!("{key}|{name}|{}", if flip { 'f' } else { 'n' })];
                let c = fig.paint_frame(frame, flip, None);
                checked += 1;
                if (c.width, c.height, c.hash()) != *r {
                    wrong.push(format!("{key} {name} {flip}"));
                }
            }
        }
    }
    assert_eq!(checked, refs.keys().filter(|k| !k.contains("|@")).count(), "nicht alle Posen geprüft");
    assert!(wrong.is_empty(), "{} von {checked} Posen anders, z. B. {:?}", wrong.len(), &wrong[..wrong.len().min(5)]);
}
