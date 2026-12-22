//! Figuren-Daten (aus `rust/sprites/figures.bin`): je Figur und Farbe bzw. Sorte die Posen, Farben, Anker und Teile.
//! Die Datei enthält eine Liste von Schlüsseln mit je einem Deflate-gepackten JSON; entpackt wird nur, was gebraucht wird.

use std::collections::HashMap;

use serde::Deserialize;

use crate::canvas::Canvas;

static FIGURES: &[u8] = include_bytes!("../../sprites/figures.bin");
const MAGIC: &[u8] = b"BUDDYFIG1";

/// Zubehör: Bild-Zeilen und ggf. eigene Farbtabelle
#[derive(Deserialize, Debug, Clone)]
pub struct Prop {
    pub rows: Vec<String>,
    pub pal: Option<HashMap<String, String>>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Eye {
    pub pattern: Vec<String>,
    pub positions: Vec<[i32; 2]>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Figure {
    pub key: String,
    pub id: String,
    pub farbe: String,
    pub small: bool,
    pub width: usize,
    pub height: usize,
    pub scale: f64,
    pub pm: i32,
    pub pad: i32,
    pub palette: HashMap<String, String>,
    pub prop_palette: HashMap<String, String>,
    pub frames: HashMap<String, Vec<String>>,
    /// Posen, bei denen die Augen tiefer sitzen (z. B. geduckt)
    #[serde(default)]
    pub eye_dy: HashMap<String, i32>,
    pub eye: Eye,
    pub anchors: HashMap<String, serde_json::Value>,
    pub flags: HashMap<String, serde_json::Value>,
    pub props: HashMap<String, Prop>,
}

/// alle Schlüssel in der Datei, z. B. „claude:blau“ oder „orangi:quitte:klein“
pub fn keys() -> Vec<String> {
    entries().map(|(k, _)| k.to_string()).collect()
}

fn u32_at(b: &[u8], at: usize) -> usize {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]) as usize
}

fn entries() -> impl Iterator<Item = (&'static str, &'static [u8])> {
    assert!(FIGURES.starts_with(MAGIC), "figures.bin: falsches Format");
    let count = u32_at(FIGURES, MAGIC.len());
    let mut at = MAGIC.len() + 4;
    (0..count).map(move |_| {
        let kl = u32_at(FIGURES, at);
        let key = std::str::from_utf8(&FIGURES[at + 4..at + 4 + kl]).unwrap_or("");
        at += 4 + kl;
        let len = u32_at(FIGURES, at);
        let data = &FIGURES[at + 4..at + 4 + len];
        at += 4 + len;
        (key, data)
    })
}

impl Figure {
    /// Figur laden; `None`, wenn es den Schlüssel nicht gibt
    pub fn load(key: &str) -> Option<Figure> {
        let (_, data) = entries().find(|(k, _)| *k == key)?;
        let json = miniz_oxide::inflate::decompress_to_vec(data).ok()?;
        serde_json::from_slice(&json).ok()
    }

    /// Farbe zu einem Zeichen der Figur (#rrggbb)
    pub fn color(&self, ch: char) -> Option<[u8; 3]> {
        let mut buf = [0u8; 4];
        self.palette.get(ch.encode_utf8(&mut buf) as &str).and_then(|c| hex(c))
    }

    /// eine Pose malen, so wie `cachedFrame` in Electron: Breite der Figur, Höhe der Pose, ggf. gespiegelt und mit Farbtausch
    pub fn paint_frame(&self, frame: &[String], flip: bool, map: Option<&HashMap<char, char>>) -> Canvas {
        let mut c = Canvas::new(self.width, frame.len());
        for (r, line) in frame.iter().enumerate() {
            for (col, mut ch) in line.chars().enumerate() {
                if let Some(m) = map.and_then(|m| m.get(&ch)) {
                    ch = *m;
                }
                let Some(rgb) = self.color(ch) else { continue };
                let x = if flip { self.width as i32 - 1 - col as i32 } else { col as i32 };
                c.set(x, r as i32, rgb);
            }
        }
        c
    }
}

impl Figure {
    /// Ankerpunkt (Spalte, Zeile) für Zubehör
    pub fn anchor(&self, name: &str) -> Option<(i32, i32)> {
        let v = self.anchors.get(name)?.as_array()?;
        Some((v.first()?.as_f64()? as i32, v.get(1)?.as_f64()? as i32))
    }
    /// Ankerpunkt mit Nachkommastellen
    pub fn anchor_f(&self, name: &str) -> Option<(f64, f64)> {
        let v = self.anchors.get(name)?.as_array()?;
        Some((v.first()?.as_f64()?, v.get(1)?.as_f64()?))
    }
    pub fn flag(&self, name: &str) -> bool {
        self.flags.get(name).is_some_and(|v| v.as_bool().unwrap_or(false))
    }
    pub fn flag_str(&self, name: &str) -> Option<&str> {
        self.flags.get(name).and_then(|v| v.as_str())
    }
    /// Liste aus den Eigenschaften der Figur (z. B. `idleActions`)
    pub fn flag_list(&self, name: &str) -> Vec<String> {
        self.flags.get(name).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
    }
}

/// „#rrggbb“ → RGB
pub fn hex(s: &str) -> Option<[u8; 3]> {
    let s = s.strip_prefix('#')?;
    if s.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(s, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}
