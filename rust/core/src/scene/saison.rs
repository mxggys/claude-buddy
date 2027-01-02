//! Feiertage, Saison-Teile, Uhrzeit-Outfits, Wetter-Teile und Abendlicht im Figurbild
//! (wie `drawSeason`, `activeHat`, `daylight` in Electron).

use super::{Painter, Scene, js_round};

/// Was zur Jahres- und Tageszeit dazukommt (berechnet die Figur, gemalt wird hier)
#[derive(Clone, Debug, Default)]
pub struct Season {
    /// Lichterkette über dem Bauch
    pub lights: bool,
    /// Wunderkerze in der Hand
    pub sparkler: bool,
    /// Sonnenblume im Topf
    pub sunflower: bool,
    /// morgens Kaffee in der Hand
    pub morning_mug: bool,
    /// Laterne am Abend (im November die bunte Martinslaterne)
    pub lantern: bool,
    pub martin: bool,
    /// Nachttischlampe neben dem Bett
    pub lamp: bool,
    /// wie dunkel die Nacht ist (0…1): mit Laterne wird die Tönung wärmer
    pub night: f64,
    /// Osterei, Sonnenbrille, Schneehaube
    pub egg: bool,
    pub glasses: bool,
    pub snowcap: bool,
    /// nass (Regen) und durchgefroren (Schnee, Kälte), je 0…1
    pub wet: f64,
    pub frost: f64,
}

pub const WREATH: [&str; 3] = [".g.a.i.g.", "gIgaIaiIg", "VVVVVVVVV"];
const SPARKLER: [&str; 9] = ["..I..", ".III.", "..I..", "..j..", "..j..", "..j..", "..j..", "..j..", "..j.."];
const SUNFLOWER: [&str; 17] = [
    ".i.iIi.i.",
    ".iIiIiIi.",
    "iIiQQQiIi",
    ".iQQ_QQi.",
    "iIiQQQiIi",
    ".iIiIiIi.",
    ".i.iIi.i.",
    "....V....",
    ".VV.V....",
    "..VVV....",
    "....V.VV.",
    "....VVV..",
    "....V....",
    ".XXXXXXX.",
    ".XyyyyyX.",
    "..XyyyX..",
    "..XXXXX..",
];
const LANTERN: [&str; 10] = ["...X...", "..XXX..", ".XXXXX.", ".XiIiX.", ".XIIIX.", ".XIIIX.", ".XiIiX.", ".XiiiX.", ".XXXXX.", "..XXX.."];
const MARTIN: [&str; 10] =
    ["....X....", "....X....", "..XXXXX..", ".XyyyyyX.", "XyyiIiyyX", "XyiIIIiyX", "XyyiIiyyX", "XQQQQQQQX", ".XQQQQQX.", "..XXXXX.."];
const LIGHT_COLORS: [[u8; 3]; 5] = [[0xff, 0x4a, 0x4a], [0xff, 0xd2, 0x3a], [0x4a, 0xd1, 0x6a], [0x4a, 0xa8, 0xff], [0xff, 0x7a, 0xd9]];

/// Punkt neben der Körperkante auf Handhöhe (wie `handSpot`): dort hält sie Dinge
pub(super) fn hand_spot(fig: &crate::sprites::Figure, w: i32, h: i32) -> (i32, i32) {
    let pm = fig.pm.max(1);
    let mug = fig.anchor("mug").unwrap_or((-9, js_round(fig.height as f64 * 0.45) as i32));
    let idle = fig.frames.get("idle").cloned().unwrap_or_default();
    let y = (mug.1 + pm + js_round(h as f64 / 2.0) as i32).min(idle.len() as i32 - 1);
    let edge = idle.get(y.max(0) as usize).and_then(|l| l.chars().position(|c| c != '.'));
    (edge.map_or(mug.0 + pm, |e| e as i32 - w + 2 * pm), mug.1 + pm)
}

/// Spitze der Wunderkerze im Figurraster (ungespiegelt): dort sprühen die Funken
pub fn sparkler_tip(fig: &crate::sprites::Figure) -> (i32, i32) {
    let rows = fig.up(&SPARKLER);
    let (w, h) = (rows[0].chars().count() as i32, rows.len() as i32);
    let (hx, hy) = hand_spot(fig, w, h);
    let top = hy - h + 4 * fig.pm.max(1);
    (hx + w / 2, top + fig.pm.max(1))
}

