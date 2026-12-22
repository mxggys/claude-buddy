//! Zähler und Statistik im Format der Electron-Version (`einstellungen.json`): Tastendrücke (nur die Anzahl),
//! Tagesrekord, Abzeichen, Zeit am PC je Programm-Art, Tagesbilanz, Charakter-Punkte.

use serde_json::{Map, Value, json};

use crate::settings::Settings;

pub const BADGES: &[u64] = &[1000, 10000, 50000, 100000, 250000, 500000, 1000000];

/// was nach einem Tastendruck zu feiern ist
#[derive(Debug, PartialEq, Eq)]
pub enum KeyEvent {
    Badge(u64),
    Record,
}

fn num(m: &Map<String, Value>, k: &str) -> f64 {
    m.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0)
}

/// einen Tastendruck zählen (`day`: „2026-12-22“)
pub fn count_key(s: &mut Settings, day: &str) -> Vec<KeyEvent> {
    let mut out = Vec::new();
    let earned: Vec<String> = s.data.get("abzeichen").and_then(|a| a.as_object()).map(|a| a.keys().cloned().collect()).unwrap_or_default();
    let z = s.object_mut("zaehler");
    if z.get("tag").and_then(|v| v.as_str()) != Some(day) {
        z.insert("tag".into(), json!(day));
        z.insert("heute".into(), json!(0));
    }
    let heute = num(z, "heute") as u64 + 1;
    let gesamt = num(z, "gesamt") as u64 + 1;
    z.insert("heute".into(), json!(heute));
    z.insert("gesamt".into(), json!(gesamt));
    let tage = z.entry("tage").or_insert_with(|| json!({}));
    if let Some(t) = tage.as_object_mut() {
        t.insert(day.into(), json!(heute));
    }
    let rekord = num(z, "rekord") as u64;
    if heute > rekord {
        let other = z.get("rekordTag").and_then(|v| v.as_str()).is_some_and(|d| !d.is_empty() && d != day);
        if other && rekord > 0 {
            out.push(KeyEvent::Record);
        }
        z.insert("rekord".into(), json!(heute));
        z.insert("rekordTag".into(), json!(day));
    }
    if gesamt.is_multiple_of(1000) {
        trait_point(s, "fleiss", 1.0, day);
    }
    if BADGES.contains(&gesamt) && !earned.contains(&gesamt.to_string()) {
        s.object_mut("abzeichen").insert(gesamt.to_string(), json!(day));
        out.push(KeyEvent::Badge(gesamt));
    }
    out
}

/// Tage zwischen zwei „JJJJ-MM-TT“
fn days_between(a: &str, b: &str) -> i64 {
    let n = |d: &str| {
        let p: Vec<i64> = d.split('-').filter_map(|x| x.parse().ok()).collect();
        if p.len() != 3 {
            return 0;
        }
        // Tage seit 1970 (proleptisch gregorianisch)
        let (y, m, dd) = (if p[1] <= 2 { p[0] - 1 } else { p[0] }, p[1], p[2]);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + dd - 1;
        era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy
    };
    n(b) - n(a)
}

/// Charakter-Punkt (spiel, kuschel, fleiss); alte Punkte verblassen um 5 % je Tag
pub fn trait_point(s: &mut Settings, which: &str, n: f64, day: &str) {
    let c = s.object_mut("charakter");
    let last = c.get("tag").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if !last.is_empty() && last != day {
        let days = days_between(&last, day).clamp(1, 60);
        for k in ["spiel", "kuschel", "fleiss"] {
            let v = (num(c, k) * 0.95f64.powi(days as i32) * 100.0).round() / 100.0;
            c.insert(k.into(), json!(v));
        }
    }
    c.insert("tag".into(), json!(day));
    let v = num(c, which) + n;
    c.insert(which.into(), json!(v));
}

