//! Zubehör im Figurbild (aus `08-zubehoer.js` und `02-zeichnen.js`): Kopf, Hals, Hand, Mund und Begleiter.

use super::{Painter, Scene, js_round};

/// getragene Teile
#[derive(Clone, Debug, Default)]
pub struct Items<'a> {
    pub hat: Option<&'a str>,
    pub hals: Option<&'a str>,
    pub hand: Option<&'a str>,
    pub mouth: Option<&'a str>,
    pub buddy: Option<&'a str>,
    /// Kippen im Aschenbecher
    pub butts: u32,
    /// Zigarette: wie viel noch übrig ist (1…9)
    pub cig_left: f64,
    /// Effekt (Aura, Gold-Umriss …)
    pub effect: Option<&'a str>,
}

const NEW_BUDDIES: &[&str] = &["PENGUIN", "FROG", "FISHBOWL", "RUBBERDUCK", "OWL", "SNAIL", "MINISNOWMAN"];
const SMOKES: &[&str] = &[
    "CIGARETTE",
    "CIGAR",
    "PIPE",
    "JOINT",
    "CIGARILLO",
    "ROLLIE",
    "SLIM",
    "JOINTXXL",
    "GOLDJOINT",
    "GOLDRINGCIGAR",
    "CIGARXXL",
    "SHERLOCK",
    "DIAMONDCIG",
];
const VAPES: &[&str] = &["VAPE", "NEONVAPE", "FRUITVAPE", "VAPEXXL"];
const HELD: &[&str] = &[
    "CIGARETTE",
    "CIGAR",
    "PIPE",
    "JOINT",
    "VAPE",
    "NEONVAPE",
    "CIGARILLO",
    "ROLLIE",
    "SLIM",
    "FRUITVAPE",
    "JOINTXXL",
    "GOLDJOINT",
    "GOLDRINGCIGAR",
    "CIGARXXL",
    "SHERLOCK",
    "DIAMONDCIG",
    "VAPEXXL",
    "NOSESPRAY",
];
const GRIN_FRAMES: &[&str] = &["happy", "cheer1", "cheer2", "talk", "quack", "dance1", "dance2", "wave1", "wave2"];

fn mouth_art(item: &str) -> Option<&'static str> {
    Some(match item {
        "JOINTXXL" => "JOINTXXL",
        "GOLDJOINT" => "GOLDJOINT",
        "GOLDRINGCIGAR" => "GOLDRINGCIGAR",
        "CIGARXXL" => "CIGARXXL",
        "SHERLOCK" => "SHERLOCK",
        "DIAMONDCIG" => "DIAMONDCIG",
        "VAPEXXL" => "VAPEXXL",
        "GOLDPICK" => "GOLDPICK",
        "NOSESPRAY" => "NOSESPRAY",
        "HOSE" => "HOSE",
        "CIGARILLO" => "CIGARILLO",
        "ROLLIE" => "ROLLIE",
        "SLIM" => "SLIM",
        "FRUITVAPE" => "FRUITVAPE",
        "GRILLZ" => "GRILLZ",
        "CHEW" => "CHEW",
        "JOINT" => "JOINT",
        "CIGARETTE" => "CIGARETTE",
        "CIGAR" => "CIGAR",
        "PIPE" => "PIPE",
        "VAPE" | "NEONVAPE" => "VAPE",
        "TOOTHPICK" => "TOOTHPICK",
        _ => return None,
    })
}

/// Glut beim Ziehen bzw. Flackern: hellere Farben
fn ember_hot(item: &str) -> &'static [(char, char)] {
    match item {
        "JOINTXXL" | "GOLDJOINT" | "JOINT" => &[('+', '7'), ('-', '+')],
        "CIGAR" | "GOLDRINGCIGAR" | "CIGARXXL" | "SHERLOCK" | "DIAMONDCIG" | "CIGARETTE" | "SLIM" | "ROLLIE" | "CIGARILLO" => {
            &[('7', '8'), ('6', '7')]
        }
        _ => &[('R', 'i')],
    }
}

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// Umriss um ein kleines Bild (wie `smallOutline`)
fn small_outline(rows: &[String]) -> Vec<String> {
    let (h, w) = (rows.len() + 2, rows[0].chars().count() + 2);
    let src: Vec<Vec<char>> = rows.iter().map(|r| r.chars().collect()).collect();
    let g = |x: i32, y: i32| -> char {
        if x < 1 || y < 1 {
            return '.';
        }
        src.get(y as usize - 1).and_then(|r| r.get(x as usize - 1)).copied().unwrap_or('.')
    };
    let solid = |x: i32, y: i32| x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h && !matches!(g(x, y), '.' | 'X');
    (0..h as i32)
        .map(|y| {
            (0..w as i32)
                .map(|x| {
                    let c = g(x, y);
                    if c == '.' && (solid(x - 1, y) || solid(x + 1, y) || solid(x, y - 1) || solid(x, y + 1)) { 'X' } else { c }
                })
                .collect()
        })
        .collect()
}

