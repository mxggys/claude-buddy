//! Das Figurbild, so wie `paintFigure` in Electron es malt: Pose, bewegliche Augen und das Zubehör der
//! Leerlauf-Aktionen (Lupe, Glühbirne, Pilz, Kaffee, Handy, Zeitung), Zubehör mit Licht und Schatten, Tageszeit-Tönung.

use std::collections::HashMap;

use crate::canvas::Canvas;
use crate::sprites::{Figure, hex};

mod saison;
mod zubehoer;
pub use saison::{Season, sparkler_tip};
pub use zubehoer::{AT_MOUTH, ITEMS, Items, apply_gold, ember_cell, goldify, item, mouth_rows_name, zubehoer_held};

/// Was gerade zu malen ist (Zeiten in Millisekunden)
#[derive(Clone, Debug)]
pub struct Scene<'a> {
    pub frame: &'a str,
    pub flip: bool,
    /// Pupillen-Versatz −1…1
    pub look: (i32, i32),
    /// laufende Aktion und wie lange sie schon läuft
    pub action: Option<&'a str>,
    pub since: f64,
    pub t: f64,
    /// Tönung (r, g, b, Deckkraft) über alle gemalten Punkte, z. B. abends
    pub tint: Option<([u8; 3], f64)>,
    pub flash: bool,
    /// Effekte erlaubt (nicht „Energiesparen: hart“)
    pub fx: bool,
    /// Dosen: Kondenstropfen (Spalte, Zeile) und hochstehende Lasche
    pub drops: Vec<(i32, f64)>,
    pub tab: bool,
    /// tippt gerade: Flügel unten, gedrückte Taste (Spalte, Zeile auf der Mini-Tastatur)
    pub typing: Option<(bool, Option<(i32, i32)>)>,
    /// Programm im Vordergrund (code, office, video, spiel, musik, chat …)
    pub app: Option<&'a str>,
    /// Schweißtropfen: Fortschritt 0…1
    pub sweat: Option<f64>,
    /// Dosenturm: leere Dosen neben der Figur
    pub stack: u32,
    /// getragenes Zubehör
    pub items: Items<'a>,
    /// schläft (Begleiter schlafen mit, Bett mit Decke)
    pub sleep: bool,
    /// Mund offen (reden): nichts im Mund
    pub beak: bool,
    /// Mund-Teil wird gerade benutzt: seit wie vielen ms (−1: nicht)
    pub mouth_use: f64,
    /// rote Augen, Heißhunger
    pub stoned: bool,
    pub munchies: bool,
    /// Snus unter der Lippe
    pub snus: bool,
    /// Feiertage, Saison, Uhrzeit-Outfits, Wetter-Teile, Laterne
    pub season: Season,
}

impl Scene<'_> {
    /// Szene nur mit Pose (alles andere aus)
    pub fn plain(frame: &str, flip: bool) -> Scene<'_> {
        Scene {
            frame,
            flip,
            look: (0, 0),
            action: None,
            since: 0.0,
            t: 0.0,
            tint: None,
            flash: false,
            fx: true,
            drops: Vec::new(),
            tab: false,
            typing: None,
            app: None,
            sweat: None,
            stack: 0,
            items: Items { cig_left: 9.0, ..Items::default() },
            sleep: frame.starts_with("sleep"),
            beak: false,
            mouth_use: -1.0,
            stoned: false,
            munchies: false,
            snus: false,
            season: Season::default(),
        }
    }
}

