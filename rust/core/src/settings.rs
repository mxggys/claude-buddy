//! Einstellungen im selben Format wie die Electron-Version (`einstellungen.json`). Gelesen und geschrieben wird
//! die ganze Datei als JSON; die Rust-Version ändert nur ihre eigenen Schlüssel, alles andere bleibt erhalten.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::pet::{Lively, MAX_SIZE, MIN_SIZE, Options};
use crate::sprites::Figure;

pub const SIZE_PRESETS: &[f64] = &[0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 1.0, 1.2, 1.5, 2.0];
/// ab hier (also bis 80 %) die Klein-Version der Dosen
pub const SMALL_BELOW: f64 = 0.85;

pub struct Settings {
    path: PathBuf,
    pub data: Map<String, Value>,
    /// im Speicher geänderte Schlüssel, die beim nächsten `flush` geschrieben werden
    touched: std::collections::BTreeSet<String>,
}

impl Settings {
    pub fn load(path: &Path) -> Settings {
        let data =
            std::fs::read(path).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| v.as_object().cloned()).unwrap_or_default();
        Settings { path: path.to_path_buf(), data, touched: Default::default() }
    }

    /// einen Wert setzen und sofort speichern; vorher frisch einlesen, damit nichts anderes verloren geht
    pub fn set(&mut self, key: &str, value: Value) {
        self.set_later(key, value);
        self.flush();
    }

    /// nur im Speicher ändern (z. B. Zähler bei jedem Tastendruck), gespeichert wird mit `flush`
    pub fn set_later(&mut self, key: &str, value: Value) {
        self.data.insert(key.to_string(), value);
        self.touched.insert(key.to_string());
    }

    /// Wert zum Ändern (legt ein leeres Objekt an, wenn es fehlt) und für `flush` vormerken
    pub fn object_mut(&mut self, key: &str) -> &mut Map<String, Value> {
        self.touched.insert(key.to_string());
        let v = self.data.entry(key.to_string()).or_insert_with(|| Value::Object(Map::new()));
        if !v.is_object() {
            *v = Value::Object(Map::new());
        }
        v.as_object_mut().expect("Objekt")
    }

    pub fn dirty(&self) -> bool {
        !self.touched.is_empty()
    }

    /// geänderte Schlüssel in die frisch gelesene Datei übernehmen und speichern
    pub fn flush(&mut self) {
        if self.touched.is_empty() {
            return;
        }
        let mut fresh = Settings::load(&self.path).data;
        for k in std::mem::take(&mut self.touched) {
            if let Some(v) = self.data.get(&k) {
                fresh.insert(k, v.clone());
            }
        }
        self.data = fresh;
        self.save();
    }

    fn save(&self) {
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = self.path.with_extension("json.tmp");
        if let Ok(text) = serde_json::to_string_pretty(&Value::Object(self.data.clone())) {
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, &self.path);
            }
        }
    }

    pub fn str_or<'a>(&'a self, key: &str, or: &'a str) -> &'a str {
        self.data.get(key).and_then(|v| v.as_str()).unwrap_or(or)
    }
    /// Schalter (fehlt = aus)
    pub fn flag(&self, key: &str) -> bool {
        self.bool_or(key, false)
    }
    pub fn bool_or(&self, key: &str, or: bool) -> bool {
        self.data.get(key).and_then(|v| v.as_bool()).unwrap_or(or)
    }
    pub fn num(&self, key: &str) -> Option<f64> {
        self.data.get(key).and_then(|v| v.as_f64())
    }

    pub fn figur(&self) -> &str {
        self.str_or("figur", "claude")
    }
    pub fn farbe(&self) -> &str {
        self.str_or("farbe", "original")
    }
    pub fn size(&self) -> f64 {
        self.num("groesse").unwrap_or(1.0).clamp(MIN_SIZE, MAX_SIZE)
    }
    pub fn home_x(&self) -> Option<f64> {
        self.num("homeX")
    }
    pub fn home_bottom(&self) -> Option<f64> {
        self.num("homeBottom")
    }
    pub fn dnd_until(&self) -> f64 {
        self.num("nichtStoerenBis").unwrap_or(0.0)
    }
    /// Energiesparen: 0 aus … 3 hart (alte Einstellung `true` = mittel)
    pub fn energy(&self) -> u8 {
        match self.data.get("energiesparen") {
            Some(Value::Bool(true)) => 2,
            Some(v) => v.as_f64().unwrap_or(0.0).clamp(0.0, 3.0) as u8,
            None => 0,
        }
    }
    pub fn lively(&self) -> Lively {
        match self.str_or("lebhaft", "ruhig") {
            "normal" => Lively::Normal,
            "lebhaft" => Lively::Lebhaft,
            _ => Lively::Ruhig,
        }
    }

    pub fn options(&self) -> Options {
        Options {
            size: self.size(),
            gravity: self.bool_or("schwerkraft", true),
            walking: self.bool_or("laufen", false),
            lively: self.lively(),
            energy: self.energy(),
            mouse_reactions: self.bool_or("mausReaktionen", true),
            on_battery: false,
        }
    }

    /// passende Figur (bei kleinen Größen die Klein-Version), sonst Mini-Claude
    pub fn figure(&self) -> Figure {
        figure_for(self.figur(), self.farbe(), self.size())
    }
}

pub fn figure_for(id: &str, farbe: &str, size: f64) -> Figure {
    if size < SMALL_BELOW {
        if let Some(f) = Figure::load(&format!("{id}:{farbe}:klein")) {
            return f;
        }
    }
    Figure::load(&format!("{id}:{farbe}"))
        .or_else(|| Figure::load(&format!("{id}:original")))
        .or_else(|| Figure::load("claude:original"))
        .expect("Figuren fehlen")
}

pub fn lively_name(l: Lively) -> &'static str {
    match l {
        Lively::Ruhig => "ruhig",
        Lively::Normal => "normal",
        Lively::Lebhaft => "lebhaft",
    }
}

/// Figuren und ihre Farben bzw. Sorten fürs Menü
#[derive(serde::Deserialize, Debug, Clone)]
pub struct CatalogEntry {
    pub id: String,
    pub name: String,
    pub farben: Vec<(String, String)>,
}

pub fn catalog() -> Vec<CatalogEntry> {
    serde_json::from_str(include_str!("../../sprites/catalog.json")).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn behaelt_fremde_schluessel() {
        let dir = std::env::temp_dir().join(format!("buddy-test-{}", std::process::id()));
        let path = dir.join("einstellungen.json");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, r#"{"figur":"igel","laune":55,"extras":{"wetter":true},"energiesparen":true}"#).unwrap();
        let mut s = Settings::load(&path);
        assert_eq!(s.figur(), "igel");
        assert_eq!(s.energy(), 2);
        s.set("groesse", serde_json::json!(1.5));
        let back: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(back["laune"], 55);
        assert_eq!(back["extras"]["wetter"], true);
        assert_eq!(back["groesse"], 1.5);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn katalog_und_kleine_dosen() {
        let c = catalog();
        assert!(c.len() >= 6 && c.iter().all(|e| !e.farben.is_empty()));
        for e in &c {
            for (farbe, _) in &e.farben {
                assert!(Figure::load(&format!("{}:{farbe}", e.id)).is_some(), "{}:{farbe} fehlt", e.id);
            }
        }
        assert!(figure_for("orangi", "original", 0.5).small);
        assert!(!figure_for("orangi", "original", 1.0).small);
    }
}