/// Bett, Kissen und Decke passen sich der Breite der Figur an (wie `sized`)
fn sized(kind: &str, w: i32, p: i32) -> Vec<String> {
    let rows: Vec<String> = match kind {
        "bed" => {
            let (w2, post, h2) = (w + 10 * p, 2 * p, 7 * p);
            (0..h2)
                .map(|y| {
                    (0..w2)
                        .map(|x| {
                            let is_post = x < post || x >= w2 - post;
                            if y < 5 * p && is_post {
                                return if x == 0 || x == w2 - post { 'U' } else { 'u' };
                            }
                            if y < p {
                                return 'a';
                            }
                            if y < 2 * p {
                                return 'n';
                            }
                            if y < 4 * p {
                                return if y == 4 * p - 1 || (x + y) % (4 * p) < p { 'T' } else { 'S' };
                            }
                            if y < 5 * p {
                                return if y == 4 * p { 'U' } else { 'u' };
                            }
                            if (x >= p && x < 3 * p) || (x >= w2 - 3 * p && x < w2 - p) { 'u' } else { '.' }
                        })
                        .collect()
                })
                .collect()
        }
        "pillow" => {
            let (w2, h2) = (9 * p, 3 * p);
            (0..h2)
                .map(|y| {
                    (0..w2)
                        .map(|x| {
                            let nx = (x as f64 + 0.5) / w2 as f64 * 2.0 - 1.0;
                            let ny = (y as f64 + 0.5) / h2 as f64 * 2.0 - 1.0;
                            if nx * nx * nx * nx + ny * ny > 1.0 {
                                '.'
                            } else if ny > 0.35 || nx > 0.6 {
                                'n'
                            } else {
                                'a'
                            }
                        })
                        .collect()
                })
                .collect()
        }
        _ => {
            // Decke mit umgeschlagenem Rand und Karomuster
            let (w2, h2, r) = (w + 2 * p, 6 * p, p + 1);
            let half = (p >> 1).max(1);
            (0..h2)
                .map(|y| {
                    (0..w2)
                        .map(|x| {
                            let (xf, yf, rf) = (x as f64, y as f64, r as f64);
                            let dx = 0f64.max(rf - xf - 0.5).max(xf + 0.5 - (w2 - r) as f64);
                            let dy = 0f64.max(rf - yf - 0.5);
                            if dx * dx + dy * dy > rf * rf {
                                return '.';
                            }
                            if y >= h2 - p && (x / (2 * p)) % 2 == 1 && y >= h2 - half {
                                return '.';
                            }
                            if y < p {
                                return 'a';
                            }
                            if y < p + half {
                                return 'n';
                            }
                            if y >= 6 * p - half {
                                return 'T';
                            }
                            if ((x / (3 * p)) + (y - p) / (2 * p)) % 2 == 1 { 'T' } else { 'S' }
                        })
                        .collect()
                })
                .collect()
        }
    };
    small_outline(&rows)
}

/// Schal so breit wie die Figur an der Stelle (wie `fitWidth`)
fn fit_width(rows: &[String], w: i32, pm: i32) -> Vec<String> {
    let len = rows[0].chars().count() as i32;
    let add = js_round((w - len) as f64 / (4 * pm) as f64) as i32 * 4 * pm;
    if add <= 0 {
        return rows.to_vec();
    }
    rows.iter()
        .map(|r| {
            let c: Vec<char> = r.chars().collect();
            let piece: String = c[pm as usize..(5 * pm) as usize].iter().collect();
            let mut ins = String::new();
            while (ins.chars().count() as i32) < add {
                ins.push_str(&piece);
            }
            let ins: String = ins.chars().take(add as usize).collect();
            let head: String = c[..pm as usize].iter().collect();
            let tail: String = c[pm as usize..].iter().collect();
            head + &ins + &tail
        })
        .collect()
}