/// `Math.round` aus JavaScript (bei .5 aufrunden)
pub fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// Licht und Schatten je Bildpunkt eines Zubehör-Bilds (wie `shadeMap`)
pub fn shade_map(rows: &[String]) -> Vec<Vec<f64>> {
    let h = rows.len() as i32;
    let b: Vec<&[u8]> = rows.iter().map(|r| r.as_bytes()).collect();
    let ch = |x: i32, y: i32| -> u8 {
        if y < 0 || y >= h || x < 0 {
            return b'.';
        }
        *b[y as usize].get(x as usize).unwrap_or(&b'.')
    };
    let edge = |c: u8| c == b'.' || c == b'X' || c == b'x';
    (0..h)
        .map(|y| {
            (0..b[y as usize].len() as i32)
                .map(|x| {
                    if edge(ch(x, y)) {
                        return 0.0;
                    }
                    let (up1, left1, dn1, right1) = (edge(ch(x, y - 1)), edge(ch(x - 1, y)), edge(ch(x, y + 1)), edge(ch(x + 1, y)));
                    if up1 && left1 && !dn1 && !right1 {
                        return 1.6;
                    }
                    if up1 || left1 {
                        return if dn1 || right1 { 0.3 } else { 1.0 };
                    }
                    if dn1 || right1 {
                        return -1.0;
                    }
                    if edge(ch(x, y - 2)) || edge(ch(x - 2, y)) {
                        return 0.45;
                    }
                    if edge(ch(x, y + 2)) || edge(ch(x + 2, y)) {
                        return -0.45;
                    }
                    let (mut a, mut bb) = (0, 0);
                    while a < 12 && !edge(ch(x, y - a - 1)) {
                        a += 1;
                    }
                    while bb < 12 && !edge(ch(x, y + bb + 1)) {
                        bb += 1;
                    }
                    if a + bb > 3 { 0.45 - 0.9 * (a as f64 / (a + bb) as f64) } else { 0.0 }
                })
                .collect()
        })
        .collect()
}

/// Farbe aufhellen (f > 0) oder abdunkeln (f < 0), wie `DuckSprites.tone`
pub fn tone(c: [u8; 3], f: f64) -> [u8; 3] {
    let f = js_round(f * 20.0) / 20.0;
    if f == 0.0 {
        return c;
    }
    let mix = |v: u8| {
        let v = v as f64;
        js_round(if f > 0.0 { (v + (255.0 - v) * 0.34 * f).min(255.0) } else { v * (1.0 + 0.28 * f) }) as u8
    };
    [mix(c[0]), mix(c[1]), mix(c[2])]
}

struct Painter<'f> {
    fig: &'f Figure,
    out: Canvas,
    pad: i32,
    flip: bool,
}

impl Painter<'_> {
    /// wie `paint(rows, col, row, flip, map, pal)`: Spalte/Zeile im Figurraster (ohne Rand)
    fn paint(&mut self, rows: &[String], col: i32, row: i32, map: &[(char, char)], pal: Option<&HashMap<String, String>>, shaded: bool) {
        let shade = shaded.then(|| shade_map(rows));
        let width = self.fig.width as i32;
        for (r, line) in rows.iter().enumerate() {
            for (c, mut ch) in line.chars().enumerate() {
                if let Some(&(_, to)) = map.iter().find(|(from, _)| *from == ch) {
                    ch = to;
                }
                let mut buf = [0u8; 4];
                let k: &str = ch.encode_utf8(&mut buf);
                let own = pal.and_then(|p| p.get(k)).filter(|_| ch != 'X' && ch != 'x');
                let Some(rgb) = own.or_else(|| self.fig.prop_palette.get(k)).and_then(|h| hex(h)) else { continue };
                let f = shade.as_ref().map_or(0.0, |s| s[r][c]);
                let rgb = if f != 0.0 { tone(rgb, f) } else { rgb };
                let x = if self.flip { self.pad + width - 1 - col - c as i32 } else { self.pad + col + c as i32 };
                self.out.set(x, self.pad + row + r as i32, rgb);
            }
        }
    }
    fn prop(&mut self, name: &str, col: i32, row: i32, map: &[(char, char)]) {
        let fig = self.fig;
        let Some(p) = fig.props.get(name) else { return };
        let shaded = name != "GLASSES" && !name.ends_with('_');
        self.paint(&p.rows, col, row, map, p.pal.as_ref(), shaded);
    }
    fn prop_size(&self, name: &str) -> (i32, i32) {
        self.fig.props.get(name).map_or((0, 0), |p| (p.rows.first().map_or(0, |r| r.len()) as i32, p.rows.len() as i32))
    }
}

