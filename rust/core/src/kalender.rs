//! Datum, Feiertage und Saison (wie `03-feiertage.js`): Ostern, Halloween, Silvester, Geburtstag,
//! Lichterkette, Wunderkerze, Feuerwerk, Valentinstag, Frühling, Sommer, Martinslaterne, Schnee im Winter.

use serde_json::Value;

use crate::settings::Settings;

/// Schalter unter „Feiertage & Wetter“ (`einstellungen.json` → `extras`)
#[derive(Clone, Debug, PartialEq)]
pub struct Extras {
    pub weihnachten: bool,
    pub ostern: bool,
    pub halloween: bool,
    pub winterschnee: bool,
    pub silvester: bool,
    pub saison: bool,
    pub laterne: bool,
    pub outfits: bool,
    pub geburtstag: bool,
    /// „TT.MM.“
    pub geburtstag_datum: String,
    pub wetter: bool,
    pub temperatur: bool,
    pub ort: Option<Place>,
}

/// Wetter-Ort
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
}

impl Default for Extras {
    fn default() -> Self {
        Extras {
            weihnachten: true,
            ostern: true,
            halloween: true,
            winterschnee: true,
            silvester: true,
            saison: true,
            laterne: true,
            outfits: true,
            geburtstag: true,
            geburtstag_datum: String::new(),
            wetter: false,
            temperatur: true,
            ort: None,
        }
    }
}

/// alle Schalter, die es unter `extras` gibt
pub const EXTRA_BOOLS: [&str; 11] =
    ["weihnachten", "silvester", "saison", "laterne", "outfits", "ostern", "halloween", "winterschnee", "geburtstag", "wetter", "temperatur"];

impl Extras {
    pub fn from_settings(s: &Settings) -> Extras {
        let e = s.data.get("extras").and_then(|v| v.as_object());
        let d = Extras::default();
        let b = |k: &str, or: bool| e.and_then(|e| e.get(k)).and_then(|v| v.as_bool()).unwrap_or(or);
        Extras {
            weihnachten: b("weihnachten", d.weihnachten),
            ostern: b("ostern", d.ostern),
            halloween: b("halloween", d.halloween),
            winterschnee: b("winterschnee", d.winterschnee),
            silvester: b("silvester", d.silvester),
            saison: b("saison", d.saison),
            laterne: b("laterne", d.laterne),
            outfits: b("outfits", d.outfits),
            geburtstag: b("geburtstag", d.geburtstag),
            geburtstag_datum: e.and_then(|e| e.get("geburtstagDatum")).and_then(|v| v.as_str()).unwrap_or("").to_string(),
            wetter: b("wetter", d.wetter),
            temperatur: b("temperatur", d.temperatur),
            ort: e.and_then(|e| e.get("ort")).and_then(place_from),
        }
    }
}

fn place_from(v: &Value) -> Option<Place> {
    Some(Place { name: v.get("name")?.as_str()?.to_string(), lat: v.get("lat")?.as_f64()?, lon: v.get("lon")?.as_f64()? })
}

/// lokales Datum und Uhrzeit
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    /// Stunde mit Minuten als Bruch (13.5 = 13:30)
    pub hour: f64,
}

/// Tage seit dem 1.1.1970 (gregorianisch)
pub fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Ostersonntag (anonymer gregorianischer Algorithmus): (Monat, Tag)
pub fn easter_sunday(year: i32) -> (u32, u32) {
    let (a, b, c) = (year % 19, year / 100, year % 100);
    let (d, e) = (b / 4, b % 4);
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let (i, k) = (c / 4, c % 4);
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    (month as u32, day as u32)
}

impl Date {
    pub fn days(&self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }
    /// Monat · 100 + Tag
    pub fn md(&self) -> u32 {
        self.month * 100 + self.day
    }
    pub fn new_year(&self) -> bool {
        matches!(self.md(), 1231 | 101)
    }
    /// Karfreitag bis Ostermontag
    pub fn easter(&self) -> bool {
        if self.month == 0 {
            return false;
        }
        let (m, d) = easter_sunday(self.year);
        let diff = self.days() - days_from_civil(self.year, m, d);
        (-2..=1).contains(&diff)
    }
    pub fn halloween(&self) -> bool {
        self.month == 10 && self.day >= 24
    }
    pub fn birthday(&self, e: &Extras) -> bool {
        if !e.geburtstag || e.geburtstag_datum.is_empty() {
            return false;
        }
        let mut parts = e.geburtstag_datum.split('.').map(|p| p.trim().parse::<u32>().ok());
        matches!((parts.next().flatten(), parts.next().flatten()), (Some(d), Some(m)) if d == self.day && m == self.month)
    }
}

/// „Extras kurz zeigen“: nacheinander je 3 Sekunden
pub const PREVIEW_PHASES: [&str; 13] =
    ["santa", "lights", "sparkler", "party", "valentine", "spring", "easter", "summer", "martin", "halloween", "snow", "rain", "sun"];
pub const PREVIEW_MS: f64 = PREVIEW_PHASES.len() as f64 * 3000.0;