impl Painter<'_> {
    fn rows_of(&self, name: &str) -> Option<Vec<String>> {
        self.fig.props.get(name).map(|p| p.rows.clone())
    }

    /// weicher Bodenschatten unter einem Begleiter (wie `groundShadow`)
    fn ground_shadow(&mut self, col: i32, w: i32) {
        let pm = self.fig.pm.max(1) as f64;
        let (wf, width) = (w as f64, self.fig.width as f64);
        let cx = self.pad as f64 + if self.flip { width - col as f64 - wf / 2.0 } else { col as f64 + wf / 2.0 };
        let cy = self.pad as f64 + self.fig.height as f64 + 0.5;
        let (rx, ry) = (wf * 0.5, pm.max(1.5));
        const N: usize = 16;
        for y in (cy - ry).floor() as i32..(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..(cx + rx).ceil() as i32 {
                let mut hit = 0;
                for sy in 0..N {
                    for sx in 0..N {
                        let px = x as f64 + (sx as f64 + 0.5) / N as f64;
                        let py = y as f64 + (sy as f64 + 0.5) / N as f64;
                        let (dx, dy) = ((px - cx) / rx, (py - cy) / ry);
                        if dx * dx + dy * dy <= 1.0 {
                            hit += 1;
                        }
                    }
                }
                if hit > 0 {
                    self.out.blend(x, y, [20, 24, 40], 0.16 * hit as f64 / (N * N) as f64);
                }
            }
        }
    }

    /// Begleiter neben der Figur auf dem Boden
    fn at(&mut self, name: &str, map: &[(char, char)]) {
        let Some(p) = self.fig.props.get(name) else { return };
        let (w, h) = (p.rows[0].chars().count() as i32, p.rows.len() as i32);
        self.ground_shadow(self.fig.width as i32 + 1, w);
        self.prop(name, self.fig.width as i32 + 1, self.fig.height as i32 - h + 1, map);
    }

    /// kleines „z“ über einem schlafenden Begleiter
    fn buddy_z(&mut self, t: f64, col: i32, top: i32) {
        let pm = self.fig.pm.max(1);
        let k = (t % 1800.0) / 1800.0;
        let rows = self.fig.up(&["kkkk", "..k.", ".k..", "kkkk"]);
        self.paint(&rows, col + js_round(k * 3.0 * pm as f64) as i32, top - js_round(k * 5.0 * pm as f64) as i32 - 3 * pm, &[], None, false);
    }

    /// Schlauch (Shisha), durchhängend, mit Glanzlinie
    fn hose(&mut self, a: (i32, i32), b: (i32, i32), sag: f64) {
        let pm = self.fig.pm.max(1);
        let n = (((b.0 - a.0) as f64).hypot((b.1 - a.1) as f64) * 1.3).ceil().max(1.0) as i32;
        let tube = self.fig.up(&["k"]);
        let shine = strings(&["j"]);
        let pts: Vec<(i32, i32)> = (0..=n)
            .map(|i| {
                let k = i as f64 / n as f64;
                (
                    js_round(a.0 as f64 + (b.0 - a.0) as f64 * k) as i32,
                    js_round(a.1 as f64 + (b.1 - a.1) as f64 * k + (k * std::f64::consts::PI).sin() * sag) as i32,
                )
            })
            .collect();
        for &(x, y) in &pts {
            self.paint(&tube, x, y, &[], None, false);
        }
        if pm > 1 {
            for &(x, y) in &pts {
                self.paint(&shine, x + (pm >> 1), y, &[], None, false);
            }
        }
    }
}

/// hinter der Figur (Bett)
pub(super) fn behind(p: &mut Painter, s: &Scene) {
    if s.items.buddy != Some("BED") {
        return;
    }
    let (w, h, pm) = (p.fig.width as i32, p.fig.height as i32, p.fig.pm.max(1));
    let r = sized("bed", w, pm);
    let center = |rows: &[String]| js_round(w as f64 / 2.0 - rows[0].chars().count() as f64 / 2.0) as i32;
    let top = h + 1 - r.len() as i32;
    let x = center(&r);
    p.paint(&r, x, top, &[], None, true);
    if s.sleep {
        let pl = sized("pillow", 0, pm);
        p.paint(&pl, x + 2 * pm, top - pl.len() as i32 + 2 * pm, &[], None, true);
    }
}

/// über dem Körper, unter den Augen (Decke im Bett)
pub(super) fn under(p: &mut Painter, s: &Scene) {
    if s.items.buddy == Some("BED") && s.sleep {
        let (w, h, pm) = (p.fig.width as i32, p.fig.height as i32, p.fig.pm.max(1));
        let r = sized("blanket", w, pm);
        let x = js_round(w as f64 / 2.0 - r[0].chars().count() as f64 / 2.0) as i32;
        p.paint(&r, x, js_round(h as f64 * 0.55) as i32, &[], None, true);
    }
}

