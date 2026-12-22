//! Packt die Figuren-Quelle (`rust/sprites/quelle/`) beim Bauen zu `figures.bin` (in `OUT_DIR`).
//!
//! Quelle: `index.json` (Reihenfolge: Schlüssel, Figur-Ordner, Farbe), je Figur-Ordner eine `figur.json` (Posen, Augen,
//! Anker, Eigenschaften, Teile) und je Farbe bzw. Sorte eine Datei mit ihren Farben (`palette`, `propPalette`) und nur
//! dem, was sich unterscheidet (`flags`, `frames`). Format von figures.bin: „BUDDYFIG1“, Anzahl, dann je Figur
//! Schlüssel, Länge und ein Deflate-gepacktes JSON.

use serde_json::{Map, Value};
use std::path::Path;

fn read(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn main() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../sprites/quelle");
    println!("cargo:rerun-if-changed={}", src.display());
    let index = read(&src.join("index.json"));
    let entries = index.as_array().expect("index.json: Liste");
    let mut out = b"BUDDYFIG1".to_vec();
    out.extend((entries.len() as u32).to_le_bytes());
    let mut bases: Map<String, Value> = Map::new();
    for e in entries {
        let key = e["key"].as_str().expect("key");
        let dir = e["figur"].as_str().expect("figur");
        let farbe = e["farbe"].as_str().expect("farbe");
        let base = bases.entry(dir).or_insert_with(|| read(&src.join(dir).join("figur.json"))).clone();
        let Value::Object(variant) = read(&src.join(dir).join(format!("{farbe}.json"))) else { panic!("{dir}/{farbe}.json: kein Objekt") };
        let Value::Object(mut fig) = base else { panic!("{dir}/figur.json: kein Objekt") };
        fig.insert("key".into(), key.into());
        fig.insert("farbe".into(), farbe.into());
        for (k, v) in variant {
            if k == "frames" {
                let frames = fig.get_mut("frames").and_then(Value::as_object_mut).expect("frames");
                for (name, rows) in v.as_object().expect("frames").clone() {
                    assert!(frames.contains_key(&name), "{dir}/{farbe}.json: Pose {name} fehlt in figur.json");
                    frames.insert(name, rows);
                }
            } else {
                fig.insert(k, v);
            }
        }
        let json = serde_json::to_vec(&Value::Object(fig)).expect("json");
        let packed = miniz_oxide::deflate::compress_to_vec(&json, 9);
        out.extend((key.len() as u32).to_le_bytes());
        out.extend(key.as_bytes());
        out.extend((packed.len() as u32).to_le_bytes());
        out.extend(packed);
    }
    let dest = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("figures.bin");
    std::fs::write(dest, out).expect("figures.bin schreiben");
}