/// goldene Kontur außen um alles schon Gemalte: oben/links hell, unten/rechts dunkel, ein Glanz läuft schräg darüber
fn gold_outline(out: &mut Canvas, t: f64, pm: i32) {
    let (w, h) = (out.width as i32, out.height as i32);
    let mask: Vec<bool> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| out.get(x, y)[3] > 0).collect();
    let solid = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && mask[(y * w + x) as usize];
    let th = (pm + 1) / 2;
    let period = (w + h) as f64 * 1.6;
    let sweep = (t / 7.0) % period - h as f64 * 0.3;
    for y in 0..h {
        for x in 0..w {
            if solid(x, y) {
                continue;
            }
            // nächster Figurpunkt in Reichweite: Richtung bestimmt Licht oder Schatten
            let (mut near, mut lit) = (false, 0);
            for dy in -th..=th {
                for dx in -th..=th {
                    if dx.abs() + dy.abs() <= th && solid(x + dx, y + dy) {
                        near = true;
                        lit += (dx + dy).signum();
                    }
                }
            }
            if !near {
                continue;
            }
            let mut c = match lit.signum() {
                1 => [255, 236, 150],
                -1 => [184, 134, 43],
                _ => [242, 196, 64],
            };
            if ((x + y) as f64 - sweep).abs() < 2.5 * pm as f64 {
                c = [255, 252, 232];
            }
            out.set(x, y, c);
        }
    }
}