/// Begleiter neben der Figur (wie `drawSideBuddy`) und der Aschenbecher
pub(super) fn side(p: &mut Painter, s: &Scene) {
    let Some(item) = s.items.buddy else { return };
    let fig = p.fig;
    let (w, h, pm) = (fig.width as i32, fig.height as i32, fig.pm.max(1));
    let t = s.t;
    let asleep = s.sleep;
    let doing = |a: &str| s.action == Some(a);
    let hires = |n: &str| fig.flag_list("hires").iter().any(|k| k == n);
    let tall = |n: &str| fig.props.get(n).map_or(0, |r| r.rows.len() as i32);
    match item {
        "SHISHA" => {
            let (sw, sh) = p.prop_size("SHISHA");
            let top = h - sh + 1;
            p.ground_shadow(w + 1, sw);
            let map: &[(char, char)] = if (t / 800.0).floor() as i64 % 4 == 0 { &[('7', '8')] } else { &[] };
            p.prop("SHISHA", w + 1, top, map);
            p.hose((w + 8 * pm, top + 6 * pm), (w - 1, h - 2), 6.0);
        }
        "BONG" if !doing("bong") => p.at("BONG", &[]),
        "BUBBLETEA" if !doing("boba") => p.at("BUBBLETEA", &[]),
        "XMASTREE" => {
            let map: &[(char, char)] = match (t / 500.0).floor() as i64 % 3 {
                0 => &[('d', 'i'), ('b', 'd')],
                1 => &[('b', 'i'), ('d', 'b')],
                _ => &[],
            };
            p.at("XMASTREE", map);
        }
        "ORANGECAN" | "LIMECAN" | "BLACKCAN" | "ENERGYCAN" if !doing("energy") => p.at(item, &[]),
        "CAPY" => {
            let rows_h = tall("CAPY");
            let fine = hires("CAPY");
            let yawning = !asleep && t % 15000.0 < 1400.0;
            p.at("CAPY", if fine && (asleep || yawning) { &[('F', 'B'), ('G', 'B')] } else { &[] });
            if fine && yawning {
                let r = fig.up(&["kk", "kk"]);
                p.paint(&r, w + 1 + pm, h - rows_h + 1 + 5 * pm, &[], None, false);
            }
            if asleep {
                p.buddy_z(t, w + 1 + 5 * pm, h - rows_h + 1);
            } else if (t / 9000.0).floor() as i64 % 3 == 0 {
                let orange = fig.up(&[".yy.", "yQyy", ".yy."]);
                p.paint(&orange, w + 3 * pm, h - rows_h - pm, &[], None, false);
                if (t / 600.0).floor() as i64 % 2 == 1 {
                    let steam = fig.up(&["&"]);
                    p.paint(&steam, w + 8 * pm, h - rows_h - (2 + (t / 300.0).floor() as i32 % 3) * pm, &[], None, false);
                }
            }
        }
        b if NEW_BUDDIES.contains(&b) => {
            let (bw, bh) = p.prop_size(b);
            let k = (t % 6000.0) / 6000.0;
            let extra = if asleep {
                0
            } else if b == "FROG" && k < 0.08 {
                js_round((k / 0.08 * std::f64::consts::PI).sin() * 3.0 * pm as f64) as i32
            } else if b == "RUBBERDUCK" {
                js_round(((t / 500.0).sin() + 1.0) * 0.5 * pm as f64) as i32
            } else {
                0
            };
            let dx = match b {
                "PENGUIN" if !asleep => js_round((t / 700.0).sin() * pm as f64) as i32,
                "SNAIL" if !asleep => js_round((t / 4000.0).sin() * 2.0 * pm as f64) as i32,
                _ => 0,
            };
            p.ground_shadow(w + 1, bw);
            p.prop(b, w + 1 + dx, h - bh + 1 - extra, &[]);
            if asleep {
                p.buddy_z(t, w + 1 + bw - 2 * pm, h - bh + 1);
            }
        }
        "MINITEDDY" => {
            if asleep {
                // Teddy kippt um, wenn die Figur schläft
                if let Some(pr) = fig.props.get("MINITEDDY") {
                    let src: Vec<Vec<char>> = pr.rows.iter().map(|r| r.chars().collect()).collect();
                    let (rh, rw) = (src.len(), src[0].len());
                    let rot: Vec<String> = (0..rw).map(|y| (0..rh).map(|x| src[rh - 1 - x][y]).collect()).collect();
                    p.ground_shadow(w + 1, rot[0].chars().count() as i32);
                    p.paint(&rot, w + 1, h - rot.len() as i32 + 1, &[], pr.pal.as_ref(), true);
                }
            } else {
                p.at("MINITEDDY", &[]);
            }
        }
        "GOLDBARS" => p.at("GOLDBARS", if (t / 400.0).floor() as i64 % 5 == 0 { &[('i', 'I')] } else { &[] }),
        "FRIDGE" => p.at(if doing("fridge") { "FRIDGE_OPEN" } else { "FRIDGE" }, &[]),
        "FIREPLACE" => {
            let top = h - tall("FIREPLACE") + 1;
            p.at("FIREPLACE", &[]);
            let flames: [&[&str]; 3] = [&["..8.8..", ".87878.", "7777777"], &[".8..8..", ".878788", "7777777"], &["..8..8.", "8787878", "7777777"]];
            let rows = fig.up(flames[(t / 140.0).floor() as usize % 3]);
            p.paint(&rows, w + 1 + 3 * pm, top + 5 * pm, &[], None, false);
        }
        "CAT" => {
            let ch = tall("CAT");
            if hires("CAT") {
                p.at("CAT", if asleep { &[('H', 'C'), ('G', 'C'), ('A', 'E')] } else { &[] });
                if asleep {
                    p.buddy_z(t, w + 1 + 8 * pm, h - ch + 1);
                }
            } else if asleep {
                // eingerollt: flacher (ohne Licht und eigene Farben wie in Electron)
                if let Some(rows) = p.rows_of("CAT") {
                    let cut = js_round(rows.len() as f64 * 0.25) as usize;
                    let rows = rows[cut..].to_vec();
                    p.ground_shadow(w + 1, rows[0].chars().count() as i32);
                    p.paint(&rows, w + 1, h - rows.len() as i32 + 1, &[], None, false);
                }
            } else {
                p.at("CAT", &[]);
            }
        }
        "SNUSCAN" => p.at(if doing("snus") { "SNUSCAN_OPEN" } else { "SNUSCAN" }, &[]),
        "CIGPACK" => p.at(if doing("relight") && s.since < 1400.0 { "CIGPACK_OPEN" } else { "CIGPACK" }, &[]),
        "ZIPPO" => {
            let map: &[(char, char)] = if s.zippo_open && (t / 90.0).floor() as i64 % 2 == 1 { &[('8', '7'), ('7', '8')] } else { &[] };
            p.at(if s.zippo_open { "ZIPPO_OPEN" } else { "ZIPPO" }, map);
        }
        _ => {}
    }
    if item == "ASHTRAY" {
        let ty = h - tall("ASHTRAY") + 1;
        p.prop("ASHTRAY", w + 1, ty, &[]);
        let spots = [(2, 0), (5, -1), (3, -1), (6, 0), (1, -1)];
        for (sx, sy) in spots.iter().take((s.items.butts as usize).min(5)) {
            p.prop("BUTT", w + 1 + sx * pm, ty + sy * pm, &[]);
        }
    }
}

