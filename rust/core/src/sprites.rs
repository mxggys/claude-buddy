//! Figuren-Daten: je Figur und Farbe bzw. Sorte die Posen, Farben, Anker und Teile. Quelle ist `rust/sprites/quelle/`
//! (lesbares JSON), `build.rs` packt sie beim Bauen zu figures.bin: jede Figur einmal, je Farbe nur die Unterschiede,
//! alles Deflate-gepackt; entpackt und zusammengesetzt wird nur, was gebraucht wird.

use std::collections::HashMap;

use serde::Deserialize;

use crate::canvas::Canvas;

static FIGURES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/figures.bin"));
const MAGIC: &[u8] = b"BUDDYFIG2";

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
    parts().1.into_iter().map(|(k, _, _)| k.to_string()).collect()
}

fn u32_at(b: &[u8], at: usize) -> usize {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]) as usize
}

/// ein Schlüssel: Name, Nummer des Figur-Ordners, gepackte Farbe
type Entry = (&'static str, usize, &'static [u8]);

/// gepackte Figur-Ordner und Schlüssel
fn parts() -> (Vec<&'static [u8]>, Vec<Entry>) {
    assert!(FIGURES.starts_with(MAGIC), "figures.bin: falsches Format");
    let mut at = MAGIC.len();
    let take = |at: &mut usize| {
        let len = u32_at(FIGURES, *at);
        let data = &FIGURES[*at + 4..*at + 4 + len];
        *at += 4 + len;
        data
    };
    let bases = u32_at(FIGURES, at);
    at += 4;
    let dirs: Vec<&[u8]> = (0..bases).map(|_| take(&mut at)).collect();
    let count = u32_at(FIGURES, at);
    at += 4;
    let keys = (0..count)
        .map(|_| {
            let key = std::str::from_utf8(take(&mut at)).unwrap_or("");
            let base = u32_at(FIGURES, at);
            at += 4;
            (key, base, take(&mut at))
        })
        .collect();
    (dirs, keys)
}

fn unpack(data: &[u8]) -> Option<serde_json::Value> {
    serde_json::from_slice(&miniz_oxide::inflate::decompress_to_vec(data).ok()?).ok()
}

impl Figure {
    /// Figur laden; `None`, wenn es den Schlüssel nicht gibt
    pub fn load(key: &str) -> Option<Figure> {
        let (dirs, keys) = parts();
        let (_, base, data) = keys.into_iter().find(|(k, _, _)| *k == key)?;
        let serde_json::Value::Object(mut fig) = unpack(dirs.get(base)?)? else { return None };
        let serde_json::Value::Object(variant) = unpack(data)? else { return None };
        // Farbe drüberlegen: Posen einzeln, alles andere ganz
        for (k, v) in variant {
            match (k.as_str(), fig.get_mut("frames").and_then(|f| f.as_object_mut()), v) {
                ("frames", Some(frames), serde_json::Value::Object(rows)) => frames.extend(rows),
                (_, _, v) => {
                    fig.insert(k, v);
                }
            }
        }
        serde_json::from_value(serde_json::Value::Object(fig)).ok()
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
    /// kleines Bild auf die Zubehör-Auflösung der Figur bringen (wie `upscale`)
    pub fn up(&self, rows: &[&str]) -> Vec<String> {
        smooth_scale(&lines(rows), self.pm.max(1) as usize)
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

/// Pixelbild glatt vergrößern (Scale2x/3x wie `DuckSprites.smoothScale`)
pub fn smooth_scale(rows: &[String], n: usize) -> Vec<String> {
    if n <= 1 {
        return rows.to_vec();
    }
    let h = rows.len() as i32;
    let w = rows.iter().map(|r| r.len()).max().unwrap_or(0) as i32;
    let b: Vec<&[u8]> = rows.iter().map(|r| r.as_bytes()).collect();
    let at = |x: i32, y: i32| -> u8 {
        if y < 0 || y >= h || x < 0 || x >= w {
            return b'.';
        }
        *b[y as usize].get(x as usize).unwrap_or(&b'.')
    };
    let s = |v: Vec<u8>| String::from_utf8(v).unwrap_or_default();
    if n == 2 || n == 4 {
        let mut out = Vec::new();
        for y in 0..h {
            let (mut a, mut c) = (Vec::new(), Vec::new());
            for x in 0..w {
                let (e, bb, d, f, hh) = (at(x, y), at(x, y - 1), at(x - 1, y), at(x + 1, y), at(x, y + 1));
                if bb != hh && d != f {
                    a.push(if d == bb { d } else { e });
                    a.push(if bb == f { f } else { e });
                    c.push(if d == hh { d } else { e });
                    c.push(if hh == f { f } else { e });
                } else {
                    a.extend([e, e]);
                    c.extend([e, e]);
                }
            }
            out.push(s(a));
            out.push(s(c));
        }
        return if n == 4 { smooth_scale(&out, 2) } else { out };
    }
    if n == 3 {
        let mut out = Vec::new();
        for y in 0..h {
            let mut r = [Vec::new(), Vec::new(), Vec::new()];
            for x in 0..w {
                let (a, bb, c, d, e, f, g, hh, i) = (
                    at(x - 1, y - 1),
                    at(x, y - 1),
                    at(x + 1, y - 1),
                    at(x - 1, y),
                    at(x, y),
                    at(x + 1, y),
                    at(x - 1, y + 1),
                    at(x, y + 1),
                    at(x + 1, y + 1),
                );
                if bb != hh && d != f {
                    r[0].push(if d == bb { d } else { e });
                    r[0].push(if (d == bb && e != c) || (bb == f && e != a) { bb } else { e });
                    r[0].push(if bb == f { f } else { e });
                    r[1].push(if (d == bb && e != g) || (d == hh && e != a) { d } else { e });
                    r[1].push(e);
                    r[1].push(if (bb == f && e != i) || (hh == f && e != c) { f } else { e });
                    r[2].push(if d == hh { d } else { e });
                    r[2].push(if (d == hh && e != i) || (hh == f && e != g) { hh } else { e });
                    r[2].push(if hh == f { f } else { e });
                } else {
                    for row in r.iter_mut() {
                        row.extend([e, e, e]);
                    }
                }
            }
            out.extend(r.into_iter().map(s));
        }
        return out;
    }
    rows.iter()
        .flat_map(|r| {
            let line: String = r.chars().flat_map(|c| std::iter::repeat_n(c, n)).collect();
            std::iter::repeat_n(line, n)
        })
        .collect()
}

/// Zeilen aus Text-Literalen
pub fn lines(rows: &[&str]) -> Vec<String> {
    rows.iter().map(|r| r.to_string()).collect()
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
