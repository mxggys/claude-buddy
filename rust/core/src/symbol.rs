//! Programm-Symbol (.ico) aus der Figur: steckt in der .exe (Startmenü, Apps, Explorer).
//! Erzeugt von `cargo test` nach `rust/windows/app.ico` (mit `NEUE_REFS=1` neu schreiben).

use crate::canvas::Canvas;
use crate::scene::{Scene, paint_figure};
use crate::settings::figure_for;

/// Größen im Symbol
pub const SIZES: [usize; 7] = [16, 24, 32, 48, 64, 128, 256];

/// Figur ohne Rand als Bild (nur gezeichnete Pixel)
fn body(id: &str) -> Canvas {
    let fig = figure_for(id, "original", 1.0);
    let sprite = paint_figure(&fig, &Scene::plain("idle", false));
    let pad = fig.pad.max(0);
    let mut out = Canvas::new(fig.width, fig.height);
    for y in 0..fig.height as i32 {
        for x in 0..fig.width as i32 {
            let c = sprite.get(x + pad, y + pad);
            if c[3] > 0 {
                out.set_rgba(x, y, c);
            }
        }
    }
    out
}

/// ein quadratisches Bild `s` × `s` (RGBA, Zeilen von oben): ganzzahlig vergrößert (scharfe Pixel) oder gemittelt
pub fn square(id: &str, s: usize) -> Vec<[u8; 4]> {
    let b = body(id);
    let (w, h) = (b.width, b.height);
    let k = s as f64 / w.max(h) as f64;
    let mut px = vec![[0u8; 4]; s * s];
    if k >= 1.0 {
        let n = k.floor() as usize;
        let (ox, oy) = ((s - w * n) / 2, (s - h * n) / 2);
        for y in 0..h * n {
            for x in 0..w * n {
                px[(y + oy) * s + x + ox] = b.get((x / n) as i32, (y / n) as i32);
            }
        }
    } else {
        let (sw, sh) = ((w as f64 * k).round() as usize, (h as f64 * k).round() as usize);
        let (ox, oy) = ((s - sw.min(s)) / 2, (s - sh.min(s)) / 2);
        let step = 1.0 / k;
        for y in 0..sh.min(s) {
            for x in 0..sw.min(s) {
                px[(y + oy) * s + x + ox] = b.average((x as f64 + 0.5) * step, (y as f64 + 0.5) * step, step, step);
            }
        }
    }
    px
}

/// .ico-Datei mit allen `SIZES` (32-Bit-Bitmaps mit Maske)
pub fn ico(id: &str) -> Vec<u8> {
    let images: Vec<Vec<u8>> = SIZES
        .iter()
        .map(|&s| {
            let px = square(id, s);
            let mask_row = s.div_ceil(32) * 4;
            let mut d = Vec::new();
            for v in [40u32, s as u32, 2 * s as u32] {
                d.extend(v.to_le_bytes());
            }
            d.extend(1u16.to_le_bytes());
            d.extend(32u16.to_le_bytes());
            d.extend(0u32.to_le_bytes());
            d.extend(((s * s * 4 + mask_row * s) as u32).to_le_bytes());
            d.extend([0u8; 16]);
            for y in (0..s).rev() {
                for x in 0..s {
                    let [r, g, b, a] = px[y * s + x];
                    d.extend([b, g, r, a]);
                }
            }
            for y in (0..s).rev() {
                let mut row = vec![0u8; mask_row];
                for x in 0..s {
                    if px[y * s + x][3] == 0 {
                        row[x / 8] |= 0x80 >> (x % 8);
                    }
                }
                d.extend(row);
            }
            d
        })
        .collect();
    let mut out = Vec::new();
    out.extend([0u8, 0, 1, 0]);
    out.extend((SIZES.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * SIZES.len();
    for (s, img) in SIZES.iter().zip(&images) {
        let side = if *s >= 256 { 0 } else { *s as u8 };
        out.extend([side, side, 0, 0]);
        out.extend(1u16.to_le_bytes());
        out.extend(32u16.to_le_bytes());
        out.extend((img.len() as u32).to_le_bytes());
        out.extend((offset as u32).to_le_bytes());
        offset += img.len();
    }
    for img in images {
        out.extend(img);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programm_symbol_aktuell() {
        let data = ico("claude");
        // Kopf und Verzeichnis stimmen, jedes Bild hat Pixel
        assert_eq!(&data[..6], &[0, 0, 1, 0, SIZES.len() as u8, 0]);
        for s in SIZES {
            assert!(square("claude", s).iter().any(|c| c[3] > 0), "{s} px leer");
        }
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../windows/app.ico");
        if std::env::var_os("NEUE_REFS").is_some() {
            std::fs::write(&path, &data).unwrap();
        }
        assert!(std::fs::read(&path).unwrap() == data, "app.ico veraltet: NEUE_REFS=1 cargo test");
    }
}