/// Drink in der Hand
pub(super) fn hand(p: &mut Painter, s: &Scene, mug: (i32, i32), frame: &str) {
    if s.items.hand != Some("DRINK") || s.sleep {
        return;
    }
    let pm = p.fig.pm.max(1);
    let sip = s.action == Some("drink") && frame == "sip";
    let fine = p.fig.flag_list("hires").iter().any(|k| k == "DRINK");
    let map: &[(char, char)] = if !fine && (s.t / 500.0).floor() as i64 % 6 == 0 { &[('C', 'a')] } else { &[] };
    p.prop("DRINK", mug.0 + pm, mug.1 + pm - if sip { 4 * pm } else { 0 }, map);
}

/// Bong, Dose oder Bubble-Tea in der Hand (beim Schlürfen an den Mund)
pub(super) fn sip(p: &mut Painter, s: &Scene, mug: (i32, i32), frame: &str) {
    let Some(action) = s.action.filter(|a| matches!(*a, "bong" | "energy" | "boba")) else { return };
    if p.fig.anchor("mug").is_none() {
        return;
    }
    let pm = p.fig.pm.max(1);
    let name = match action {
        "bong" => "BONG",
        "boba" => "BUBBLETEA",
        _ => s.items.buddy.filter(|c| matches!(*c, "ORANGECAN" | "LIMECAN" | "BLACKCAN")).unwrap_or("ENERGYCAN"),
    };
    let (w, h) = p.prop_size(name);
    let lift = if frame == "sip" { 3 * pm } else { 0 };
    let map: &[(char, char)] = if action == "bong" && frame == "sip" { &[('R', '7')] } else { &[] };
    p.prop(name, mug.0 + 8 * pm - w, mug.1 - lift - if h > 10 * pm { 4 * pm } else { 0 }, map);
}

/// Hals, Mund und Kopf (nach den Aktions-Teilen)
pub(super) fn head(p: &mut Painter, s: &Scene, frame: &str, off_y: i32) {
    let fig = p.fig;
    let (w, h, pm) = (fig.width as i32, fig.height as i32, fig.pm.max(1));
    let t = s.t;
    // Hals: mittig unter den Augen
    if let Some(item) = s.items.hals.filter(|i| fig.props.contains_key(*i)) {
        let eh = fig.eye.pattern.len() as i32;
        let low = fig.eye.positions.iter().map(|p| p[1]).max().unwrap_or(0);
        let y = low + eh + js_round(eh as f64 * 0.7) as i32 + off_y;
        let pr = &fig.props[item];
        let rows = if item == "SCARF" {
            let idle = fig.frames.get("idle").cloned().unwrap_or_default();
            let line: Vec<char> =
                idle.get(((y - off_y).max(0) + pm).min(idle.len() as i32 - 1).max(0) as usize).map(|l| l.chars().collect()).unwrap_or_default();
            let first = line.iter().position(|c| *c != '.');
            let last = line.iter().rposition(|c| *c != '.');
            let fw = match (first, last) {
                (Some(a), Some(b)) => (b - a + 1) as i32 + 2 * pm,
                _ => 0,
            };
            fit_width(&pr.rows, fw, pm)
        } else {
            pr.rows.clone()
        };
        let x = js_round(w as f64 / 2.0 - rows[0].chars().count() as f64 / 2.0) as i32;
        p.paint(&rows, x, y, &[], pr.pal.as_ref(), true);
    }
    let rows = fig.frames.get(frame).or_else(|| fig.frames.get("idle")).cloned().unwrap_or_default();
    super::saison::items(p, s, &rows, off_y);
    mouth(p, s, frame, off_y);
    super::saison::glasses(p, s, off_y);
    // Hut: an Mitte und Unterkante ausrichten (Blumenkranz ist kein Zubehör-Bild)
    let hat = s.items.hat.filter(|i| fig.props.contains_key(*i) || *i == "WREATH");
    if let (Some(hat), Some((hx, hy))) = (hat, fig.anchor("hat")) {
        if hat == "WREATH" {
            let rows = fig.up(&super::saison::WREATH);
            let rw = rows[0].chars().count() as i32;
            p.paint(&rows, hx - rw / 2, hy - rows.len() as i32 + 1 + off_y, &[], None, false);
        } else {
            let (hw, hh) = p.prop_size(hat);
            p.prop(hat, hx - hw / 2, hy - hh + 1 + off_y, &[]);
        }
    }
    super::saison::after_hat(p, s, off_y, hat.is_some());
    let _ = (h, t);
}

