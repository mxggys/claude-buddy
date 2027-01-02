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

/// Spiel-Statistik (gefuettert, gestreichelt, …) mit Stufen-Abzeichen; `true`: neues Abzeichen
pub fn count_stat(s: &mut Settings, key: &str, day: &str) -> bool {
    let steps: &[u64] = match key {
        "gefuettert" => &[10, 50, 100, 500],
        "gestreichelt" => &[10, 50, 200, 1000],
        "ball" => &[25, 100, 500, 2000],
        "abgeklatscht" | "geworfen" => &[10, 50, 200],
        "koerbe" => &[5, 25, 100, 500],
        _ => return false,
    };
    match key {
        "gestreichelt" => trait_point(s, "kuschel", 1.0, day),
        "gefuettert" => trait_point(s, "kuschel", 2.0, day),
        "ball" => trait_point(s, "spiel", 0.2, day),
        "geworfen" => trait_point(s, "spiel", 0.5, day),
        _ => trait_point(s, "spiel", 1.0, day),
    }
    let z = s.object_mut("spielzeit");
    let n = num(z, key) as u64 + 1;
    z.insert(key.into(), json!(n));
    let tage = s.object_mut("tage");
    let today = tage.entry(day).or_insert_with(|| json!({ "min": 0, "gefuettert": 0, "gestreichelt": 0, "ball": 0 }));
    if let Some(o) = today.as_object_mut() {
        if let Some(v) = o.get(key).and_then(|v| v.as_f64()) {
            o.insert(key.into(), json!(v + 1.0));
        }
    }
    let badge = format!("{key}:{n}");
    let earned = s.data.get("spielAbzeichen").and_then(|a| a.get(&badge)).is_some();
    if steps.contains(&n) && !earned {
        s.object_mut("spielAbzeichen").insert(badge, json!(day));
        return true;
    }
    false
}

/// Laune (0…100) ändern; `true`, wenn sich die gerundete Zahl geändert hat
pub fn change_mood(s: &mut Settings, delta: f64, now_ms: f64) -> bool {
    if !s.bool_or("launeAn", true) {
        return false;
    }
    let before = s.num("laune").unwrap_or(70.0);
    let after = (before + delta.clamp(-20.0, 20.0)).clamp(0.0, 100.0);
    s.set_later("laune", json!(after));
    if delta > 0.0 {
        s.set_later("launeZeit", json!(now_ms));
    }
    before.round() != after.round()
}

/// ohne Beachtung sinkt die Laune: 3 Punkte je halbe Stunde (auch während das Programm aus war, höchstens 30)
pub fn decay_mood(s: &mut Settings, now_ms: f64) -> bool {
    if !s.bool_or("launeAn", true) {
        return false;
    }
    let since = now_ms - s.num("launeZeit").filter(|v| *v > 0.0).unwrap_or(now_ms);
    let steps = (since / 1_800_000.0).floor().min(10.0);
    if steps < 1.0 {
        return false;
    }
    s.set_later("launeZeit", json!(now_ms));
    let before = s.num("laune").unwrap_or(70.0);
    s.set_later("laune", json!((before - 3.0 * steps).clamp(0.0, 100.0)));
    true
}

pub fn mood_word(v: f64) -> &'static str {
    match v {
        v if v >= 80.0 => "überglücklich",
        v if v >= 60.0 => "fröhlich",
        v if v >= 40.0 => "okay",
        v if v >= 20.0 => "traurig",
        _ => "sehr traurig",
    }
}

/// Einstellungs-Schlüssel je Platz
pub fn slot_key(slot: &str) -> &'static str {
    match slot {
        "mund" => "zubehoerMund",
        "hand" => "zubehoerHand",
        "hals" => "zubehoerHals",
        "begleiter" => "zubehoerBegleiter",
        "effekt" => "zubehoerEffekt",
        _ => "zubehoer",
    }
}

fn list(s: &Settings, key: &str) -> Vec<String> {
    s.data.get(key).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default()
}

/// heute liegt ein Geschenk bereit
pub fn gift_ready(s: &Settings, day: &str) -> bool {
    s.str_or("geschenkTag", "") != day
}

/// heute golden? jedes 10. Geschenk sicher, sonst etwa jeder neunte Tag (solange noch goldene Teile fehlen)
pub fn golden_today(s: &Settings, day: &str) -> bool {
    let n = days_between("1970-01-01", day);
    let have = list(s, "sammlung");
    let missing = crate::scene::ITEMS.iter().any(|i| i.3 && !have.iter().any(|h| h == i.0));
    missing && ((s.num("geschenkAnzahl").unwrap_or(0.0) as i64) % 10 == 9 || n % 9 == 4)
}