/// Lichterkette, Wunderkerze, Sonnenblume, Morgenkaffee (nach dem Hals-Teil)
pub(super) fn items(p: &mut Painter, s: &Scene, frame: &[String], off_y: i32) {
    let fig = p.fig;
    let (w, h, pm) = (fig.width as i32, fig.height as i32, fig.pm.max(1));
    let t = s.t;
    let se = &s.season;
    if se.lights && s.items.hals.is_none() && !s.sleep {
        fairy_lights(p, s, frame, off_y);
    }
    if se.sparkler && !s.sleep && s.action.is_none() {
        let rows = fig.up(&SPARKLER);
        let (rw, rh) = (rows[0].chars().count() as i32, rows.len() as i32);
        let (hx, hy) = hand_spot(fig, rw, rh);
        let map: &[(char, char)] = if (t / 90.0).floor() as i64 % 2 == 1 { &[] } else { &[('I', 'i')] };
        p.paint(&rows, hx, hy - rh + 4 * pm, map, None, false);
    }
    if se.sunflower && s.items.buddy.is_none() {
        let rows = fig.up(&SUNFLOWER);
        p.paint(&rows, w + pm, h - SUNFLOWER.len() as i32 * pm + 1, &[], None, false);
    }
    if se.morning_mug && fig.id != "mokka" && fig.props.contains_key("MUG") {
        if let Some((mx, my)) = fig.anchor("mug") {
            let mug = fig.flag_list("mug");
            let map: Vec<(char, char)> = match (mug.first().and_then(|m| m.chars().next()), mug.get(1).and_then(|m| m.chars().next())) {
                (Some(a), Some(b)) => vec![('=', a), ('#', b)],
                _ => vec![],
            };
            p.prop("MUG", mx, my, &map);
            let steam = fig.up(&["&"]);
            for i in 0..2 {
                let k = (t / 420.0 + i as f64 * 2.1) % 4.2;
                if k < 3.4 {
                    p.paint(&steam, mx + (2 + i * 3) * pm, my - (1 + (k * 1.5).floor() as i32) * pm, &[], None, false);
                }
            }
        }
    }
}

/// Lichterkette: hängt im Bogen über den Bauch, die Lämpchen blinken nacheinander (wie `drawFairyLights`)
fn fairy_lights(p: &mut Painter, s: &Scene, frame: &[String], off_y: i32) {
    let fig = p.fig;
    let (w, pm) = (fig.width as i32, fig.pm.max(1));
    let eh = fig.eye.pattern.len() as i32;
    let low = fig.eye.positions.iter().map(|q| q[1]).max().unwrap_or(0);
    let y0 = low + eh + js_round(eh as f64 * 1.1) as i32 + off_y;
    let line: Vec<char> = frame.get(y0.clamp(0, frame.len() as i32 - 1) as usize).map(|l| l.chars().collect()).unwrap_or_default();
    let (Some(first), Some(last)) = (line.iter().position(|c| *c != '.'), line.iter().rposition(|c| *c != '.')) else { return };
    let (first, last) = (first as i32, last as i32);
    if last - first < 6 * pm {
        return;
    }
    let sag = 2.max(js_round((last - first) as f64 * 0.12) as i32);
    let pts: Vec<(i32, i32)> = (first + pm..=last - pm)
        .map(|x| {
            let k = (x - first) as f64 / (last - first) as f64;
            (x, y0 + js_round((k * std::f64::consts::PI).sin() * sag as f64) as i32)
        })
        .collect();
    let pad = p.pad;
    let col = |x: i32| pad + if s.flip { w - 1 - x } else { x };
    for &(x, y) in &pts {
        p.out.fill(col(x), pad + y, 1, 1.max(pm >> 1), [0x2d, 0x3a, 0x2a], 1.0);
    }
    let step = 3.max(3 * pm) as usize;
    let tick = (s.t / 450.0).floor() as i64;
    let q = 2.max(pm + 1);
    for (n, &(x, y)) in pts.iter().step_by(step).enumerate() {
        let on = !s.fx || (n as i64 + tick) % 3 != 0;
        let rgb = if on { LIGHT_COLORS[n % LIGHT_COLORS.len()] } else { [0x5a, 0x5a, 0x60] };
        let x0 = if s.flip { pad + w - 1 - x - q + 1 } else { pad + x };
        p.out.fill(x0 - (q >> 1) + 1, pad + y + 1, q, q, rgb, 1.0);
    }
}

