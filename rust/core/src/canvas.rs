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

    pub fn set_rgba(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return;
        }
        let i = (y as usize * self.width + x as usize) * 4;
        self.data[i..i + 4].copy_from_slice(&c);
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

    /// Bildpunkt RGBA (durchsichtig außerhalb)
    pub fn get(&self, x: i32, y: i32) -> [u8; 4] {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return [0; 4];
        }
        let i = (y as usize * self.width + x as usize) * 4;
        [self.data[i], self.data[i + 1], self.data[i + 2], self.data[i + 3]]
    }

    /// Mittelwert über ein Rechteck (sw × sh Bildpunkte) um (u, v): weiches Verkleinern
    pub fn average(&self, u: f64, v: f64, sw: f64, sh: f64) -> [u8; 4] {
        let (x0, x1) = ((u - sw / 2.0).floor() as i32, ((u + sw / 2.0).ceil() as i32).max((u - sw / 2.0).floor() as i32 + 1));
        let (y0, y1) = ((v - sh / 2.0).floor() as i32, ((v + sh / 2.0).ceil() as i32).max((v - sh / 2.0).floor() as i32 + 1));
        let (mut r, mut g, mut b, mut a, mut n) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for y in y0..y1 {
            for x in x0..x1 {
                let c = self.get(x, y);
                let ca = c[3] as f64;
                r += c[0] as f64 * ca;
                g += c[1] as f64 * ca;
                b += c[2] as f64 * ca;
                a += ca;
                n += 1.0;
            }
        }
        if a == 0.0 {
            return [0; 4];
        }
        [(r / a) as u8, (g / a) as u8, (b / a) as u8, (a / n) as u8]
    }

    /// Flächen-gewichteter Mittelwert über das Rechteck [u0, u1) × [v0, v1) (vormultipliert gemittelt)
    pub fn area(&self, u0: f64, v0: f64, u1: f64, v1: f64) -> [u8; 4] {
        let (mut r, mut g, mut b, mut a, mut total) = (0.0, 0.0, 0.0, 0.0, 0.0);
        let mut y = v0.floor();
        while y < v1 {
            let wy = (v1.min(y + 1.0) - v0.max(y)).max(0.0);
            let mut x = u0.floor();
            while x < u1 {
                let wx = (u1.min(x + 1.0) - u0.max(x)).max(0.0);
                let wgt = wx * wy;
                let c = self.get(x as i32, y as i32);
                let ca = c[3] as f64 * wgt;
                r += c[0] as f64 * ca;
                g += c[1] as f64 * ca;
                b += c[2] as f64 * ca;
                a += ca;
                total += wgt;
                x += 1.0;
            }
            y += 1.0;
        }
        if a <= 0.0 || total <= 0.0 {
            return [0; 4];
        }
        [(r / a).round() as u8, (g / a).round() as u8, (b / a).round() as u8, (a / total).round() as u8]
    }

    /// Farbe mit Deckkraft `a` (0…1) darüberlegen (source-over)
    pub fn blend(&mut self, x: i32, y: i32, rgb: [u8; 3], a: f64) {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height || a <= 0.0 {
            return;
        }
        let i = (y as usize * self.width + x as usize) * 4;
        let a = a.min(1.0);
        let da = self.data[i + 3] as f64 / 255.0;
        let oa = a + da * (1.0 - a);
        for (k, v) in rgb.iter().enumerate() {
            let c = (*v as f64 * a + self.data[i + k] as f64 * da * (1.0 - a)) / oa;
            self.data[i + k] = c.round().clamp(0.0, 255.0) as u8;
        }
        self.data[i + 3] = (oa * 255.0).round() as u8;
    }

    /// Rechteck mit Deckkraft füllen (wie `fillRect` mit rgba)
    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: [u8; 3], a: f64) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.blend(xx, yy, rgb, a);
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

    /// FNV-1a über alle Bytes, wie in `archiv/electron/tools/export-sprites.js`
    pub fn hash(&self) -> u32 {
        let mut h: u32 = 2166136261;
        for &b in &self.data {
            h ^= b as u32;
            h = h.wrapping_mul(16777619);
        }
        h
    }
}