fn mouth(p: &mut Painter, s: &Scene, frame: &str, off_y: i32) {
    let fig = p.fig;
    let (w, h, pm) = (fig.width as i32, fig.height as i32, fig.pm.max(1));
    let t = s.t;
    let Some((mx, my)) = fig.anchor("mouth") else { return };
    if s.sleep {
        return;
    }
    let item = s.items.mouth.unwrap_or("");
    // Teile, die sich nur am Mund zeigen
    if item == "GRILLZ" && (s.grin || GRIN_FRAMES.contains(&frame)) {
        let map: &[(char, char)] = if (t / 300.0).floor() as i64 % 3 == 0 { &[('i', 'I'), ('I', 'i')] } else { &[] };
        p.prop("GRILLZ", mx - 3 * pm, my + off_y, map);
    }
    if s.snus {
        // Beutel unter der Lippe
        let pouch = fig.up(&["hhhh", "wwww"]);
        p.paint(&pouch, mx - 3 * pm, my - 2 * pm + off_y, &[], None, false);
    }
    if item == "HOSE" {
        let piece = fig.up(&["jj"]);
        p.paint(&piece, mx, my - pm + off_y, &[], None, false);
        p.hose((mx + 2 * pm, my - pm + off_y), (w + 4 * pm, h - pm + off_y), 4.0 * pm as f64);
    }
    let Some(art) = mouth_art(item) else { return };
    if matches!(art, "GRILLZ" | "CHEW" | "HOSE") || s.action == Some("eat") {
        return;
    }
    let using = s.mouth_use;
    let pulling = using >= AT_MOUTH.0 && using < AT_MOUTH.1;
    let hand = fig.anchor("hand");
    let at_mouth = hand.is_none() || !HELD.contains(&item) || pulling;
    let pos = match (at_mouth, item) {
        (true, "NOSESPRAY") => (mx - 3, my - 5), // an die Nase
        (true, _) => (mx, my),
        _ => hand.unwrap_or((mx, my)),
    };
    if at_mouth && s.beak {
        return;
    }
    let mut rows_name = mouth_rows_name(fig, item, s.items.cig_left).unwrap_or_default();
    // Ausdrücken und neu anzünden
    if s.action == Some("relight") {
        let since = s.since;
        if since < 700.0 {
            rows_name = cig_name(fig, 1);
        } else if since < 1400.0 {
            return;
        } else {
            let rows = cig_name(fig, 9);
            let lit = since > 1900.0;
            let map: &[(char, char)] = if lit { &[('7', '8')] } else { &[('7', '4'), ('6', '4'), ('5', '4')] };
            p.prop(&rows, mx, my + off_y - pm, map);
            if since < 2500.0 {
                let ec = fig.props.get(&rows).map_or(6, |r| ember_cell(&r.rows).0);
                let (lx, ly) = (mx + ec - pm, my + off_y + pm);
                p.prop("LIGHTER", lx, ly, &[]);
                let flame = fig.up(if (t / 90.0).floor() as i64 % 2 == 1 { &[".8.", "878"] } else { &["8..", ".87"] });
                p.paint(&flame, lx + pm, ly - pm, &[], None, false);
            }
            return;
        }
    }
    let mut map: Vec<(char, char)> = Vec::new();
    if SMOKES.contains(&item) && (pulling || (t / 700.0).floor() as i64 % 5 == 0) {
        map = ember_hot(item).to_vec();
    }
    if VAPES.contains(&item) {
        const LED: [char; 5] = ['b', 'p', 'V', 'i', 'C'];
        let led = match item {
            "NEONVAPE" => LED[(t / 250.0).floor() as usize % 5],
            "FRUITVAPE" => {
                if pulling {
                    'a'
                } else {
                    'g'
                }
            }
            _ => {
                if pulling {
                    'a'
                } else {
                    'b'
                }
            }
        };
        map = vec![('b', if pulling { 'a' } else { led })];
    }
    let dy =
        if item == "TOOTHPICK" || item == "GOLDPICK" { (if using >= 0.0 { (t / 90.0).floor() } else { (t / 1400.0).floor() }) as i32 % 2 } else { 0 };
    p.prop(&rows_name, pos.0, pos.1 + if at_mouth { off_y } else { 0 } - pm + dy * pm, &map);
}

/// so lange ist die Hand am Mund (ms nach Beginn des Benutzens)
pub const AT_MOUTH: (f64, f64) = (250.0, 1150.0);

/// hält das Teil in der Hand (zum Ziehen an den Mund)
pub fn zubehoer_held(item: &str) -> bool {
    HELD.contains(&item)
}

fn cig_name(fig: &crate::sprites::Figure, n: i32) -> String {
    let n = n.clamp(1, 9);
    if fig.props.contains_key(&format!("CIG{n}")) { format!("CIG{n}") } else { format!("CIG{n}_") }
}

/// Bild des Mund-Teils (die Zigarette wird mit der Zeit kürzer)
pub fn mouth_rows_name(fig: &crate::sprites::Figure, item: &str, cig_left: f64) -> Option<String> {
    if item == "CIGARETTE" {
        return Some(cig_name(fig, cig_left.ceil() as i32));
    }
    mouth_art(item).map(String::from)
}

