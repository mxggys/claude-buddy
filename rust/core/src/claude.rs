//! Claude-Code-Begleiter (wie `claudecode.js`): merkt an den Verlaufsdateien, die Claude Code ohnehin schreibt
//! (`%USERPROFILE%\.claude\projects\<Projekt>\<Sitzung>.jsonl`), ob Claude arbeitet, fertig ist oder auf dich
//! wartet. Liest nur das Ende der Dateien, verändert nichts, nichts verlässt den PC. Dateizugriff macht das Programm.

use crate::pet::Claude;
use serde_json::{Value, json};
use std::collections::HashMap;

/// Claude stellt dir eine Frage
const ASK_TOOLS: [&str; 2] = ["AskUserQuestion", "ExitPlanMode"];
/// laufen sofort: hängen sie, wartet Claude auf deine Erlaubnis
const INSTANT_TOOLS: [&str; 5] = ["Edit", "Write", "MultiEdit", "NotebookEdit", "WebFetch"];
const PERMISSION_AFTER: f64 = 12_000.0;
/// so lange nichts geschrieben: Sitzung gilt als beendet
pub const STALE_AFTER: f64 = 10.0 * 60_000.0;
/// kurze Antworten zählen nicht als „fertig“
const DONE_MIN: f64 = 20_000.0;
/// so viel vom Dateiende lesen
pub const TAIL: u64 = 96 * 1024;
/// Signal-Datei der Hooks
pub const MARK: &str = "claude-buddy.signal";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Turn {
    End,
    Busy,
    Tool(String),
}

/// letzter Schritt im Verlauf
pub fn last_turn(text: &str) -> Option<Turn> {
    for line in text.lines().rev() {
        let line = line.trim();
        if !line.starts_with('{') {
            continue;
        }
        let Ok(d) = serde_json::from_str::<Value>(line) else { continue }; // erste Zeile ist oft abgeschnitten
        if d.get("isSidechain").and_then(|v| v.as_bool()) == Some(true) {
            continue;
        }
        match d.get("type").and_then(|v| v.as_str()) {
            Some("assistant") => {
                let m = d.get("message");
                let stop = m.and_then(|m| m.get("stop_reason")).and_then(|v| v.as_str());
                if matches!(stop, Some("end_turn" | "stop_sequence" | "refusal")) {
                    return Some(Turn::End);
                }
                let tool = m
                    .and_then(|m| m.get("content"))
                    .and_then(|c| c.as_array())
                    .and_then(|c| c.iter().find(|x| x.get("type").and_then(|v| v.as_str()) == Some("tool_use")));
                return Some(match tool {
                    Some(t) => Turn::Tool(t.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string()),
                    None => Turn::Busy,
                });
            }
            Some("user") => {
                let c = d.get("message").and_then(|m| m.get("content"));
                let text = match c {
                    Some(Value::String(s)) => s.clone(),
                    Some(Value::Array(a)) => a
                        .iter()
                        .filter(|x| x.get("type").and_then(|v| v.as_str()) == Some("text"))
                        .filter_map(|x| x.get("text").and_then(|v| v.as_str()))
                        .collect(),
                    _ => String::new(),
                };
                let cmd = text.trim_start();
                if text.contains("[Request interrupted by user")
                    || cmd.starts_with("<local-command")
                    || cmd.starts_with("<command-name")
                    || cmd.starts_with("<command-message")
                {
                    return Some(Turn::End);
                }
                return Some(Turn::Busy);
            }
            _ => {}
        }
    }
    None
}

#[derive(Clone, Copy, Debug, Default)]
struct Info {
    state: Option<Claude>,
    busy_start: f64,
    done_at: f64,
}

/// Was eine Datei gerade hergibt: Änderungszeit (ms) und Ende des Inhalts; `None`, wenn sie weg ist
pub type Look<'a> = &'a dyn Fn(&str) -> Option<(f64, String)>;

/// merkt sich die laufenden Sitzungen; `tick` alle 1,5 s
#[derive(Debug, Default)]
pub struct Tracker {
    files: HashMap<String, Info>,
    pub state: Claude,
    waiting_since: f64,
}

/// Ergebnis eines Durchgangs: neuer Zustand (wenn geändert) und fertige Arbeiten (Dauer in ms)
#[derive(Debug, Default, PartialEq)]
pub struct Tick {
    pub changed: Option<Claude>,
    pub done: Vec<f64>,
}