/// Sonnenbrille bei Sonne (vor dem Hut)
pub(super) fn glasses(p: &mut Painter, s: &Scene, off_y: i32) {
    if s.season.glasses && !s.sleep {
        if let Some((gx, gy)) = p.fig.anchor("glasses") {
            p.prop("GLASSES", gx, gy + off_y, &[]);
        }
    }
}

/// nach dem Hut: Schneehaube (nur ohne Hut)
pub(super) fn after_hat(p: &mut Painter, s: &Scene, off_y: i32, hat: bool) {
    let fig = p.fig;
    let pm = fig.pm.max(1);
    if !hat && s.season.snowcap {
        if let Some((hx, hy)) = fig.anchor("hat") {
            p.prop("SNOWCAP", hx - 3 * pm, hy - pm + off_y, &[]);
        }
    }
}

/// Osterei neben der Figur
pub(super) fn egg(p: &mut Painter, s: &Scene) {
    if s.season.egg {
        let pm = p.fig.pm.max(1);
        p.prop("EGG", -7 * pm, p.fig.height as i32 - 6 * pm, &[]);
    }
}

/// Laterne, Tönung nach Tageszeit, warmer Schein (wie `daylight`)
pub(super) fn daylight(p: &mut Painter, s: &Scene) {
    if !s.fx {
        return;
    }
    let fig = p.fig;
    let (w, h, pm) = (fig.width as i32, fig.height as i32, fig.pm.max(1));
    let se = &s.season;
    let lantern = se.lantern;
    if s.tint.is_none() && !lantern {
        return;
    }
    let lrows: &[&str] = if se.martin { &MARTIN } else { &LANTERN };
    let lw = lrows[0].len() as i32;
    let lan_col = -(lw + 3) * pm;
    if lantern {
        let rows = fig.up(lrows);
        let map: &[(char, char)] = if (s.t / 700.0).floor() as i64 % 5 == 0 { &[('I', 'i')] } else { &[] };
        p.paint(&rows, lan_col, h - lrows.len() as i32 * pm + 1, map, None, false);
    }
    // Tönung nur auf schon gemalte Punkte (source-atop)
    if let Some((rgb, a)) = s.tint {
        let (rgb, a) = if lantern && se.night > 0.0 { ([40, 44, 100], 0.11 * se.night) } else { (rgb, a) };
        atop(&mut p.out, |_| (rgb, a));
    }
    let pad = p.pad;
    let t = s.t;
    let glow = |out: &mut crate::canvas::Canvas, col: i32, cols: i32, r: f64, a: f64, atop_rows: i32| {
        let mid = col as f64 + cols as f64 * pm as f64 / 2.0;
        let cx = pad as f64 + if s.flip { w as f64 - 1.0 - mid } else { mid };
        let cy = (pad + h - atop_rows * pm) as f64;
        lighter_glow(out, cx, cy, r, a + 0.05 * (t / 700.0).sin());
    };
    if lantern {
        let r = (10.0 * pm as f64).min(pad as f64 + lan_col as f64 + (lw as f64 / 2.0 - 1.0) * pm as f64);
        glow(&mut p.out, lan_col, lw, r, 0.3, 5);
        // warmer Schimmer auf der Seite, die zur Laterne zeigt
        let (x0, x1) = if s.flip { (pad as f64 + w as f64, pad as f64 + w as f64 * 0.4) } else { (pad as f64, pad as f64 + w as f64 * 0.6) };
        atop(&mut p.out, |x| {
            let k = ((x as f64 + 0.5 - x0) / (x1 - x0)).clamp(0.0, 1.0);
            ([255, 170, 80], 0.22 * (1.0 - k))
        });
    }
}

