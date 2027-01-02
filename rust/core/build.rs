//! Packt die Figuren-Quelle (`rust/sprites/quelle/`) beim Bauen zu `figures.bin` (in `OUT_DIR`).
//!
//! Quelle: `index.json` (Reihenfolge: Schlüssel, Figur-Ordner, Farbe), je Figur-Ordner eine `figur.json` (Posen, Augen,
//! Anker, Eigenschaften, Teile) und je Farbe bzw. Sorte eine Datei mit ihren Farben (`palette`, `propPalette`) und nur
//! dem, was sich unterscheidet (`flags`, `frames`). Format von figures.bin: „BUDDYFIG2“, Anzahl Figur-Ordner, je
//! Ordner Länge und Deflate-gepackte `figur.json`; dann Anzahl Schlüssel, je Schlüssel Länge und Schlüssel, Nummer
//! des Ordners, Länge und die Deflate-gepackte Farbe (mit `key` und `farbe`). Zusammengesetzt wird beim Laden.

use serde_json::Value;
use std::path::Path;

fn read(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn pack(v: &Value) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec(&serde_json::to_vec(v).expect("json"), 10)
}

fn push(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend((bytes.len() as u32).to_le_bytes());
    out.extend(bytes);
}

fn main() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../sprites/quelle");
    println!("cargo:rerun-if-changed={}", src.display());
    let index = read(&src.join("index.json"));
    let entries = index.as_array().expect("index.json: Liste");
    // jede Figur einmal, je Farbe nur, was sich unterscheidet
    let mut dirs: Vec<String> = Vec::new();
    let mut variants: Vec<(String, usize, Value)> = Vec::new();
    for e in entries {
        let key = e["key"].as_str().expect("key");
        let dir = e["figur"].as_str().expect("figur");
        let farbe = e["farbe"].as_str().expect("farbe");
        let base = dirs.iter().position(|d| d == dir).unwrap_or_else(|| {
            dirs.push(dir.to_string());
            dirs.len() - 1
        });
        let Value::Object(mut variant) = read(&src.join(dir).join(format!("{farbe}.json"))) else { panic!("{dir}/{farbe}.json: kein Objekt") };
        let frames = read(&src.join(dir).join("figur.json"))["frames"].clone();
        if let Some(v) = variant.get("frames").and_then(Value::as_object) {
            for name in v.keys() {
                assert!(frames.get(name).is_some(), "{dir}/{farbe}.json: Pose {name} fehlt in figur.json");
            }
        }
        variant.insert("key".into(), key.into());
        variant.insert("farbe".into(), farbe.into());
        variants.push((key.to_string(), base, Value::Object(variant)));
    }
    let mut out = b"BUDDYFIG2".to_vec();
    out.extend((dirs.len() as u32).to_le_bytes());
    for dir in &dirs {
        push(&mut out, &pack(&read(&src.join(dir).join("figur.json"))));
    }
    out.extend((variants.len() as u32).to_le_bytes());
    for (key, base, v) in &variants {
        push(&mut out, key.as_bytes());
        out.extend((*base as u32).to_le_bytes());
        push(&mut out, &pack(v));
    }
    let dest = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("figures.bin");
    std::fs::write(dest, out).expect("figures.bin schreiben");
}