/// Zeit am PC zählen (nur wenn jemand da ist: weniger als 5 Minuten ohne Eingabe)
pub fn add_pc_time(s: &mut Settings, day: &str, cat: Option<&str>, secs: f64, idle_secs: f64) {
    if idle_secs >= 300.0 || secs <= 0.0 {
        return;
    }
    let z = s.object_mut("appZeit");
    if z.get("tag").and_then(|v| v.as_str()) != Some(day) {
        z.insert("tag".into(), json!(day));
        z.insert("pc".into(), json!(0));
        z.insert("cats".into(), json!({}));
    }
    let pc = num(z, "pc") + secs;
    z.insert("pc".into(), json!(pc));
    if let Some(cat) = cat {
        let cats = z.entry("cats").or_insert_with(|| json!({}));
        if let Some(c) = cats.as_object_mut() {
            let v = c.get(cat).and_then(|v| v.as_f64()).unwrap_or(0.0) + secs;
            c.insert(cat.into(), json!(v));
        }
    }
}

/// Tagesbilanz ab 20 Uhr, einmal am Tag
pub fn due_summary(s: &mut Settings, day: &str, hour: f64) -> Option<String> {
    if !s.bool_or("pcZeit", true) || hour < 20.0 || s.str_or("bilanzTag", "") == day {
        return None;
    }
    let z = s.data.get("appZeit").and_then(|v| v.as_object())?;
    if z.get("tag").and_then(|v| v.as_str()) != Some(day) {
        return None;
    }
    let cats: Vec<(String, f64)> = z
        .get("cats")
        .and_then(|c| c.as_object())
        .map(|c| c.iter().map(|(k, v)| (k.clone(), v.as_f64().unwrap_or(0.0))).collect())
        .unwrap_or_default();
    let text = crate::pet::summary(num(z, "pc"), &cats)?;
    s.set("bilanzTag", json!(day));
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> (Settings, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("buddy-stats-{}-{}", std::process::id(), rand_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("einstellungen.json");
        std::fs::write(&p, r#"{"zaehler":{"tag":"2026-12-21","heute":5,"gesamt":998,"rekord":5,"rekordTag":"2026-12-20","tage":{}},"abzeichen":{}}"#)
            .unwrap();
        (Settings::load(&p), dir)
    }
    fn rand_id() -> u128 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    }

    #[test]
    fn zaehlt_und_feiert() {
        let (mut s, dir) = temp();
        assert_eq!(count_key(&mut s, "2026-12-22"), vec![]);
        let ev = count_key(&mut s, "2026-12-22");
        assert_eq!(ev, vec![KeyEvent::Badge(1000)]);
        let z = s.data["zaehler"].as_object().unwrap();
        assert_eq!(z["heute"], 2);
        assert_eq!(z["tage"]["2026-12-22"], 2);
        for _ in 0..4 {
            count_key(&mut s, "2026-12-22");
        }
        // 6 > alter Rekord 5 von einem anderen Tag
        assert!(s.data["zaehler"]["rekord"] == 6);
        s.flush();
        let back: Value = serde_json::from_slice(&std::fs::read(dir.join("einstellungen.json")).unwrap()).unwrap();
        assert_eq!(back["zaehler"]["gesamt"], 1004);
        assert_eq!(back["abzeichen"]["1000"], "2026-12-22");
        assert!(back["charakter"]["fleiss"] == 1.0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn tage_dazwischen() {
        assert_eq!(days_between("2026-12-20", "2026-12-22"), 2);
        assert_eq!(days_between("2026-02-28", "2026-03-01"), 1);
        assert_eq!(days_between("2025-12-31", "2026-01-01"), 1);
    }

    #[test]
    fn pc_zeit_und_bilanz() {
        let (mut s, dir) = temp();
        add_pc_time(&mut s, "2026-12-22", Some("code"), 7500.0, 1.0);
        add_pc_time(&mut s, "2026-12-22", None, 3300.0, 1.0);
        add_pc_time(&mut s, "2026-12-22", Some("video"), 999.0, 400.0); // niemand da
        assert_eq!(due_summary(&mut s, "2026-12-22", 19.0), None);
        assert_eq!(due_summary(&mut s, "2026-12-22", 20.5).unwrap(), "Heute 3 h am PC: 2 h 5 min Code");
        assert_eq!(due_summary(&mut s, "2026-12-22", 21.0), None);
        let _ = std::fs::remove_dir_all(dir);
    }
}