/// das Figurbild (Breite + 2·Rand × Höhe + 2·Rand), unskaliert
pub fn paint_figure(fig: &Figure, s: &Scene) -> Canvas {
    let pad = fig.pad.max(0);
    let (w, h) = (fig.width as i32, fig.height as i32);
    let pm = fig.pm.max(1);
    let mut p = Painter { fig, out: Canvas::new(fig.width + pad as usize * 2, fig.height + pad as usize * 2), pad, flip: s.flip };
    let frame_name = if fig.frames.contains_key(s.frame) { s.frame } else { "idle" };
    let Some(frame) = fig.frames.get(frame_name) else { return p.out };
    let moving_eye = frame.iter().any(|r| r.contains('E'));
    let eye_bg = fig.flag_str("eyeBg").and_then(|v| v.chars().next());
    let map: Option<HashMap<char, char>> = match (moving_eye, eye_bg) {
        (true, Some(bg)) => Some(HashMap::from([('E', bg)])),
        _ => None,
    };
    // Gold-Umriss: Umrisslinie golden einfärben
    let map = if s.items.effect == Some("GOLDOUTLINE") {
        let mut m = map.unwrap_or_default();
        m.extend([('X', 'i'), ('x', 'I'), ('Y', 'i')]);
        Some(m)
    } else {
        map
    };
    zubehoer::behind(&mut p, s);
    let body = fig.paint_frame(frame, s.flip, map.as_ref());
    p.out.draw(&body, pad, pad);
    if s.items.effect == Some("GOLDOUTLINE") && s.fx {
        gold_outline(&mut p.out, s.t, pm);
    }
    saison::weather_look(&mut p.out, s, pm);
    can_fx(&mut p, s);
    color_fx(&mut p, s, frame);
    can_stack(&mut p, s);
    zubehoer::under(&mut p, s);
    let eye_dy = fig.eye_dy.get(frame_name).copied().unwrap_or(0);
    if moving_eye {
        let pattern = fig.eye.pattern.clone();
        for pos in fig.eye.positions.clone() {
            p.paint(&pattern, pos[0] + s.look.0, pos[1] + eye_dy + s.look.1, &[], None, false);
        }
    }
    zubehoer::extras(&mut p, s, frame_name, eye_dy);
    zubehoer::side(&mut p, s);
    if let Some((wing_down, pressed)) = s.typing {
        let laptop = fig.props.get("LAPTOP").map(|l| (l.rows[0].len() as i32, l.rows.len() as i32));
        match (fig.flag("laptop"), fig.anchor("laptop"), laptop) {
            (true, Some((lx, ly)), Some((lw, lh))) => {
                // Laptop vor ihm: beim Tastendruck blinkt die Leuchte
                p.prop("LAPTOP", lx, ly, &[]);
                if pressed.is_some() {
                    let lit = fig.up(&["i"]);
                    p.paint(&lit, lx + lw - 4 * pm, ly + lh - 2 * pm, &[], None, false);
                }
            }
            _ => {
                if let (Some((kx, ky)), Some(kb)) = (fig.anchor("keyboard"), fig.props.get("KEYBOARD_")) {
                    let kb = crate::sprites::smooth_scale(&kb.rows, pm as usize);
                    p.paint(&kb, kx, ky, &[], None, false);
                    if let Some((kc, kr)) = pressed {
                        let lit = fig.up(&["I"]);
                        p.paint(&lit, kx + kc * pm, ky + kr * pm, &[], None, false);
                    }
                }
                if let (Some(up), Some(down), Some(wing)) = (fig.anchor("wingUp"), fig.anchor("wingDown"), fig.props.get("WING_")) {
                    let (x, y) = if wing_down { down } else { up };
                    let rows = wing.rows.clone();
                    p.paint(&rows, x, y, &[], None, false);
                }
            }
        }
    }
    let doing = |a: &str| s.action == Some(a);
    let (t, since) = (s.t, s.since);
    if doing("look") {
        if let Some((x, y)) = fig.anchor("lens") {
            p.prop("LENS", x, y, &[]);
        }
    }
    if doing("idea") {
        if let Some((x, y)) = fig.anchor("idea") {
            let lit = since > 700.0 || (since / 120.0).floor() as i64 % 2 == 1;
            let map: &[(char, char)] = if lit { &[] } else { &[('i', 'j'), ('I', 'j')] };
            p.prop("IDEA", x, y + js_round((t / 250.0).sin()) as i32, map);
        }
    }
    if doing("mushroom") {
        if let Some((x, y)) = fig.anchor("mushroom") {
            p.prop("MUSHROOM", x, y, &[]);
        }
    }
    if doing("coffee") {
        if let Some((mx, my)) = fig.anchor("mug") {
            let y = my - if frame_name == "sip" { 3 * pm } else { 0 };
            let mug = fig.flag_list("mug");
            let map: Vec<(char, char)> = match (mug.first().and_then(|m| m.chars().next()), mug.get(1).and_then(|m| m.chars().next())) {
                (Some(a), Some(b)) => vec![('=', a), ('#', b)],
                _ => vec![],
            };
            p.prop("MUG", mx, y, &map);
            for i in 0..3 {
                let k = (t / 380.0 + i as f64 * 1.4) % 4.2;
                if k > 3.6 {
                    continue;
                }
                let sx = mx + (2 + js_round((t / 500.0 + i as f64 * 2.0).sin() * 1.2) as i32 + i * 2) * pm;
                p.prop("STEAM_", sx, y - (1 + (k * 1.5).floor() as i32) * pm, &[]);
            }
            // Begleiter stehen schon neben der Figur: dann kein Laptop
            const SIDE: &[&str] = &[
                "PENGUIN",
                "OWL",
                "CAPY",
                "BLACKCAN",
                "XMASTREE",
                "ORANGECAN",
                "LIMECAN",
                "ASHTRAY",
                "SHISHA",
                "BONG",
                "ENERGYCAN",
                "SNUSCAN",
                "CIGPACK",
                "GOLDBARS",
            ];
            if fig.flag("laptop") && !s.items.buddy.is_some_and(|b| SIDE.contains(&b)) {
                let (_, lh) = p.prop_size("LAPTOP_MINI");
                p.prop("LAPTOP_MINI", w, h - lh + 1, &[]);
            }
        }
    }
    let mug = fig.anchor("mug").unwrap_or((-9, js_round(h as f64 * 0.45) as i32));
    if doing("water") {
        // Glas Wasser: so hinstellen, dass es die linke Körperkante berührt (wie in der Hand)
        const GLASS: [&str; 7] = ["X.....X", "XgWgggX", "XwWwwwX", "XwWwwwX", "XwwwwwX", "XwwwwwX", ".XXXXX."];
        let pal: HashMap<String, String> =
            [("g", "#eef8ff"), ("w", "#6ec3f0"), ("W", "#bfe6ff")].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        let glass = fig.up(&GLASS);
        let gw = glass[0].chars().count() as i32;
        let idle = fig.frames.get("idle").cloned().unwrap_or_default();
        let y = (mug.1 + pm + glass.len() as i32 / 2).min(idle.len() as i32 - 1).max(0);
        let gx = idle.get(y as usize).and_then(|l| l.chars().position(|c| c != '.')).map_or(mug.0 + pm, |e| e as i32 - gw + 2 * pm);
        let sip = frame_name == "sip";
        p.paint(&glass, gx, mug.1 + pm - if sip { 4 * pm } else { 0 }, &[], Some(&pal), false);
    }
    zubehoer::hand(&mut p, s, mug, frame_name);
    if doing("phone") {
        let map: &[(char, char)] = if (t / 300.0).floor() as i64 % 3 != 0 { &[] } else { &[('c', 'a')] };
        p.prop("PHONE", mug.0 + 3 * pm, mug.1 + pm, map);
    }
    if doing("selfie") {
        let map: &[(char, char)] = if s.flash { &[('b', 'a'), ('c', 'a')] } else { &[] };
        p.prop("PHONE", w - 2 * pm, -4 * pm, map);
    }
    if doing("newspaper") {
        let (nw, _) = p.prop_size("NEWSPAPER");
        let low = if since > 2600.0 && since < 3600.0 { 3 * pm } else { 0 };
        p.prop("NEWSPAPER", js_round(w as f64 / 2.0 - nw as f64 / 2.0) as i32, js_round(h as f64 * 0.42) as i32 + low, &[]);
    }
    // Desktop voll: mit dem Besen fegen (etwa halb so hoch wie die Figur)
    if doing("sweep") {
        const BROOM: [&str; 10] = ["..u..", "..u..", "..u..", "..u..", "..u..", "..u..", ".yUy.", "yUyUy", "UyUyU", "yUyUy"];
        let h = fig.height as i32;
        let f = js_round(h as f64 * 0.55 / (BROOM.len() as i32 * pm) as f64).max(1.0) as usize;
        let big: Vec<String> =
            BROOM.iter().flat_map(|r| std::iter::repeat_n(r.chars().map(|c| c.to_string().repeat(f)).collect::<String>(), f)).collect();
        let refs: Vec<&str> = big.iter().map(String::as_str).collect();
        let rows = fig.up(&refs);
        let swing = js_round((t / 160.0).sin() * 2.0) as i32 * pm;
        let (hx, _) = saison::hand_spot(fig, rows[0].chars().count() as i32, rows.len() as i32);
        p.paint(&rows, hx + swing, h - rows.len() as i32 + 1, &[], None, false);
    }
    zubehoer::sip(&mut p, s, mug, frame_name);
    zubehoer::head(&mut p, s, frame_name, eye_dy);
    // Wecker: Glocke über dem Kopf, wackelt beim Klingeln
    if doing("alarm") {
        if let Some((bx, by)) = fig.anchor("idea") {
            let dx = if (t / 90.0).floor() as i64 % 2 == 1 { pm } else { -pm };
            p.prop("BELL", bx + dx, by + 2 * pm, &[]);
        }
    }
    saison::egg(&mut p, s);
    app_props(&mut p, s, frame_name, eye_dy);
    if let (Some(k), Some((hx, hy))) = (s.sweat, fig.anchor("hat")) {
        let rows = fig.up(&[".b.", "bab", "bbb", ".b."]);
        p.paint(&rows, hx + 6 * pm, hy + js_round(k * 4.0 * pm as f64) as i32, &[], None, false);
    }
    saison::daylight(&mut p, s);
    p.out
}