/// wo im Bild die Glut sitzt (am weitesten rechts, dann oben)
pub fn ember_cell(rows: &[String]) -> (i32, i32) {
    let mut best: Option<(i32, i32)> = None;
    for (r, line) in rows.iter().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            if matches!(ch, '7' | '+' | 'R' | 'b') {
                let (c, r) = (c as i32, r as i32);
                if best.is_none_or(|(bc, br)| c > bc || (c == bc && r < br)) {
                    best = Some((c, r));
                }
            }
        }
    }
    best.unwrap_or((rows.first().map_or(1, |l| l.chars().count()) as i32 - 1, 0))
}

/// rote Augen (nach dem Joint, nur in der müden Pose) und Heißhunger-Blase mit Keks
pub(super) fn extras(p: &mut Painter, s: &Scene, frame: &str, off_y: i32) {
    let fig = p.fig;
    let pm = fig.pm.max(1);
    if s.stoned && frame == "sleepy" {
        let w = fig.eye.pattern.first().map_or(0, |l| l.chars().count());
        let eh = fig.eye.pattern.len() as i32;
        let row = vec!["+".repeat(w)];
        for pos in fig.eye.positions.clone() {
            p.paint(&row, pos[0], pos[1] + (eh - 2).max(0) + off_y, &[], None, false);
        }
    }
    if s.munchies && !s.sleep {
        if let Some((bx, by)) = fig.anchor("idea") {
            let bob = js_round((s.t / 400.0).sin()) as i32 * pm;
            let thought = fig.up(&[
                "..aaaaaaa..",
                ".aaaaaaaaa.",
                "aaaaaaaaaaa",
                "aaaaaaaaaaa",
                "aaaaaaaaaaa",
                "aaaaaaaaaaa",
                ".aaaaaaaaa.",
                "..aaaaaaa..",
                ".a.........",
                "a..........",
            ]);
            p.paint(&thought, bx - 2 * pm, by - pm + bob, &[], None, false);
            p.prop("COOKIE", bx - pm, by + bob, &[]);
        }
    }
}

/// Gold-Variante: alle Farben nach Helligkeit in Gold (Glut, Lichter und Umriss bleiben)
pub fn goldify(hex: &str) -> String {
    let Some(c) = crate::sprites::hex(hex) else { return hex.to_string() };
    let l = (c[0] as f64 * 0.3 + c[1] as f64 * 0.59 + c[2] as f64 * 0.11) / 255.0;
    let stops: [(f64, [f64; 3]); 3] = [(0.0, [106.0, 74.0, 12.0]), (0.5, [216.0, 160.0, 48.0]), (1.0, [255.0, 242.0, 176.0])];
    let v = (0.22 + l * 0.9).min(1.0);
    let (a, b) = if v < 0.5 { (stops[0], stops[1]) } else { (stops[1], stops[2]) };
    let k = (v - a.0) / (b.0 - a.0);
    let ch = |i: usize| js_round(a.1[i] + (b.1[i] - a.1[i]) * k) as u8;
    format!("#{:02x}{:02x}{:02x}", ch(0), ch(1), ch(2))
}

/// Gold-Teile umfärben (eigene Farben des Teils, sonst die Zubehör-Farben)
pub fn apply_gold(fig: &mut crate::sprites::Figure, keys: &[String]) {
    const KEEP: &str = "45678+-bdX x.";
    for key in keys {
        let Some(prop) = fig.props.get(key) else { continue };
        let mut out = std::collections::HashMap::new();
        for line in &prop.rows {
            for ch in line.chars() {
                let k = ch.to_string();
                if KEEP.contains(ch) || out.contains_key(&k) {
                    continue;
                }
                if let Some(c) = prop.pal.as_ref().and_then(|p| p.get(&k)).or_else(|| fig.prop_palette.get(&k)) {
                    out.insert(k, goldify(c));
                }
            }
        }
        if let Some(prop) = fig.props.get_mut(key) {
            prop.pal = Some(out);
        }
    }
}

