//! Wetter von Open-Meteo (kostenlos, ohne Schlüssel), wie `weather.js`: Ort suchen, aktuelles Wetter,
//! Kurzbeschreibung. Abgefragt wird nur, wenn „Wetter“ an ist und ein Ort eingetragen ist.

use serde_json::Value;

use crate::kalender::Place;

/// alle 15 Minuten neu (Regen ist oft kurz)
pub const EVERY_MS: f64 = 15.0 * 60.0 * 1000.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Weather {
    pub code: i64,
    pub temp: f64,
    pub feels: Option<f64>,
    pub is_day: bool,
    /// gemessener Niederschlag der letzten 15 Minuten
    pub rain_now: bool,
    pub snow_now: bool,
    pub storm: bool,
    /// Regenrisiko dieser Stunde in Prozent
    pub prob: Option<f64>,
    pub cloud: f64,
    pub wind: Option<f64>,
}

/// Adresse für die Ortssuche (Name wird URL-kodiert)
pub fn place_url(query: &str) -> String {
    let mut q = String::new();
    for b in query.trim().bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            q.push(b as char);
        } else {
            q.push_str(&format!("%{b:02X}"));
        }
    }
    format!("https://geocoding-api.open-meteo.com/v1/search?count=1&language=de&name={q}")
}

/// erster Treffer der Ortssuche: „Berlin, Berlin“
pub fn parse_place(json: &str) -> Option<Place> {
    let v: Value = serde_json::from_str(json).ok()?;
    let hit = v.get("results")?.as_array()?.first()?;
    let name = hit.get("name")?.as_str()?;
    let region = hit.get("admin1").or_else(|| hit.get("country")).and_then(|v| v.as_str()).filter(|s| !s.is_empty());
    Some(Place {
        name: region.map_or(name.to_string(), |r| format!("{name}, {r}")),
        lat: hit.get("latitude")?.as_f64()?,
        lon: hit.get("longitude")?.as_f64()?,
    })
}

/// Adresse für das aktuelle Wetter
pub fn weather_url(p: &Place) -> String {
    let fields =
        "temperature_2m,apparent_temperature,weather_code,is_day,precipitation,rain,showers,snowfall,cloud_cover,wind_speed_10m,relative_humidity_2m";
    format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current={fields}&hourly=precipitation_probability&forecast_hours=2&timezone=auto",
        p.lat, p.lon
    )
}

/// Antwort auswerten: der Wetter-Code allein sagt oft „Regen“, obwohl gerade nichts fällt,
/// darum zählt die gemessene Menge (ab 0,1 mm in 15 Minuten)
pub fn parse_weather(json: &str) -> Option<Weather> {
    let v: Value = serde_json::from_str(json).ok()?;
    let c = v.get("current")?;
    let n = |k: &str| c.get(k).and_then(|v| v.as_f64());
    let prob = v.pointer("/hourly/precipitation_probability/0").and_then(|v| v.as_f64());
    let code = c.get("weather_code")?.as_i64()?;
    let wet = n("rain").unwrap_or(0.0) + n("showers").unwrap_or(0.0) + n("precipitation").unwrap_or(0.0);
    let snow_now = n("snowfall").unwrap_or(0.0) > 0.0;
    let rain_now = !snow_now && wet >= 0.1;
    Some(Weather {
        code,
        temp: n("temperature_2m")?,
        feels: n("apparent_temperature"),
        is_day: n("is_day") == Some(1.0),
        rain_now,
        snow_now,
        storm: code >= 95 && (rain_now || prob.unwrap_or(0.0) >= 50.0),
        prob,
        cloud: n("cloud_cover").unwrap_or(0.0),
        wind: n("wind_speed_10m"),
    })
}

impl Weather {
    pub fn rainy(&self) -> bool {
        self.rain_now || self.storm
    }
    pub fn sunny(&self) -> bool {
        self.is_day && self.code <= 1 && self.temp >= 22.0
    }
    /// Kurzbeschreibung: was gerade wirklich passiert
    pub fn describe(&self) -> &'static str {
        if self.storm {
            "Gewitter"
        } else if self.snow_now {
            "es schneit"
        } else if self.rain_now {
            "es regnet"
        } else if self.code == 45 || self.code == 48 {
            "Nebel"
        } else if self.cloud >= 85.0 {
            "bedeckt"
        } else if self.cloud >= 40.0 {
            "bewölkt"
        } else if self.is_day {
            "sonnig"
        } else {
            "klar"
        }
    }
    /// Bild für das Wetter-Schild
    pub fn icon(&self) -> &'static str {
        if self.storm {
            "storm"
        } else if self.snow_now {
            "snow"
        } else if self.rain_now {
            "rain"
        } else if self.cloud >= 40.0 {
            "cloud"
        } else {
            "sun"
        }
    }
    /// Text auf dem Schild: „12°“, mit Regenrisiko ab 10 % („12° 40%“)
    pub fn sign_text(&self) -> String {
        let prob = self.prob.filter(|p| *p >= 10.0).map_or(String::new(), |p| format!(" {}%", p.round()));
        format!("{}°{prob}", self.temp.round())
    }
    /// Zeile für Menü und Einstellungen: „Berlin: 12 °C, bewölkt“
    pub fn line(&self, place: &str) -> String {
        format!("{}: {} °C, {}", place.split(',').next().unwrap_or(place), self.temp.round(), self.describe())
    }
    pub fn more(&self) -> String {
        let mut bits = Vec::new();
        if let Some(f) = self.feels {
            bits.push(format!("gefühlt {} °C", f.round()));
        }
        if let Some(p) = self.prob {
            bits.push(format!("Regenrisiko {} %", p.round()));
        }
        if let Some(w) = self.wind {
            bits.push(format!("Wind {} km/h", w.round()));
        }
        bits.join(" · ")
    }
}