/// Dosen: Tropfen laufen am Blech herunter, beim Erschrecken/Freuen steht die Lasche hoch (wie `drawCanFx`)
fn can_fx(p: &mut Painter, s: &Scene) {
    let fig = p.fig;
    if !fig.flag("fizzy") || fig.pm <= 1 {
        return;
    }
    let (pad, w) = (p.pad, fig.width as i32);
    let col = |x: i32| pad + if s.flip { w - 1 - x } else { x };
    for &(x, y) in &s.drops {
        let y = js_round(y) as i32;
        p.out.fill(col(x), pad + y - 4, 2, 4, [235, 246, 255], 0.35);
        p.out.fill(col(x), pad + y, 2, 2, [245, 252, 255], 0.95);
        p.out.fill(col(x), pad + y + 2, 2, 1, [120, 150, 180], 0.55);
    }
    if s.tab {
        let (fc, fr) = fig.anchor_f("fizz").unwrap_or((11.5, 2.0));
        let x = col(js_round(fc) as i32 + if s.flip { 2 } else { -2 });
        let r = js_round(fr) as i32;
        p.out.fill(x, pad + r - 4, 5, 2, [0xd7, 0xdb, 0xe0], 1.0);
        p.out.fill(x, pad + r - 2, 5, 1, [0x8f, 0x95, 0x9c], 1.0);
    }
}