/// Farbe über alle schon gemalten Punkte legen (source-atop), Deckkraft bleibt
/// Nass- und Kälte-Look auf dem Körper (vor dem Zubehör gemalt): Reif auf der Oberkante mit Glitzern,
/// kühle Tönung; nass dunkler mit Glanzkante und Tropfen, die langsam herunterlaufen
pub(super) fn weather_look(out: &mut crate::canvas::Canvas, s: &super::Scene, pm: i32) {
    let (wet, frost) = (s.season.wet.clamp(0.0, 1.0), s.season.frost.clamp(0.0, 1.0));
    if wet <= 0.01 && frost <= 0.01 {
        return;
    }
    let (w, h) = (out.width as i32, out.height as i32);
    let pm = pm.max(1);
    let solid = |out: &crate::canvas::Canvas, x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && out.data[((y * w + x) * 4 + 3) as usize] > 0;
    let hash = |x: i32, y: i32| ((x as u32).wrapping_mul(73_856_093) ^ (y as u32).wrapping_mul(19_349_663)) % 97;
    let src = out.clone();
    // Tropfen: drei Spalten, laufen in ~2 s herunter
    let drops: Vec<(i32, f64)> = (0..3)
        .map(|i| {
            let col = (w as f64 * (0.28 + 0.22 * i as f64)) as i32 / pm * pm;
            let phase = ((s.t / 2100.0) + i as f64 * 0.37).fract();
            (col, phase * h as f64)
        })
        .collect();
    for y in 0..h {
        for x in 0..w {
            if !solid(&src, x, y) {
                continue;
            }
            // Abstand zur Oberkante (transparent darüber)
            let top = (1..=2 * pm).find(|d| !solid(&src, x, y - d)).unwrap_or(99);
            let left = (1..=pm).any(|d| !solid(&src, x - d, y));
            let mut mix: Vec<([u8; 3], f64)> = Vec::new();
            if frost > 0.01 {
                mix.push(([175, 210, 255], 0.16 * frost));
                if top <= pm {
                    mix.push(([232, 244, 255], 0.75 * frost));
                } else if top <= 2 * pm {
                    mix.push(([220, 236, 255], 0.3 * frost));
                }
                if top <= 2 * pm && hash(x / pm, y / pm) < 6 && ((s.t / 380.0 + hash(x, y) as f64).sin() > 0.55) {
                    mix.push(([255, 255, 255], 0.9 * frost));
                }
            }
            if wet > 0.01 {
                mix.push(([30, 40, 70], 0.16 * wet));
                // Glanz oben und an der linken Kante
                if top <= pm || (left && (y as f64) < h as f64 * 0.65) {
                    mix.push(([255, 255, 255], 0.32 * wet));
                }
                // Tropfen mit Schweif nach oben
                for &(col, dy) in &drops {
                    let tail = dy - y as f64;
                    if x >= col && x < col + pm && tail > -(pm as f64) && tail < pm as f64 * 4.0 {
                        let k = if tail <= 0.0 { 1.0 } else { 1.0 - tail / (pm as f64 * 4.0) };
                        mix.push(([215, 235, 255], 0.85 * wet * k));
                    }
                }
            }
            let i = ((y * w + x) * 4) as usize;
            for (rgb, a) in mix {
                for k in 0..3 {
                    out.data[i + k] = js_round(rgb[k] as f64 * a + out.data[i + k] as f64 * (1.0 - a)) as u8;
                }
            }
        }
    }
}

fn atop(out: &mut crate::canvas::Canvas, f: impl Fn(usize) -> ([u8; 3], f64)) {
    let width = out.width;
    for (i, px) in out.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        if px[3] == 0 {
            continue;
        }
        let (rgb, a) = f(i % width);
        if a <= 0.0 {
            continue;
        }
        for k in 0..3 {
            px[k] = js_round(rgb[k] as f64 * a + px[k] as f64 * (1.0 - a)) as u8;
        }
    }
}

/// runder, warmer Schein, der aufhellt (radialer Verlauf, „lighter“)
fn lighter_glow(out: &mut crate::canvas::Canvas, cx: f64, cy: f64, r: f64, a0: f64) {
    if r <= 0.0 || a0 <= 0.0 {
        return;
    }
    let c = [255.0, 196.0, 110.0];
    let (x0, x1) = ((cx - r).floor().max(0.0) as i32, ((cx + r).ceil() as i32).min(out.width as i32 - 1));
    let (y0, y1) = ((cy - r).floor().max(0.0) as i32, ((cy + r).ceil() as i32).min(out.height as i32 - 1));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = ((x as f64 + 0.5 - cx).powi(2) + (y as f64 + 0.5 - cy).powi(2)).sqrt();
            if d >= r {
                continue;
            }
            let a = a0 * (1.0 - d / r);
            let i = (y as usize * out.width + x as usize) * 4;
            let da = out.data[i + 3] as f64 / 255.0;
            let oa = (a + da).min(1.0);
            for k in 0..3 {
                let v = (c[k] * a + out.data[i + k] as f64 * da) / oa;
                out.data[i + k] = v.round().clamp(0.0, 255.0) as u8;
            }
            out.data[i + 3] = (oa * 255.0).round() as u8;
        }
    }
}