/// Geschenk öffnen: (Teil, golden, Gold-Variante eines Teils); `rand` liefert 0…1
pub fn open_gift(s: &mut Settings, day: &str, now_ms: f64, mut rand: impl FnMut() -> f64) -> Option<(Option<&'static str>, bool, bool)> {
    if !gift_ready(s, day) {
        return None;
    }
    let golden = golden_today(s, day);
    s.set_later("geschenkTag", json!(day));
    let count = s.num("geschenkAnzahl").unwrap_or(0.0) + 1.0;
    s.set_later("geschenkAnzahl", json!(count));
    let mut have = list(s, "sammlung");
    let mut gold = list(s, "goldTeile");
    let items = crate::scene::ITEMS;
    let mut missing: Vec<_> = items.iter().filter(|i| i.3 == golden && !have.iter().any(|h| h == i.0)).collect();
    if missing.is_empty() {
        missing = items.iter().filter(|i| !have.iter().any(|h| h == i.0)).collect();
    }
    let pick = |n: usize, r: f64| ((r * n as f64) as usize).min(n.saturating_sub(1));
    // ganz selten (oder wenn schon alles da ist): ein gesammeltes Teil in Gold
    let goldable: Vec<_> = items.iter().filter(|i| i.2 != "effekt" && have.iter().any(|h| h == i.0) && !gold.iter().any(|g| g == i.0)).collect();
    if !goldable.is_empty() && (missing.is_empty() || rand() < 0.06) {
        let it = goldable[pick(goldable.len(), rand())];
        gold.push(it.0.to_string());
        s.set_later("goldTeile", json!(gold));
        change_mood(s, 12.0, now_ms);
        s.flush();
        return Some((Some(it.0), true, true));
    }
    let mut item = None;
    if !missing.is_empty() {
        let it = missing[pick(missing.len(), rand())];
        have.push(it.0.to_string());
        // nur in die Sammlung: anlegen tust du es selbst
        s.set_later("sammlung", json!(have));
        item = Some(it.0);
    }
    change_mood(s, 10.0, now_ms);
    s.flush();
    Some((item, golden, false))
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

/// Persönlichkeit für die Figur: Anteile, Ausprägung (ab 80 Punkten voll), stärkste Seite (ab 25 % Ausprägung und 40 % Anteil)
pub fn trait_of(s: &Settings) -> crate::pet::Trait {
    let c = s.data.get("charakter").and_then(|v| v.as_object());
    let n = |k: &str| c.and_then(|c| c.get(k)).and_then(|v| v.as_f64()).unwrap_or(0.0);
    let (a, b, f) = (n("spiel"), n("kuschel"), n("fleiss"));
    let total = a + b + f;
    let share = |v: f64| if total > 0.0 { v / total } else { 0.0 };
    let strength = (total / 80.0).min(1.0);
    let ranked = [(share(a), "spiel"), (share(b), "kuschel"), (share(f), "fleiss")];
    let best = ranked.iter().fold(ranked[0], |m, x| if x.0 > m.0 { *x } else { m });
    crate::pet::Trait { spiel: share(a), kuschel: share(b), fleiss: share(f), strength, top: (strength >= 0.25 && best.0 >= 0.4).then_some(best.1) }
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
    fn laune_und_spiel() {
        let (mut s, dir) = temp();
        s.set_later("laune", json!(50));
        assert!(change_mood(&mut s, 15.0, 1000.0));
        assert_eq!(s.num("laune"), Some(65.0));
        assert!(decay_mood(&mut s, 1000.0 + 3.0 * 1_800_000.0));
        assert_eq!(s.num("laune"), Some(56.0));
        assert_eq!(mood_word(56.0), "okay");
        let mut badge = false;
        for _ in 0..10 {
            badge = count_stat(&mut s, "gefuettert", "2026-12-22");
        }
        assert!(badge);
        assert_eq!(s.data["tage"]["2026-12-22"]["gefuettert"], 10.0);
        assert_eq!(s.data["charakter"]["kuschel"], 20.0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn geschenk() {
        let (mut s, dir) = temp();
        assert!(gift_ready(&s, "2026-12-22"));
        // getragenes Teil bleibt, das neue kommt nur in die Sammlung
        s.set_later("zubehoerMund", json!("CIGARETTE"));
        let mut r = 0.3;
        let got = open_gift(&mut s, "2026-12-22", 1000.0, || {
            r = (r * 7.31) % 1.0;
            r
        })
        .unwrap();
        let item = got.0.unwrap();
        let it = crate::scene::ITEMS.iter().find(|i| i.0 == item).unwrap();
        assert_ne!(s.data.get(slot_key(it.2)).and_then(|v| v.as_str()), Some(item), "Geschenk wurde angelegt");
        assert_eq!(s.data["zubehoerMund"], "CIGARETTE");
        assert_eq!(s.data["sammlung"][0], item);
        assert!(open_gift(&mut s, "2026-12-22", 1000.0, || 0.5).is_none(), "nur eins am Tag");
        assert!(!gift_ready(&s, "2026-12-22"));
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