/// Gold und Mitternacht: einzelne Punkte funkeln auf (wie `drawColorFx`, gleicher Zufall je Zeitfenster)
fn color_fx(p: &mut Painter, s: &Scene, frame: &[String]) {
    let fig = p.fig;
    let gold = fig.farbe == "gold";
    if !s.fx || fig.flags.get("sorte").is_some_and(|v| v.as_str().is_some_and(|x| !x.is_empty())) || !(gold || fig.farbe == "mitternacht") {
        return;
    }
    let slot = (s.t / 650.0).floor() as i64;
    let k = (s.t % 650.0) / 650.0;
    let alpha = (k * std::f64::consts::PI).sin();
    let count = if gold { 1 } else { 3 };
    const M: i64 = 2147483647;
    let w = fig.width;
    for i in 0..count {
        let mut seed = (slot * 7919 + i * 104729) % M;
        let mut rnd = || {
            seed = (seed * 48271) % M;
            seed as f64 / M as f64
        };
        for _ in 0..12 {
            let y = (rnd() * frame.len() as f64).floor() as usize;
            let x = (rnd() * w as f64).floor() as usize;
            let Some(ch) = frame.get(y).and_then(|r| r.as_bytes().get(x)).copied() else { continue };
            if matches!(ch, b'.' | b'E' | b'e' | b'X' | b'x') {
                continue;
            }
            let px = p.pad + if s.flip { w as i32 - 1 - x as i32 } else { x as i32 };
            let py = p.pad + y as i32;
            if gold {
                p.out.fill(px, py, 1, 1, [255, 250, 220], alpha);
                if alpha > 0.6 {
                    p.out.fill(px - 1, py, 3, 1, [255, 245, 200], alpha * 0.6);
                    p.out.fill(px, py - 1, 1, 3, [255, 245, 200], alpha * 0.6);
                }
            } else {
                p.out.fill(px, py, 1, 1, [235, 240, 255], alpha * 0.9);
            }
            break;
        }
    }
}

/// Dosenturm: alle 300 Tasten eine leere Dose mehr neben der Figur (wie `drawCanStack`)
fn can_stack(p: &mut Painter, s: &Scene) {
    let fig = p.fig;
    if !fig.flag("fizzy") || fig.pm <= 1 || s.stack == 0 {
        return;
    }
    let name = if fig.id == "orangi" { "STACKCAN_O" } else { "STACKCAN_M" };
    let (w, h) = p.prop_size(name);
    for i in 0..s.stack.min(6) as i32 {
        let (col, row) = (i % 2, i / 2);
        p.prop(name, -3 - (2 - col) * w, fig.height as i32 - (row + 1) * h + 1, &[]);
    }
}

