//! Kleine SVG-Pfade für die Strich-Symbole im Einstellungsfenster (24 × 24)

/// Strich-Symbole wie im Electron-Fenster (SVG, 24 × 24, Strich 1,6): Pfade mit M, L, C, A, Z und Kreise „O x y r“
pub const ICONS: [&[&str]; 12] = [
    // Start, Figur, Zubehör, Verhalten
    &["M4 11 L12 4 L20 11 L20 20 L15 20 L15 14 L9 14 L9 20 L4 20 Z"],
    &["O 12 8 4", "M4 21 C5.5 17 8.5 15 12 15 C15.5 15 18.5 17 20 21"],
    &["M4 15 C4 11 7.6 8 12 8 C16.4 8 20 11 20 15", "M2 15 L19 15 L22 13"],
    &["M4 18 L9 11 L13 15 L20 6"],
    // Rauchen, Feiertage & Wetter, Statistik, System (Zahnrad wird berechnet)
    &["M3 15 L17 15 L17 18 L3 18 Z", "M19 15 L21 15 L21 18 L19 18", "M16 11 C16 9 18 9 18 7 C18 5 16 5 16 3"],
    &[
        "O 12 12 4",
        "M12 2 L12 4",
        "M12 20 L12 22",
        "M2 12 L4 12",
        "M20 12 L22 12",
        "M5 5 L6.5 6.5",
        "M17.5 17.5 L19 19",
        "M5 19 L6.5 17.5",
        "M17.5 6.5 L19 5",
    ],
    &["M5 20 L5 10", "M12 20 L12 4", "M19 20 L19 13"],
    &["O 12 12 3", "GEAR"],
    // Beenden, Füttern, Ball, Nicht stören
    &["M12 3 L12 12", "M6.5 6.5 A8 8 0 1 0 17.5 6.5"],
    &["M7 3 L7 11", "M5 3 L5 7 A2 2 0 0 0 9 7 L9 3", "M7 11 L7 21", "M17 3 C15 3 14 6 14 9 C14 12 15 12 17 12 L17 21"],
    &["O 12 12 8", "M4.5 9.5 C9.5 10.5 14.5 10.5 19.5 9.5", "M4.5 14.5 C9.5 13.5 14.5 13.5 19.5 14.5"],
    &["M20 14.5 A8 8 0 1 1 9.5 4 A6.5 6.5 0 0 0 20 14.5 Z"],
];
/// ein Stück eines Pfads in SVG-Koordinaten
#[derive(Debug, Clone, PartialEq)]
pub enum Seg {
    Move(f32, f32),
    Line(f32, f32),
    Cubic([f32; 6]),
    /// rx, ry, Drehung, großer Bogen, im Uhrzeigersinn, Ziel x, Ziel y
    Arc([f32; 7]),
    Close,
    /// Kreis: Mitte x, Mitte y, Radius
    Circle(f32, f32, f32),
}

/// Buchstaben und Zahlen trennen: „M4 11L12 4“ → M, 4, 11, L, 12, 4
fn tokens(d: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut num = String::new();
    for c in d.chars() {
        if c.is_ascii_alphabetic() {
            if !num.is_empty() {
                out.push(std::mem::take(&mut num));
            }
            out.push(c.to_string());
        } else if c.is_ascii_digit() || c == '.' || (c == '-' && num.is_empty()) {
            num.push(c);
        } else if c == '-' {
            out.push(std::mem::take(&mut num));
            num.push(c);
        } else if !num.is_empty() {
            out.push(std::mem::take(&mut num));
        }
    }
    if !num.is_empty() {
        out.push(num);
    }
    out
}

/// Pfad lesen (absolute Befehle M, L, C, A, Z; „O x y r“ ist ein Kreis). Nicht Lesbares wird übersprungen, nie ein Absturz.
pub fn parse(d: &str) -> Vec<Seg> {
    let t = tokens(d);
    let mut out = Vec::new();
    let mut i = 0;
    let mut cmd = ' ';
    while i < t.len() {
        if let Some(c) = t[i].chars().next().filter(|c| c.is_ascii_alphabetic()) {
            cmd = c;
            i += 1;
            if cmd == 'Z' {
                out.push(Seg::Close);
                continue;
            }
        }
        let need = match cmd {
            'M' | 'L' => 2,
            'C' => 6,
            'A' => 7,
            'O' => 3,
            _ => {
                i += 1;
                continue;
            }
        };
        let nums: Vec<f32> = t.iter().skip(i).take(need).map_while(|s| s.parse().ok()).collect();
        if nums.len() < need {
            break;
        }
        i += need;
        out.push(match cmd {
            'M' => Seg::Move(nums[0], nums[1]),
            'L' => Seg::Line(nums[0], nums[1]),
            'C' => Seg::Cubic([nums[0], nums[1], nums[2], nums[3], nums[4], nums[5]]),
            'A' => Seg::Arc([nums[0], nums[1], nums[2], nums[3], nums[4], nums[5], nums[6]]),
            _ => Seg::Circle(nums[0], nums[1], nums[2]),
        });
        // nach M gelten weitere Zahlenpaare als L (wie in SVG)
        if cmd == 'M' {
            cmd = 'L';
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liest_zusammengeschriebene_befehle() {
        assert_eq!(parse("M4 11L12 4"), vec![Seg::Move(4.0, 11.0), Seg::Line(12.0, 4.0)]);
        assert_eq!(parse("M4 11 L12 4 Z"), vec![Seg::Move(4.0, 11.0), Seg::Line(12.0, 4.0), Seg::Close]);
        assert_eq!(parse("M1 2 3 4"), vec![Seg::Move(1.0, 2.0), Seg::Line(3.0, 4.0)]);
        assert_eq!(parse("O 12 8 4"), vec![Seg::Circle(12.0, 8.0, 4.0)]);
        assert_eq!(parse("A8 8 0 1 0 17.5 6.5"), vec![Seg::Arc([8.0, 8.0, 0.0, 1.0, 0.0, 17.5, 6.5])]);
        assert_eq!(parse("M-1-2"), vec![Seg::Move(-1.0, -2.0)]);
        // unvollständig: kein Absturz
        assert_eq!(parse("M4 11 L12"), vec![Seg::Move(4.0, 11.0)]);
        assert_eq!(parse("C1 2"), vec![]);
    }

    #[test]
    fn alle_symbole_vollstaendig() {
        for (i, icon) in ICONS.iter().enumerate() {
            for part in icon.iter().filter(|p| **p != "GEAR") {
                let segs = parse(part);
                assert!(matches!(segs.first(), Some(Seg::Move(..) | Seg::Circle(..))), "Symbol {i}: {part}");
                // jede Zahl wurde verbraucht
                let want = tokens(part).iter().filter(|t| t.parse::<f32>().is_ok()).count();
                let got: usize = segs
                    .iter()
                    .map(|s| match s {
                        Seg::Move(..) | Seg::Line(..) => 2,
                        Seg::Cubic(_) => 6,
                        Seg::Arc(_) => 7,
                        Seg::Circle(..) => 3,
                        Seg::Close => 0,
                    })
                    .sum();
                assert_eq!(got, want, "Symbol {i}: {part}");
            }
        }
    }
}
