//! Ein Bild als Speicherpuffer: RGBA, 8 Bit je Kanal, nicht vormultipliert (wie `getImageData`).

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height, data: vec![0; width * height * 4] }
    }

    /// einen Bildpunkt deckend setzen (außerhalb wird ignoriert)
    pub fn set(&mut self, x: i32, y: i32, rgb: [u8; 3]) {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return;
        }
        let i = (y as usize * self.width + x as usize) * 4;
        self.data[i..i + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
    }

    /// anderes Bild deckend darüberlegen (nur nicht durchsichtige Punkte)
    pub fn draw(&mut self, src: &Canvas, x0: i32, y0: i32) {
        for y in 0..src.height {
            for x in 0..src.width {
                let i = (y * src.width + x) * 4;
                if src.data[i + 3] == 0 {
                    continue;
                }
                self.set(x0 + x as i32, y0 + y as i32, [src.data[i], src.data[i + 1], src.data[i + 2]]);
            }
        }
    }

    /// Deckkraft an einer Stelle (0 außerhalb)
    pub fn alpha(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return 0;
        }
        self.data[(y as usize * self.width + x as usize) * 4 + 3]
    }

    /// ganzzahlig vergrößern (harte Pixel) und als vormultipliertes BGRA für Windows ausgeben
    pub fn to_bgra_scaled(&self, n: usize) -> (usize, usize, Vec<u8>) {
        let (w, h) = (self.width * n, self.height * n);
        let mut out = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let s = ((y / n) * self.width + x / n) * 4;
                let a = self.data[s + 3] as u32;
                let d = (y * w + x) * 4;
                out[d] = (self.data[s + 2] as u32 * a / 255) as u8;
                out[d + 1] = (self.data[s + 1] as u32 * a / 255) as u8;
                out[d + 2] = (self.data[s] as u32 * a / 255) as u8;
                out[d + 3] = a as u8;
            }
        }
        (w, h, out)
    }

    /// FNV-1a über alle Bytes, wie in `tools/export-sprites.js`
    pub fn hash(&self) -> u32 {
        let mut h: u32 = 2166136261;
        for &b in &self.data {
            h ^= b as u32;
            h = h.wrapping_mul(16777619);
        }
        h
    }
}