/// welche Vorschau gerade läuft (`until` = Ende der Vorschau)
pub fn preview_phase(t: f64, until: f64) -> Option<&'static str> {
    if until <= t {
        return None;
    }
    let i = ((t - (until - PREVIEW_MS)) / 3000.0).floor().max(0.0) as usize;
    Some(PREVIEW_PHASES[i.min(PREVIEW_PHASES.len() - 1)])
}

/// Saison-Teil an? (wie `seasonOn`)
pub fn season_on(what: &str, d: &Date, e: &Extras, preview: Option<&str>) -> bool {
    if let Some(p) = preview {
        return p == what;
    }
    // ohne Datum (noch nicht gesetzt) nichts
    if !e.saison || d.month == 0 {
        return false;
    }
    let (md, h) = (d.md(), d.hour);
    match what {
        "lights" => d.month == 12 || md <= 106,
        "sparkler" => (md == 1231 && h >= 18.0) || (md == 101 && h < 3.0),
        "fireworks" => (md == 1231 && h >= 23.95) || (md == 101 && h < 0.5),
        "valentine" => md == 214,
        "spring" => (320..=531).contains(&md) && !d.easter(),
        "summer" => (621..=831).contains(&md),
        "martin" => d.month == 11 && d.day <= 11 && (h >= 16.5 || h < 1.0),
        _ => false,
    }
}

/// Schnee im Winter: Dezember bis Februar jeder dritte Tag (auch ohne Wetter-Ort)
pub fn winter_snow(d: &Date, e: &Extras, preview: Option<&str>) -> bool {
    if preview == Some("snow") {
        return true;
    }
    if !e.winterschnee || d.month == 0 || (d.month != 12 && d.month > 2) {
        return false;
    }
    d.days().rem_euclid(3) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ostern_und_feiertage() {
        assert_eq!(easter_sunday(2024), (3, 31));
        assert_eq!(easter_sunday(2025), (4, 20));
        assert_eq!(easter_sunday(2026), (4, 5));
        assert_eq!(easter_sunday(2027), (3, 28));
        let d = |m, day, hour| Date { year: 2026, month: m, day, hour };
        assert!(d(4, 3, 12.0).easter() && d(4, 6, 12.0).easter() && !d(4, 7, 12.0).easter() && !d(4, 2, 12.0).easter());
        assert!(d(10, 24, 0.0).halloween() && !d(10, 23, 0.0).halloween());
        let e = Extras::default();
        assert!(season_on("lights", &d(12, 1, 9.0), &e, None) && season_on("lights", &d(1, 6, 9.0), &e, None));
        assert!(!season_on("lights", &d(1, 7, 9.0), &e, None));
        assert!(season_on("sparkler", &d(12, 31, 18.5), &e, None) && !season_on("sparkler", &d(12, 31, 17.0), &e, None));
        assert!(season_on("fireworks", &d(1, 1, 0.2), &e, None));
        assert!(season_on("martin", &d(11, 11, 17.0), &e, None) && !season_on("martin", &d(11, 12, 17.0), &e, None));
        assert!(!season_on("spring", &d(4, 5, 12.0), &e, None) && season_on("spring", &d(5, 1, 12.0), &e, None));
        assert!(!season_on("summer", &d(7, 1, 12.0), &Extras { saison: false, ..Extras::default() }, None));
        assert!(season_on("summer", &d(1, 1, 12.0), &e, Some("summer")));
        let b = Extras { geburtstag_datum: "22.12.".into(), ..Extras::default() };
        assert!(d(12, 22, 0.0).birthday(&b) && !d(12, 23, 0.0).birthday(&b));
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2026, 12, 22), 20809);
        let snowy = (1..=31).filter(|day| winter_snow(&d(12, *day, 12.0), &e, None)).count();
        assert!((10..=11).contains(&snowy));
        assert!(!winter_snow(&d(3, 3, 12.0), &e, None));
        assert_eq!(preview_phase(1000.0, 1000.0 + PREVIEW_MS - 1.0), Some("santa"));
        assert_eq!(preview_phase(1000.0, 1000.0 + 1.0), Some("sun"));
        assert_eq!(preview_phase(1000.0, 900.0), None);
        assert!(!season_on("lights", &Date::default(), &e, None) && !winter_snow(&Date::default(), &e, None));
    }

    #[test]
    fn extras_lesen() {
        let mut s = Settings::load(std::path::Path::new("/gibt/es/nicht.json"));
        s.data = serde_json::from_value(serde_json::json!({
            "extras": { "ostern": false, "wetter": true, "geburtstagDatum": "1.2.", "ort": { "name": "Berlin, Berlin", "lat": 52.5, "lon": 13.4 } }
        }))
        .unwrap();
        let e = Extras::from_settings(&s);
        assert!(!e.ostern && e.wetter && e.weihnachten);
        assert_eq!(e.ort.as_ref().map(|o| o.lat), Some(52.5));
        assert!(Date { year: 2027, month: 2, day: 1, hour: 0.0 }.birthday(&e));
    }
}