/// alle Teile: (Name, Anzeige, Platz, selten)
pub const ITEMS: &[(&str, &str, &str, bool)] = &[
    ("CROWN", "Krone", "kopf", false),
    ("CIGARETTE", "Zigarette", "mund", false),
    ("JOINT", "Joint", "mund", false),
    ("CIGAR", "Zigarre", "mund", false),
    ("PIPE", "Pfeife", "mund", false),
    ("VAPE", "Vape", "mund", false),
    ("TOOTHPICK", "Zahnstocher", "mund", false),
    ("CIGARILLO", "Zigarillo", "mund", false),
    ("ROLLIE", "Selbstgedrehte", "mund", false),
    ("SLIM", "Slim-Zigarette", "mund", false),
    ("FRUITVAPE", "Bunte Einweg-Vape", "mund", false),
    ("GRILLZ", "Grillz (Goldzähne)", "mund", false),
    ("SHERLOCK", "Sherlock-Pfeife", "mund", false),
    ("VAPEXXL", "XXL-Vape", "mund", false),
    ("NOSESPRAY", "Nasenspray", "mund", false),
    ("HOSE", "Shisha-Schlauch", "mund", false),
    ("BUBBLETEA", "Bubble-Tea", "begleiter", false),
    ("BED", "Mini-Bett", "begleiter", false),
    ("MINITEDDY", "Mini-Teddy", "begleiter", false),
    ("FIREPLACE", "Kamin", "begleiter", false),
    ("FRIDGE", "Mini-Kühlschrank", "begleiter", false),
    ("XMASTREE", "Mini-Weihnachtsbaum", "begleiter", false),
    ("DRINK", "Drink mit Eis", "hand", false),
    ("SCARF", "Schal", "hals", false),
    ("GOLDCHAIN", "Goldkette ✦", "hals", true),
    ("CAT", "Mini-Katze", "begleiter", false),
    ("CAPY", "Capybara", "begleiter", false),
    ("ASHTRAY", "Aschenbecher", "begleiter", false),
    ("SHISHA", "Mini-Shisha", "begleiter", false),
    ("BONG", "Mini-Bong", "begleiter", false),
    ("ENERGYCAN", "Energydose", "begleiter", false),
    ("SNUSCAN", "Snus-Dose", "begleiter", false),
    ("CIGPACK", "Kippenschachtel", "begleiter", false),
    ("ZIPPO", "Sturmfeuerzeug", "begleiter", false),
    ("WIZARD", "Zauberhut", "kopf", false),
    ("FLOWERCROWN", "Blumenkranz", "kopf", false),
    ("TIARA", "Diadem ✦", "kopf", true),
    ("PEARLS", "Perlenkette", "hals", false),
    ("LEI", "Blumenkette", "hals", false),
    ("PENGUIN", "Mini-Pinguin", "begleiter", false),
    ("FROG", "Mini-Frosch", "begleiter", false),
    ("FISHBOWL", "Goldfisch im Glas", "begleiter", false),
    ("RUBBERDUCK", "Quietscheente", "begleiter", false),
    ("FLYCAP", "Pilzhut", "kopf", false),
    ("CHEFHAT", "Kochmütze", "kopf", false),
    ("ANTLERS", "Rentiergeweih", "kopf", false),
    ("BELLCOLLAR", "Glöckchen-Halsband", "hals", false),
    ("OWL", "Mini-Eule ✦", "begleiter", true),
    ("SNAIL", "Schnecke", "begleiter", false),
    ("MINISNOWMAN", "Mini-Schneemann", "begleiter", false),
    ("GOLDDUST", "Goldstaub", "effekt", false),
    ("GLITTER", "Glitzer-Funkeln", "effekt", false),
    ("SNOWAROUND", "Schneeflocken", "effekt", false),
    ("BREATH", "Warmer Atem", "effekt", false),
    ("COZYGLOW", "Kuschel-Schimmer", "effekt", false),
    ("STARCIRCLE", "Sternenkreis", "effekt", false),
    ("BOKEH", "Lichtkugeln", "effekt", false),
    ("FROSTFLOOR", "Frost-Glitzer", "effekt", false),
    ("GOLDSHADOW", "Goldener Schatten", "effekt", false),
    ("RINGPRO", "Rauchring-Profi", "effekt", false),
    ("GOLDCROWN", "Goldkrone ✦", "kopf", true),
    ("SIMPLECROWN", "Schlichte Goldkrone ✦", "kopf", true),
    ("JOINTCROWN", "Joint-Krone ✦", "kopf", true),
    ("ORANGECAN", "Orangen-Dose (legendär) ✦", "begleiter", true),
    ("BLACKCAN", "Schwarze Energydose ✦", "begleiter", true),
    ("LIMECAN", "Limetten-Dose (legendär) ✦", "begleiter", true),
    ("NEONVAPE", "Neon-Vape ✦", "mund", true),
    ("JOINTXXL", "XXL-Joint ✦", "mund", true),
    ("GOLDJOINT", "Joint mit Goldpapier ✦", "mund", true),
    ("GOLDRINGCIGAR", "Zigarre mit Goldring ✦", "mund", true),
    ("CIGARXXL", "Zigarre XXL ✦", "mund", true),
    ("DIAMONDCIG", "Diamant-Zigarette ✦", "mund", true),
    ("GOLDPICK", "Goldener Zahnstocher ✦", "mund", true),
    ("GOLDBARS", "Goldbarren ✦", "begleiter", true),
    ("FIREAURA", "Flammen-Aura ✦", "effekt", true),
    ("SMOKEAURA", "Rauch-Aura ✦", "effekt", true),
    ("GOLDOUTLINE", "Gold-Umriss ✦", "effekt", true),
    ("DIAMOND", "Diamant-Funkeln ✦", "effekt", true),
    ("AURORA", "Polarlicht ✦", "effekt", true),
    ("CRYSTALS", "Kristall-Splitter ✦", "effekt", true),
];

/// Teil aus den Einstellungen (nur bekannte Namen)
pub fn item(name: &str) -> Option<&'static str> {
    ITEMS.iter().find(|i| i.0 == name).map(|i| i.0)
}