/// Programm im Vordergrund: Brille beim Coden / im Büro, Popcorn, Controller, Stift, Noten, Chat-Blase
fn app_props(p: &mut Painter, s: &Scene, frame: &str, eye_dy: i32) {
    let Some(app) = s.app else { return };
    if !s.fx {
        return;
    }
    let fig = p.fig;
    let _ = frame;
    let pm = fig.pm.max(1);
    if app == "code" || app == "office" {
        specs(p, s.flip, eye_dy, if app == "code" { [0x22, 0x24, 0x2c] } else { [0xb8, 0x86, 0x2a] });
    }
    let mug = fig.anchor("mug").unwrap_or((-9, js_round(fig.height as f64 * 0.45) as i32));
    if s.action.is_none() {
        if app == "video" && fig.props.contains_key("POPCORN") {
            p.prop("POPCORN", mug.0 + pm, mug.1 + 2 * pm, &[]);
        }
        if app == "spiel" && fig.props.contains_key("CONTROLLER") {
            p.prop("CONTROLLER", mug.0, mug.1 + 3 * pm, &[]);
        }
        if app == "office" {
            let rows = fig.up(&["....b", "...j.", "..j..", ".j...", "k...."]);
            p.paint(&rows, mug.0 + 3 * pm, mug.1 + pm, &[], None, false);
        }
    }
    if let Some((ix, iy)) = fig.anchor("idea") {
        if app == "musik" {
            let note = fig.up(&["..kk", "..k.", "..k.", "kkk.", "kk.."]);
            for i in 0..2 {
                let k = (s.t / 2200.0 + i as f64 * 0.5) % 1.0;
                let x = ix + if i == 1 { 7 } else { -5 } * pm + js_round((k * 6.0).sin() * pm as f64) as i32;
                p.paint(&note, x, iy + js_round((1.0 - k) * 6.0 * pm as f64) as i32, &[], None, false);
            }
        }
        if app == "chat" && s.typing.is_some() {
            let rows = fig.up(&[".aaaaaaa.", "aakakakaa", ".aaaaaaa.", "..aa....."]);
            p.paint(&rows, ix - 2 * pm, iy + 2 * pm, &[], None, false);
        }
    }
}

/// Brille über den Augen (wie `drawSpecs`): Glas, Rahmen, Glanz, Steg
fn specs(p: &mut Painter, flip: bool, eye_dy: i32, rim: [u8; 3]) {
    let fig = p.fig;
    let ew = fig.eye.pattern.first().map_or(0, |r| r.len()) as i32;
    let eh = fig.eye.pattern.len() as i32;
    let xs: Vec<i32> = fig.eye.positions.iter().map(|q| q[0]).collect();
    let Some(first) = fig.eye.positions.first() else { return };
    let y0 = first[1] + eye_dy - 1;
    let pm = fig.pm.max(1) as f64;
    let th = js_round(pm / 2.0).max(1.0) as i32;
    let gap = th;
    let (pad, w) = (p.pad, fig.width as i32);
    let mut put = |x: i32, y: i32, c: [u8; 3], a: f64| p.out.blend(pad + if flip { w - 1 - x } else { x }, pad + y, c, a);
    let (top, bot) = (y0 + 1 - gap - th, y0 + eh + gap);
    for &ex in &xs {
        let (l, r) = (ex - gap - th, ex + ew + gap);
        for y in top + th..bot + 1 {
            for x in l + th..r {
                put(x, y, [200, 230, 255], 0.22);
            }
        }
        for x in l..r + th {
            for k in 0..th {
                put(x, top + k, rim, 1.0);
                put(x, bot + k, rim, 1.0);
            }
        }
        for y in top..bot + th {
            for k in 0..th {
                put(l + k, y, rim, 1.0);
                put(r + k, y, rim, 1.0);
            }
        }
        put(l + th, top + th, [255, 255, 255], 0.8);
    }
    let (Some(&mn), Some(&mx)) = (xs.iter().min(), xs.iter().max()) else { return };
    let (a, b) = (mn + ew + gap + th, mx - gap - th - 1);
    let mid = top + js_round((bot - top) as f64 / 2.0) as i32;
    for x in a..=b {
        for k in 0..th {
            put(x, mid + k, rim, 1.0);
        }
    }
}

/// ein einzelnes Zubehör-Teil als kleines Bild (für die Kacheln im Einstellungsfenster), auf Wunsch in Gold
pub fn item_picture(fig: &Figure, name: &str, gold: bool) -> Option<Canvas> {
    let art = zubehoer::mouth_rows_name(fig, name, 9.0).filter(|a| fig.props.contains_key(a)).unwrap_or_else(|| name.to_string());
    let golden;
    let fig = if gold {
        let mut f = fig.clone();
        apply_gold(&mut f, std::slice::from_ref(&art));
        golden = f;
        &golden
    } else {
        fig
    };
    let rows = &fig.props.get(&art)?.rows;
    let (w, h) = (rows.iter().map(|r| r.chars().count()).max()?, rows.len());
    let pad = 2;
    let mut p = Painter { fig, out: Canvas::new(w + pad * 2, h + pad * 2), pad: pad as i32, flip: false };
    p.prop(&art, 0, 0, &[]);
    Some(p.out)
}