impl Tracker {
    /// neue oder geänderte Sitzungsdatei
    pub fn touch(&mut self, file: &str) {
        if file.ends_with(".jsonl") {
            self.files.entry(file.to_string()).or_default();
        }
    }
    pub fn watching(&self) -> usize {
        self.files.len()
    }

    /// Wort aus der Signal-Datei (nur mit „genauer verbinden“)
    pub fn signal(&mut self, word: &str, now: f64) -> Vec<f64> {
        let mut done = Vec::new();
        if word == "warten" {
            self.waiting_since = now;
        }
        if word == "fertig" {
            self.waiting_since = 0.0;
            for info in self.files.values_mut() {
                if info.busy_start > 0.0 && now - info.busy_start >= DONE_MIN {
                    done.push(now - info.busy_start);
                }
                info.busy_start = 0.0;
                info.done_at = now;
            }
        }
        done
    }

    pub fn tick(&mut self, now: f64, look: Look) -> Tick {
        let mut out = Tick::default();
        let mut next = Claude::Idle;
        let keys: Vec<String> = self.files.keys().cloned().collect();
        for file in keys {
            let Some((mtime, text)) = look(&file) else {
                self.files.remove(&file);
                continue;
            };
            if now - mtime > STALE_AFTER {
                self.files.remove(&file);
                continue;
            }
            let Some(info) = self.files.get_mut(&file) else { continue };
            let mut s = match last_turn(&text) {
                None | Some(Turn::End) => Claude::Idle,
                Some(Turn::Tool(name)) if ASK_TOOLS.contains(&name.as_str()) => Claude::Question,
                Some(Turn::Tool(name)) if INSTANT_TOOLS.contains(&name.as_str()) && now - mtime > PERMISSION_AFTER => Claude::Question,
                _ => Claude::Working,
            };
            if self.waiting_since > 0.0 && s == Claude::Working && mtime <= self.waiting_since + 500.0 {
                s = Claude::Question;
            }
            if info.done_at > 0.0 && s == Claude::Working && mtime <= info.done_at + 500.0 {
                s = Claude::Idle; // Hook war schneller als der Verlauf
            }
            if s == Claude::Working && info.busy_start == 0.0 {
                info.busy_start = now;
            }
            if s == Claude::Idle && info.state.is_some_and(|st| st != Claude::Idle) {
                if info.busy_start > 0.0 && now - info.busy_start >= DONE_MIN {
                    out.done.push(now - info.busy_start);
                }
                info.busy_start = 0.0;
            }
            info.state = Some(s);
            if s == Claude::Question {
                next = Claude::Question;
            } else if s == Claude::Working && next == Claude::Idle {
                next = Claude::Working;
            }
        }
        if next != Claude::Question && !(self.waiting_since > 0.0 && now - self.waiting_since < 2000.0) {
            self.waiting_since = 0.0;
        }
        if next != self.state {
            self.state = next;
            out.changed = Some(next);
        }
        out
    }
}

// ---------- Genauer verbinden (freiwillig, per Knopf) ----------
// Trägt zwei kleine Hooks in die Claude-Code-Einstellungen ein: „Stop“ (fertig) und „Notification“ bei
// Erlaubnis-Fragen. Sie hängen nur ein Wort an die Signal-Datei an. Lässt sich wieder entfernen.

fn hook_cmd(word: &str) -> String {
    format!("printf '{word}\\n' >> \"${{CLAUDE_CONFIG_DIR:-$HOME/.claude}}/{MARK}\"")
}
fn ours(entry: &Value) -> bool {
    entry
        .get("hooks")
        .and_then(|h| h.as_array())
        .is_some_and(|h| h.iter().any(|x| x.get("command").and_then(|c| c.as_str()).is_some_and(|c| c.contains(MARK))))
}

/// sind beide Hooks eingetragen?
pub fn hooks_installed(settings: &Value) -> bool {
    let h = settings.get("hooks");
    ["Stop", "Notification"].iter().all(|k| h.and_then(|h| h.get(*k)).and_then(|v| v.as_array()).is_some_and(|a| a.iter().any(ours)))
}

