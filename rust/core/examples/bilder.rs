//! Kontaktbogen zum Anschauen: `cargo run -p buddy-core --example bilder -- ausgabe.png`
use buddy_core::canvas::Canvas;
use buddy_core::pet::{Options, Pet};
use buddy_core::screen::Screen;

pub fn png(c: &Canvas, path: &str) {
    let mut raw = Vec::new();
    for y in 0..c.height {
        raw.push(0u8);
        raw.extend_from_slice(&c.data[y * c.width * 4..(y + 1) * c.width * 4]);
    }
    let z = miniz_oxide::deflate::compress_to_vec_zlib(&raw, 6);
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let chunk = |out: &mut Vec<u8>, kind: &[u8], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        let mut crc = 0xffff_ffffu32;
        for b in &body {
            crc ^= *b as u32;
            for _ in 0..8 {
                crc = if crc & 1 == 1 { (crc >> 1) ^ 0xedb8_8320 } else { crc >> 1 };
            }
        }
        out.extend_from_slice(&body);
        out.extend_from_slice(&(!crc).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(c.width as u32).to_be_bytes());
    ihdr.extend_from_slice(&(c.height as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    std::fs::write(path, out).unwrap();
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("bilder.png".into());
    let dpr: f64 = std::env::args().nth(2).and_then(|a| a.parse().ok()).unwrap_or(1.0);
    let size: f64 = std::env::args().nth(3).and_then(|a| a.parse().ok()).unwrap_or(1.0);
    let shots: &[(&str, &str, f64, f64)] = &[
        ("claude:original", "idle", 0.0, 12.0),
        ("claude:original", "coffee", 900.0, 12.0),
        ("claude:original", "sleep", 0.0, 23.0),
        ("claude:original", "dizzy", 300.0, 12.0),
        ("claude:original", "spin", 300.0, 12.0),
        ("igel:original", "newspaper", 900.0, 18.5),
        ("mokka:original", "idea", 900.0, 12.0),
        ("orangi:original", "dance", 400.0, 12.0),
        ("monsti:original", "handstand", 600.0, 7.0),
        ("kuschel:original", "cheer", 300.0, 12.0),
        ("claude:original", "feed", 500.0, 12.0),
        ("igel:original", "feed", 1150.0, 12.0),
        ("orangi:original", "feed", 1500.0, 12.0),
        ("monsti:original", "feed", 3000.0, 12.0),
        ("kuschel:original", "feed", 4200.0, 12.0),
    ];
    let (cw, ch) = ((300.0 * dpr * size.max(1.0)) as usize, (200.0 * dpr * size.max(1.0)) as usize);
    let mut sheet = Canvas::new(cw * 5, ch * shots.len().div_ceil(5));
    for (i, (key, what, since, hour)) in shots.iter().enumerate() {
        let mut p = Pet::new(
            buddy_core::settings::figure_for(key.split(':').next().unwrap(), "original", size),
            Options { size, ..Options::default() },
            1000.0,
            600.0,
            Some(500.0),
            None,
            0.0,
            3,
        );
        p.hour = *hour;
        p.action = None;
        p.cursor = Some((300.0, 300.0));
        let t = 10000.0;
        for k in 0..30 {
            p.update(1.0 / 60.0, t - 600.0 + k as f64 * 20.0);
        }
        p.action = None;
        if *what == "sleep" {
            p.state = buddy_core::pet::State::Sleep;
        } else if *what == "feed" {
            p.feed(t - since, 1);
            for k in 0..((since / 16.0) as i32) {
                p.update(0.016, t - since + k as f64 * 16.0);
            }
        } else if *what != "idle" {
            let name = buddy_core::pet::action(what).unwrap().name;
            if name == "cheer" || name == "dizzy" {
                p.react(name, t - since)
            } else {
                p.start_action(name, t - since)
            }
            for k in 0..((since / 16.0) as i32) {
                p.update(0.016, t - since + k as f64 * 16.0);
            }
        }
        let mut s = Screen::new(size, dpr);
        s.follow(&p);
        s.render(&mut p, t);
        let (ox, oy) = ((i % 5) * cw, (i / 5) * ch);
        for y in 0..ch {
            for x in 0..cw {
                let bg = if ((x / 10) + (y / 10)) % 2 == 0 { [210, 214, 222] } else { [190, 196, 206] };
                sheet.set((ox + x) as i32, (oy + y) as i32, bg);
                let c = s.img.get(x as i32, y as i32);
                sheet.blend((ox + x) as i32, (oy + y) as i32, [c[0], c[1], c[2]], c[3] as f64 / 255.0);
            }
        }
    }
    png(&sheet, &path);
}