/// Bilder für das Wetter-Schild (7 × 7)
pub fn icon_rows(name: &str) -> [&'static str; 7] {
    match name {
        "cloud" => [".......", "..LLL..", ".LLLLL.", "LLLLLLL", ".LLLLL.", ".......", "......."],
        "rain" => ["..LLL..", ".LLLLL.", "LLLLLLL", ".......", ".c.c.c.", "c.c.c..", "......."],
        "snow" => ["..LLL..", ".LLLLL.", "LLLLLLL", ".......", ".n.n.n.", "n.n.n..", "......."],
        "storm" => ["..LLL..", ".LLLLL.", "LLLLLLL", "...ii..", "..ii...", "...i...", "..i...."],
        _ => ["...i...", ".i...i.", "..iii..", "i.iIi.i", "..iii..", ".i...i.", "...i..."],
    }
}

/// Pixel-Ziffern für das Schild
pub fn digit(ch: char) -> Option<&'static [&'static str]> {
    Some(match ch {
        '0' => &["111", "101", "101", "101", "111"],
        '1' => &["010", "110", "010", "010", "111"],
        '2' => &["111", "001", "111", "100", "111"],
        '3' => &["111", "001", "111", "001", "111"],
        '4' => &["101", "101", "111", "001", "001"],
        '5' => &["111", "100", "111", "001", "111"],
        '6' => &["111", "100", "111", "101", "111"],
        '7' => &["111", "001", "010", "010", "010"],
        '8' => &["111", "101", "111", "101", "111"],
        '9' => &["111", "101", "111", "001", "111"],
        '-' => &["000", "000", "111", "000", "000"],
        '°' => &["11", "11", "00", "00", "00"],
        '%' => &["101", "001", "010", "100", "101"],
        ' ' => &["0", "0", "0", "0", "0"],
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wetter_auswerten() {
        let p = parse_place(r#"{"results":[{"name":"Köln","admin1":"Nordrhein-Westfalen","latitude":50.93,"longitude":6.95}]}"#).unwrap();
        assert_eq!(p.name, "Köln, Nordrhein-Westfalen");
        assert!(parse_place(r#"{"generationtime_ms":0.1}"#).is_none());
        assert_eq!(place_url("Bad Tölz"), "https://geocoding-api.open-meteo.com/v1/search?count=1&language=de&name=Bad%20T%C3%B6lz");
        let json = r#"{"current":{"temperature_2m":11.6,"apparent_temperature":9.2,"weather_code":61,"is_day":1,"precipitation":0.0,
            "rain":0.0,"showers":0.0,"snowfall":0.0,"cloud_cover":90,"wind_speed_10m":14.3},"hourly":{"precipitation_probability":[40,55]}}"#;
        let w = parse_weather(json).unwrap();
        // Code sagt Regen, gemessen fällt aber nichts
        assert!(!w.rain_now && !w.rainy() && !w.storm);
        assert_eq!(w.describe(), "bedeckt");
        assert_eq!(w.sign_text(), "12° 40%");
        assert_eq!(w.line(&p.name), "Köln: 12 °C, bedeckt");
        assert_eq!(w.more(), "gefühlt 9 °C · Regenrisiko 40 % · Wind 14 km/h");
        let storm = parse_weather(&json.replace("\"weather_code\":61", "\"weather_code\":95").replace("\"rain\":0.0", "\"rain\":0.4")).unwrap();
        assert!(storm.storm && storm.rainy());
        assert_eq!(storm.icon(), "storm");
        let snow = parse_weather(&json.replace("\"snowfall\":0.0", "\"snowfall\":0.2")).unwrap();
        assert!(snow.snow_now && !snow.rain_now);
        assert!(weather_url(&p).contains("latitude=50.93&longitude=6.95"));
        assert!(digit('°').is_some() && digit('x').is_none());
    }
}
