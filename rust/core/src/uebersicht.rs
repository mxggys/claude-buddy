//! Was das Einstellungsfenster auf „Statistik“ zeigt (wie `settingsState` der Electron-Version): Tagesbilanz als
//! Balken, Tasten, Spielzeit, Charakter und Abzeichen. Nur lesen, nichts ändern.

use serde_json::Value;

use crate::pet::fmt_min;
use crate::settings::Settings;
use crate::stats::BADGES;

/// Spiel-Statistik: Schlüssel, Anzeige, Stufen der Abzeichen
pub const PLAY_STATS: &[(&str, &str, &[u64])] = &[
    ("gefuettert", "Gefüttert", &[10, 50, 100, 500]),
    ("gestreichelt", "Gestreichelt", &[10, 50, 200, 1000]),
    ("ball", "Ballkontakte", &[25, 100, 500, 2000]),
    ("abgeklatscht", "Abgeklatscht", &[10, 50, 200]),
    ("geworfen", "Geworfen", &[10, 50, 200]),
    ("koerbe", "Körbe getroffen", &[5, 25, 100, 500]),
];

/// Namen der Programm-Arten
pub fn app_name(cat: &str) -> &str {
    match cat {
        "code" => "Code",
        "video" => "Videos",
        "musik" => "Musik",
        "spiel" => "Spiele",
        "chat" => "Chat",
        "meeting" => "Meetings",
        "office" => "Office",
        "browser" => "Browser",
        "claude" => "Claude",
        other => other,
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Today {
    /// Minuten am PC und als Text
    pub min: f64,
    pub text: String,
    /// je Art (ab 1 Minute, die größten zuerst): Name, Minuten, Text
    pub cats: Vec<(String, f64, String)>,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Character {
    /// Anteile 0…1: verspielt, gemütlich, fleißig
    pub spiel: f64,
    pub kuschel: f64,
    pub fleiss: f64,
    /// wie ausgeprägt (0 am Anfang, 1 ab 80 Punkten)
    pub strength: f64,
    /// stärkste Seite, wenn schon deutlich
    pub top: Option<&'static str>,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Overview {
    pub today: Today,
    pub keys_today: u64,
    pub keys_total: u64,
    pub keys_record: u64,
    /// „Zusammen verbracht“
    pub together: String,
    /// Spielzeit: Anzeige, Anzahl
    pub play: Vec<(&'static str, u64)>,
    pub character: Character,
    /// Tasten-Abzeichen: Meilenstein, erreicht am (oder „früher“)
    pub badges: Vec<(u64, Option<String>)>,
    /// Spiel-Abzeichen: Text, erreicht
    pub play_badges: Vec<(String, bool)>,
    /// Wochenrückblick der letzten 7 Tage
    pub week: Vec<String>,
}

/// „3 Std. 20 Min.“, „45 Min.“, „120 Std.“
pub fn format_duration(min: f64) -> String {
    let h = (min / 60.0).floor() as u64;
    let m = (min % 60.0).floor() as u64;
    if h == 0 {
        format!("{m} Min.")
    } else if h >= 100 {
        format!("{} Std.", thousands(h))
    } else {
        format!("{h} Std. {m} Min.")
    }
}

/// Zahl mit Tausenderpunkten: 12.345
pub fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// Tag aus „Tagen seit 1.1.1970“ (Umkehrung von `kalender::days_from_civil`)
fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = (yoe + era * 400 + i64::from(m <= 2)) as i32;
    (y, m, d)
}

/// Schlüssel eines Tages wie in den Einstellungen: „2026-12-22“
pub fn day_key_of(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

/// „2026-12-22“ → Tage seit 1.1.1970
pub fn day_number(key: &str) -> Option<i64> {
    let mut it = key.split('-').map(|p| p.parse::<i64>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    Some(crate::kalender::days_from_civil(y as i32, m as u32, d as u32))
}

/// Wochentag (0 = Sonntag) eines Tages seit 1.1.1970 (ein Donnerstag)
pub fn weekday_of(days: i64) -> u32 {
    (days + 4).rem_euclid(7) as u32
}

/// Wochenrückblick der letzten 7 Tage bis `today` (Tage seit 1970), wie `weekLines` in Electron
pub fn week_lines(s: &Settings, today: i64) -> Vec<String> {
    const DAYS: [&str; 7] = ["Sonntag", "Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag"];
    let keys_of = s.data.get("zaehler").and_then(|z| z.get("tage"));
    let tage = s.data.get("tage");
    let (mut keys, mut min, mut fed, mut pet, mut ball) = (0u64, 0.0, 0.0, 0.0, 0.0);
    let mut best: Option<(i64, u64)> = None;
    for i in 0..7 {
        let day = today - i;
        let k = day_key_of(day);
        let n_keys = keys_of.and_then(|t| t.get(&k)).and_then(|v| v.as_u64()).unwrap_or(0);
        keys += n_keys;
        if best.is_none_or(|(_, b)| n_keys > b) {
            best = Some((day, n_keys));
        }
        if let Some(d) = tage.and_then(|t| t.get(&k)) {
            min += n(d.get("min"));
            fed += n(d.get("gefuettert"));
            pet += n(d.get("gestreichelt"));
            ball += n(d.get("ball"));
        }
    }
    let mut out = vec![
        format!("{} Tasten · {} zusammen", thousands(keys), format_duration(min)),
        format!("{}× gefüttert · {}× gestreichelt · {} Ballkontakte", thousands(fed as u64), thousands(pet as u64), thousands(ball as u64)),
    ];
    if let Some((day, k)) = best.filter(|(_, k)| *k > 0) {
        out.push(format!("Bester Tag: {} mit {} Tasten", DAYS[weekday_of(day) as usize], thousands(k)));
    }
    out
}

/// Sonntag, für den der Wochenrückblick fällig ist: Sonntag ab 18 Uhr oder, falls verpasst, Montag bis Mittwoch
pub fn recap_sunday(today: i64, hour: u32) -> Option<i64> {
    match weekday_of(today) {
        0 if hour >= 18 => Some(today),
        w @ 1..=3 => Some(today - w as i64),
        _ => None,
    }
}

fn n(v: Option<&Value>) -> f64 {
    v.and_then(|v| v.as_f64()).unwrap_or(0.0)
}

pub fn overview(s: &Settings, day: &str) -> Overview {
    let get = |k: &str| s.data.get(k);
    // Tagesbilanz
    let z = get("appZeit").filter(|z| z.get("tag").and_then(|v| v.as_str()) == Some(day));
    let pc = z.map_or(0.0, |z| n(z.get("pc")));
    let mut cats: Vec<(String, f64, String)> = z
        .and_then(|z| z.get("cats"))
        .and_then(|c| c.as_object())
        .map(|c| {
            c.iter()
                .filter_map(|(k, v)| {
                    v.as_f64().filter(|sec| *sec >= 60.0).map(|sec| (app_name(k).to_string(), (sec / 60.0).round(), fmt_min(sec / 60.0)))
                })
                .collect()
        })
        .unwrap_or_default();
    cats.sort_by(|a, b| b.1.total_cmp(&a.1));
    let today = Today { min: (pc / 60.0).round(), text: fmt_min(pc / 60.0), cats };
    // Tasten
    let zz = get("zaehler");
    let keys_today = if zz.and_then(|z| z.get("tag")).and_then(|v| v.as_str()) == Some(day) { n(zz.and_then(|z| z.get("heute"))) as u64 } else { 0 };
    let keys_total = n(zz.and_then(|z| z.get("gesamt"))) as u64;
    let keys_record = n(zz.and_then(|z| z.get("rekord"))) as u64;
    // Spielzeit
    let sp = get("spielzeit");
    let play = PLAY_STATS.iter().map(|(k, label, _)| (*label, n(sp.and_then(|z| z.get(*k))) as u64)).collect();
    // Charakter
    let c = get("charakter");
    let (a, b, f) = (n(c.and_then(|c| c.get("spiel"))), n(c.and_then(|c| c.get("kuschel"))), n(c.and_then(|c| c.get("fleiss"))));
    let total = a + b + f;
    let share = |v: f64| if total > 0.0 { v / total } else { 0.0 };
    let strength = (total / 80.0).min(1.0);
    let ranked = [(share(a), "verspielt"), (share(b), "gemütlich"), (share(f), "fleißig")];
    let best = ranked.iter().fold(ranked[0], |m, x| if x.0 > m.0 { *x } else { m });
    let character =
        Character { spiel: share(a), kuschel: share(b), fleiss: share(f), strength, top: (strength >= 0.25 && best.0 >= 0.4).then_some(best.1) };
    // Abzeichen
    let ab = get("abzeichen");
    let badges = BADGES
        .iter()
        .map(|m| {
            let date = ab.and_then(|a| a.get(m.to_string())).and_then(|v| v.as_str()).map(String::from);
            // schon erreicht, aber nicht eingetragen (alte Stände)
            (*m, date.or_else(|| (keys_total >= *m).then(|| "früher".to_string())))
        })
        .collect();
    let sa = get("spielAbzeichen");
    let mut play_badges = Vec::new();
    for (k, label, steps) in PLAY_STATS {
        for step in *steps {
            let got = sa.and_then(|a| a.get(format!("{k}:{step}"))).is_some();
            play_badges.push((format!("{label} {}×", thousands(*step)), got));
        }
    }
    let week = day_number(day).map(|d| week_lines(s, d)).unwrap_or_default();
    Overview {
        today,
        keys_today,
        keys_total,
        keys_record,
        together: format_duration(n(get("laufzeitMin"))),
        play,
        character,
        badges,
        play_badges,
        week,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wochenrueckblick() {
        use crate::kalender::days_from_civil;
        let today = days_from_civil(2026, 12, 23);
        assert_eq!(day_key_of(today), "2026-12-23");
        assert_eq!(day_number("2026-12-23"), Some(today));
        assert_eq!(weekday_of(today), 3); // Mittwoch
        assert_eq!(recap_sunday(today, 10), Some(days_from_civil(2026, 12, 20)));
        assert_eq!(recap_sunday(days_from_civil(2026, 12, 20), 17), None);
        assert_eq!(recap_sunday(days_from_civil(2026, 12, 24), 20), None);
        let mut st = Settings::load(std::path::Path::new("/gibt/es/nicht.json"));
        st.data = serde_json::from_str(r#"{"zaehler":{"tage":{"2026-12-23":100,"2026-12-21":900,"2026-12-10":5000}},"tage":{"2026-12-22":{"min":125,"gefuettert":3,"gestreichelt":4,"ball":12}}}"#).unwrap();
        let l = week_lines(&st, today);
        assert_eq!(l[0], "1.000 Tasten · 2 Std. 5 Min. zusammen");
        assert_eq!(l[1], "3× gefüttert · 4× gestreichelt · 12 Ballkontakte");
        assert_eq!(l[2], "Bester Tag: Montag mit 900 Tasten");
    }
    use serde_json::json;

    #[test]
    fn statistik_lesen() {
        let mut s = Settings::load(std::path::Path::new("/nicht/da/einstellungen.json"));
        s.data = serde_json::from_value(json!({
            "appZeit": { "tag": "2026-12-22", "pc": 7260, "cats": { "code": 3600, "musik": 1800, "video": 30 } },
            "zaehler": { "tag": "2026-12-22", "heute": 1234, "gesamt": 52000, "rekord": 9000 },
            "spielzeit": { "gefuettert": 12, "ball": 3 },
            "charakter": { "spiel": 10, "kuschel": 60, "fleiss": 10 },
            "abzeichen": { "10000": "2026-10-18" },
            "spielAbzeichen": { "gefuettert:10": "2026-11-01" },
            "laufzeitMin": 200
        }))
        .unwrap();
        let o = overview(&s, "2026-12-22");
        assert_eq!(o.today.text, "2 h 1 min");
        assert_eq!(o.today.cats.len(), 2);
        assert_eq!(o.today.cats[0], ("Code".to_string(), 60.0, "1 h".to_string()));
        assert_eq!((o.keys_today, o.keys_total, o.keys_record), (1234, 52000, 9000));
        assert_eq!(o.play[0], ("Gefüttert", 12));
        assert_eq!(o.character.top, Some("gemütlich"));
        assert!((o.character.kuschel - 0.75).abs() < 1e-9);
        assert_eq!(o.badges[0], (1000, Some("früher".into())));
        assert_eq!(o.badges[1], (10000, Some("2026-10-18".into())));
        assert_eq!(o.badges[2], (50000, Some("früher".into())));
        assert_eq!(o.badges[3], (100000, None));
        assert!(o.play_badges[0].1 && !o.play_badges[1].1);
        assert_eq!(o.together, "3 Std. 20 Min.");
        // anderer Tag: heute leer
        let o = overview(&s, "2026-12-23");
        assert_eq!((o.today.min, o.keys_today), (0.0, 0));
        assert_eq!(thousands(1234567), "1.234.567");
        assert_eq!(format_duration(45.5), "45 Min.");
        assert_eq!(format_duration(6000.0), "100 Std.");
    }
}