/// Hooks ein- oder austragen; eigene Einträge bleiben
pub fn set_hooks(settings: &mut Value, on: bool) {
    if !settings.is_object() {
        *settings = json!({});
    }
    let Some(s) = settings.as_object_mut() else { return };
    let mut hooks = s.get("hooks").and_then(|h| h.as_object()).cloned().unwrap_or_default();
    for k in ["Stop", "Notification"] {
        let mut list: Vec<Value> = hooks.get(k).and_then(|v| v.as_array()).cloned().unwrap_or_default();
        list.retain(|e| !ours(e));
        if on {
            list.push(if k == "Stop" {
                json!({ "hooks": [{ "type": "command", "command": hook_cmd("fertig") }] })
            } else {
                json!({ "matcher": "permission_prompt|elicitation_dialog", "hooks": [{ "type": "command", "command": hook_cmd("warten") }] })
            });
        }
        if list.is_empty() {
            hooks.remove(k);
        } else {
            hooks.insert(k.to_string(), Value::Array(list));
        }
    }
    if hooks.is_empty() {
        s.remove("hooks");
    } else {
        s.insert("hooks".into(), Value::Object(hooks));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(v: Value) -> String {
        format!("{v}\n")
    }

    #[test]
    fn verlauf_auswerten() {
        let busy = line(json!({"type":"assistant","message":{"content":[{"type":"text","text":"…"}]}}));
        let tool = line(json!({"type":"assistant","message":{"content":[{"type":"tool_use","name":"AskUserQuestion"}]}}));
        let end = line(json!({"type":"assistant","message":{"stop_reason":"end_turn","content":[]}}));
        let side = line(json!({"type":"assistant","isSidechain":true,"message":{"stop_reason":"end_turn"}}));
        assert_eq!(last_turn(&format!("{{abgeschnitten\n{busy}")), Some(Turn::Busy));
        assert_eq!(last_turn(&format!("{busy}{side}")), Some(Turn::Busy));
        assert_eq!(last_turn(&tool), Some(Turn::Tool("AskUserQuestion".into())));
        assert_eq!(last_turn(&end), Some(Turn::End));
        let stop = line(json!({"type":"user","message":{"content":"[Request interrupted by user]"}}));
        assert_eq!(last_turn(&stop), Some(Turn::End));

        // arbeitet 30 s, dann fertig
        let text = std::cell::RefCell::new((0.0, busy.clone()));
        let look = |_: &str| Some(text.borrow().clone());
        let mut tr = Tracker::default();
        tr.touch("a.jsonl");
        tr.touch("notiz.txt");
        assert_eq!(tr.watching(), 1);
        assert_eq!(tr.tick(1000.0, &look).changed, Some(Claude::Working));
        *text.borrow_mut() = (30_000.0, end.clone());
        let r = tr.tick(31_000.0, &look);
        assert_eq!(r.changed, Some(Claude::Idle));
        assert_eq!(r.done, vec![30_000.0]);
        // Frage
        *text.borrow_mut() = (40_000.0, tool);
        assert_eq!(tr.tick(41_000.0, &look).changed, Some(Claude::Question));
        // Bearbeiten hängt: wartet auf Erlaubnis
        *text.borrow_mut() = (50_000.0, line(json!({"type":"assistant","message":{"content":[{"type":"tool_use","name":"Edit"}]}})));
        assert_eq!(tr.tick(51_000.0, &look).changed, Some(Claude::Working));
        assert_eq!(tr.tick(63_000.0, &look).changed, Some(Claude::Question));
        // zu alt: Sitzung vorbei
        assert_eq!(tr.tick(50_000.0 + STALE_AFTER + 1.0, &look).changed, Some(Claude::Idle));
        assert_eq!(tr.watching(), 0);
    }

    #[test]
    fn hooks_ein_und_aus() {
        let mut s = json!({"theme":"dark","hooks":{"Stop":[{"hooks":[{"type":"command","command":"eigenes"}]}]}});
        assert!(!hooks_installed(&s));
        set_hooks(&mut s, true);
        assert!(hooks_installed(&s));
        set_hooks(&mut s, true);
        assert_eq!(s["hooks"]["Stop"].as_array().unwrap().len(), 2);
        set_hooks(&mut s, false);
        assert!(!hooks_installed(&s));
        assert_eq!(s, json!({"theme":"dark","hooks":{"Stop":[{"hooks":[{"type":"command","command":"eigenes"}]}]}}));
    }
}
