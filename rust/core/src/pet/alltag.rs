//! Alltag (aus `04-wetter-licht.js`, `03-feiertage.js`, `09-anzeige.js`): mittippen, Arbeitsphasen, schnelles
//! Tippen, Schweiß, Dosenturm, Programme im Vordergrund, Zeit am PC und Sprechblasen bzw. Symbole.

use super::{Kind, Particle, Pet, State};
use crate::scene::js_round;

/// eine Sprechblase oder ein Symbol über der Figur
#[derive(Clone, Debug, Default)]
pub struct Label {
    pub text: String,
    /// nur ein Zeichen in einer runden Blase (statt Text)
    pub symbol: bool,
    pub at: f64,
    pub until: f64,
}

#[derive(Debug)]
pub struct Alltag {
    pub last_key_at: f64,
    pub wing_down: bool,
    pub pressed_key: Option<(i32, i32)>,
    pub pressed_until: f64,
    pub(super) key_times: Vec<f64>,
    startle_cooldown: f64,
    focus_ms: f64,
    danced: bool,
    /// Beginn der Arbeitsphase (neue Phase nach 5 Minuten ohne Tippen) und nächste Pausen-Erinnerung
    pub work_start: f64,
    pub work_next_at: f64,
    sweat_keys: Vec<f64>,
    pub sweat_until: f64,
    sweat_cooldown: f64,
    /// Dosenturm: Tag und Tasten heute (wird vom Programm gespeichert)
    pub stack_day: i64,
    pub stack_keys: u32,
    pub(super) fizz_acc: f64,
    /// Programm im Vordergrund
    pub app: Option<&'static str>,
    pub app_full: bool,
    app_since: f64,
    app_switches: Vec<f64>,
    commit_at: f64,
    stretched: bool,
    yawn_at: f64,
    pause_at: f64,
    bed_at: f64,
    beat: i64,
    scratch_at: f64,
    look_at: f64,
    heart_at: f64,
    /// Einstellungen
    pub typing_on: bool,
    pub app_reactions: bool,
    pub pc_reactions: bool,
    pub auto_rest: bool,
    pub symbols: bool,
    /// Sprüche, Fragen und Symbole; aus: nur Claude-Meldungen und Fokus-Timer, als Text ohne Emojis
    pub chatty: bool,
    pub label: Label,
    /// eigener Name (Namensschild beim Draufzeigen)
    pub name: String,
    pub name_until: f64,
}

impl Default for Alltag {
    fn default() -> Self {
        Alltag {
            last_key_at: f64::NEG_INFINITY,
            wing_down: false,
            pressed_key: None,
            pressed_until: 0.0,
            key_times: Vec::new(),
            startle_cooldown: 0.0,
            focus_ms: 0.0,
            danced: false,
            work_start: 0.0,
            work_next_at: 0.0,
            sweat_keys: Vec::new(),
            sweat_until: 0.0,
            sweat_cooldown: 0.0,
            stack_day: -1,
            stack_keys: 0,
            fizz_acc: 0.0,
            app: None,
            app_full: false,
            app_since: 0.0,
            app_switches: Vec::new(),
            commit_at: 0.0,
            stretched: false,
            yawn_at: 0.0,
            pause_at: 0.0,
            bed_at: 0.0,
            beat: -1,
            scratch_at: 0.0,
            look_at: 0.0,
            heart_at: 0.0,
            typing_on: true,
            app_reactions: true,
            pc_reactions: true,
            auto_rest: true,
            symbols: true,
            chatty: false,
            label: Label::default(),
            name: String::new(),
            name_until: 0.0,
        }
    }
}

pub const STACK_EVERY: u32 = 300;
pub const STACK_MAX: u32 = 6;

/// Programm-Arten am Fenstertitel erkennen (wie `apps.js`)
pub fn classify(title: &str, fullscreen: bool) -> Option<&'static str> {
    if title.is_empty() || title.contains("Claude Desktop Buddy") || title.contains("Claude Buddy") || title.contains("Desktop Ente") {
        return None;
    }
    let low = title.to_lowercase();
    let word = |w: &str| {
        // ganzes Wort (wie \b in JavaScript)
        let lw = w.to_lowercase();
        low.match_indices(&lw).any(|(i, _)| {
            let before = low[..i].chars().last().is_none_or(|c| !c.is_alphanumeric() && c != '_');
            let after = low[i + lw.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric() && c != '_');
            before && after
        })
    };
    let any = |list: &[&str]| list.iter().any(|w| low.contains(&w.to_lowercase()));
    if title.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == "Claude") {
        return Some("claude");
    }
    if any(&["Microsoft Teams", "Teams-Besprechung", "Google Meet", "Webex", "Skype"]) || word("Zoom") {
        return Some("meeting");
    }
    if any(&["Discord", "WhatsApp", "Telegram", "Signal", "Slack", "Messenger", "Threema"]) {
        return Some("chat");
    }
    if any(&["Spotify", "YouTube Music", "Apple Music", "SoundCloud", "Deezer", "Tidal", "Amazon Music"]) {
        return Some("musik");
    }
    if any(&["YouTube", "Netflix", "Twitch", "Prime Video", "Disney+", "VLC media player", "Crunchyroll", "Joyn", "RTL+", "ZDF", "ARD Mediathek"]) {
        return Some("video");
    }
    if word("Steam")
        || any(&[
            "Epic Games",
            "Minecraft",
            "Fortnite",
            "League of Legends",
            "VALORANT",
            "Counter-Strike",
            "Roblox",
            "Battle.net",
            "Riot Client",
            "EA app",
            "Ubisoft Connect",
            "GOG Galaxy",
            "Xbox",
        ])
    {
        return Some("spiel");
    }
    if word("Cursor")
        || word("vim")
        || any(&[
            "Visual Studio",
            "IntelliJ",
            "PyCharm",
            "WebStorm",
            "Android Studio",
            "Sublime Text",
            "Notepad++",
            "PowerShell",
            "Eingabeaufforderung",
            "Command Prompt",
            "Windows Terminal",
            "Git Bash",
            "GitHub Desktop",
        ])
    {
        return Some("code");
    }
    if any(&[
        "Microsoft Word",
        "Microsoft Excel",
        "PowerPoint",
        "OneNote",
        "Outlook",
        "LibreOffice",
        "Google Docs",
        "Google Tabellen",
        "Google Sheets",
        "Google Präsentationen",
        "Google Slides",
    ]) || title.ends_with(" - Word")
        || title.ends_with(" - Excel")
    {
        return Some("office");
    }
    let edge =
        low.contains("microsoft edge") || low.contains("microsoft\u{a0}edge") || low.contains("microsoftedge") || low.contains("microsoft-edge");
    if edge || any(&["Google Chrome", "Mozilla Firefox", "Brave", "Vivaldi"]) || word("Opera") || title.ends_with("Arc") {
        return Some("browser");
    }
    if fullscreen { Some("spiel") } else { None }
}

/// Minuten → „2 h 5 min“ / „40 min“
pub fn fmt_min(min: f64) -> String {
    let m = js_round(min) as i64;
    if m < 60 {
        format!("{m} min")
    } else if m % 60 != 0 {
        format!("{} h {} min", m / 60, m % 60)
    } else {
        format!("{} h", m / 60)
    }
}

/// Tagesbilanz: Sekunden am PC und je Art → „Heute 3 h am PC: 2 h Code, 40 min Videos“
pub fn summary(pc: f64, cats: &[(String, f64)]) -> Option<String> {
    if pc < 600.0 {
        return None;
    }
    let mut top: Vec<&(String, f64)> = cats.iter().filter(|(_, s)| *s >= 300.0).collect();
    top.sort_by(|a, b| b.1.total_cmp(&a.1));
    let name = |c: &str| match c {
        "code" => "Code",
        "video" => "Videos",
        "musik" => "Musik",
        "spiel" => "Spiele",
        "chat" => "Chat",
        "meeting" => "Meetings",
        "office" => "Office",
        "browser" => "Browser",
        "claude" => "Claude",
        _ => "",
    };
    let parts: Vec<String> =
        top.iter().take(3).map(|(c, s)| format!("{} {}", fmt_min(s / 60.0), if name(c).is_empty() { c.as_str() } else { name(c) })).collect();
    Some(format!("Heute {} am PC{}", fmt_min(pc / 60.0), if parts.is_empty() { String::new() } else { format!(": {}", parts.join(", ")) }))
}

/// Emojis aus einem Text (für den Symbol-Modus)
fn emojis(text: &str) -> String {
    let pict = |c: char| matches!(c as u32, 0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x2B00..=0x2BFF | 0x2190..=0x21FF | 0x2300..=0x23FF | 0x3030 | 0x303D | 0x3297 | 0x3299 | 0x00A9 | 0x00AE | 0x203C | 0x2049 | 0x2122 | 0x2139);
    let mut out = String::new();
    let mut joining = false;
    for c in text.chars() {
        if pict(c) {
            out.push(c);
            joining = true;
        } else if joining && (c == '\u{FE0F}' || c == '\u{200D}') {
            out.push(c);
        } else {
            joining = false;
        }
    }
    out
}

impl Pet {
    pub fn is_typing(&self, t: f64) -> bool {
        t - self.day.last_key_at < 1200.0 || self.cc_typing(t)
    }

    pub(super) fn auto_quiet(&self) -> bool {
        self.day.auto_rest && (self.day.app == Some("meeting") || self.day.app_full)
    }
    /// Meeting, Vollbild (oder Fokus): keine Aktionen, kein Herumlaufen, keine Sprechblasen
    pub fn calm_now(&self) -> bool {
        self.auto_quiet() || self.focus_work()
    }
    pub(super) fn quiet_now(&self) -> bool {
        (self.day.app_reactions && self.day.app == Some("meeting")) || self.calm_now()
    }

    /// etwas sagen: im Symbol-Modus nur das Zeichen (☕, 🌙 …); Tagesbilanz bleibt Text
    pub fn say(&mut self, text: &str, ms: f64, force: bool, t: f64) {
        let keep = text.starts_with("Heute ");
        if !force && self.quiet_now() && !keep {
            return;
        }
        if !self.day.chatty {
            // still: nur „Claude …“ und der Fokus-Timer (die kommen mit force), ohne Emojis
            if !force && !text.starts_with("Claude ") {
                return;
            }
            let plain: String = text.chars().filter(|c| emojis(&c.to_string()).is_empty() && *c != '\u{FE0F}' && *c != '\u{200D}').collect();
            let plain = plain.trim();
            if plain.is_empty() {
                return;
            }
            self.day.label = Label { text: plain.to_string(), symbol: false, at: t, until: t + ms };
            return;
        }
        let mut sym = None;
        if self.day.symbols && !keep {
            let em = emojis(text);
            sym = if !em.is_empty() {
                Some(em)
            } else if text == "Knack!" {
                Some("💥".into())
            } else if text == "Da bist du ja wieder!" {
                Some("👋".into())
            } else if text.starts_with("Dose ") && text.contains(" leer") {
                Some("🥫".into())
            } else {
                None
            };
        }
        let symbol = sym.is_some();
        self.day.label = Label { text: sym.unwrap_or_else(|| text.to_string()), symbol, at: t, until: t + if symbol { ms.min(2600.0) } else { ms } };
    }

    /// Taste gedrückt (nur DASS, nicht welche)
    pub fn on_key(&mut self, t: f64, day: i64) {
        if self.dnd(t) || !self.day.typing_on {
            return;
        }
        let was_typing = self.is_typing(t);
        if self.day.work_start == 0.0 || t - self.day.last_key_at > 5.0 * 60000.0 {
            self.day.work_start = t;
            self.day.work_next_at = t + 60.0 * 60000.0;
        }
        let pause = if self.day.last_key_at.is_finite() { t - self.day.last_key_at } else { 0.0 };
        self.work_reactions(t, pause);
        self.day.last_key_at = t;
        self.count_stack_key(day, t);
        self.day.wing_down = !self.day.wing_down;
        let cells = self.key_cells();
        if !cells.is_empty() {
            let i = (self.chance() * cells.len() as f64) as usize % cells.len();
            self.day.pressed_key = Some(cells[i]);
        }
        self.day.pressed_until = t + 110.0;
        if !was_typing && !self.priority_acting(t) {
            self.action = None;
        }
        self.wake(t, day);
        self.day.key_times.push(t);
        self.day.key_times.retain(|k| *k >= t - 1000.0);
        if self.day.key_times.len() >= 8 && t > self.day.startle_cooldown {
            self.day.startle_cooldown = t + 20000.0;
            self.react("startle", t);
        }
        if let Some((tc, tr)) = self.fig.anchor_f("tap") {
            let w = self.fig.width as f64;
            let kx = self.x + if self.flipped() { w - 1.0 - tc } else { tc } * self.scale;
            if self.chance() < 0.5 {
                self.spawn(Kind::Tap, kx, self.y + tr * self.scale);
            }
        }
    }

    /// Tasten-Positionen auf der Mini-Tastatur
    pub(super) fn key_cells(&self) -> Vec<(i32, i32)> {
        let Some(kb) = self.fig.props.get("KEYBOARD_") else { return Vec::new() };
        kb.rows
            .iter()
            .enumerate()
            .flat_map(|(r, line)| line.char_indices().filter(|(_, c)| *c == 'L').map(move |(c, _)| (c as i32, r as i32)))
            .collect()
    }

    fn work_reactions(&mut self, t: f64, pause: f64) {
        self.day.sweat_keys.push(t);
        self.day.sweat_keys.retain(|k| t - k <= 3000.0);
        if self.day.sweat_keys.len() >= 24 && t > self.day.sweat_cooldown {
            self.day.sweat_until = t + 2200.0;
            self.day.sweat_cooldown = t + 90000.0;
        }
        if pause > 20.0 * 60000.0 && pause < 12.0 * 3600000.0 && self.state != State::Sleep {
            self.react("cheer", t);
            self.say("Da bist du ja wieder!", 2200.0, false, t);
        }
    }

    fn count_stack_key(&mut self, day: i64, t: f64) {
        if self.day.stack_day != day {
            self.day.stack_day = day;
            self.day.stack_keys = 0;
        }
        let before = self.day.stack_keys / STACK_EVERY;
        self.day.stack_keys += 1;
        if self.fig.flag("fizzy") && self.fig.pm > 1 && self.day.stack_keys / STACK_EVERY > before && before < STACK_MAX {
            self.sparkle(3);
            self.say(&format!("Dose {} leer!", before + 1), 1600.0, false, t);
        }
    }

    /// Dosenturm heute (0…6)
    pub fn stack_now(&self, day: i64) -> u32 {
        if self.day.stack_day != day { 0 } else { (self.day.stack_keys / STACK_EVERY).min(STACK_MAX) }
    }

    /// nach Tippen und Programmen: konzentriert tippen gibt Jubel, beim Tippen keine Extras
    pub(super) fn update_focus_typing(&mut self, dt: f64, t: f64) {
        if self.is_typing(t) {
            self.day.focus_ms += dt * 1000.0;
        } else if t - self.day.last_key_at > 120000.0 {
            self.day.focus_ms = 0.0;
        }
        if self.day.focus_ms >= 600000.0 {
            self.day.focus_ms = 0.0;
            self.react("cheer", t);
        }
        if self.front() && self.day.focus_ms >= 180000.0 && !self.day.danced {
            self.day.danced = true;
            self.start_action("dance", t);
        }
        if self.day.focus_ms == 0.0 {
            self.day.danced = false;
        }
    }

    /// Programm im Vordergrund gewechselt (Art und Vollbild)
    pub fn set_app(&mut self, cat: Option<&'static str>, full: bool, t: f64) {
        let prev = self.day.app;
        self.day.app = cat;
        self.day.app_full = full;
        if self.calm_now() {
            self.until = self.until.min(t + 500.0);
        }
        if self.day.app_reactions && self.state != State::Sleep && !self.dnd(t) {
            if prev == Some("spiel") && cat != Some("spiel") && t - self.day.app_since > 5.0 * 60000.0 {
                self.react("cheer", t);
                self.say("Gewonnen? 🏆", 2600.0, false, t);
            } else if (cat == Some("meeting") || cat == Some("claude")) && prev != cat {
                self.start_action(if self.front() { "wave" } else { "hop" }, t);
                if cat == Some("claude") {
                    self.spawn(Kind::Heart, self.x + self.dw * 0.5, self.y + self.dh * 0.1);
                }
            }
        }
        self.day.app_since = t;
    }

    /// Fenster im Vordergrund gewechselt: sehr oft hin und her → kratzt sich am Kopf
    pub fn app_switch(&mut self, t: f64) {
        self.day.app_switches.push(t);
        self.day.app_switches.retain(|s| t - s <= 60000.0);
        if self.day.app_reactions && self.day.app_switches.len() >= 10 && t > self.day.scratch_at && self.state != State::Sleep && !self.dnd(t) {
            self.day.scratch_at = t + 10.0 * 60000.0;
            self.start_action("look", t);
            self.say("Wo warst du gerade? 🤔", 2400.0, false, t);
        }
    }

    /// Tagesbilanz ab 20 Uhr
    pub fn show_summary(&mut self, text: &str, t: f64) {
        if self.day.pc_reactions {
            self.say(text, 7000.0, false, t);
            self.start_action(if self.front() { "wave" } else { "hop" }, t);
        }
    }

    pub(super) fn update_app_life(&mut self, t: f64) {
        if self.dnd(t) || self.state == State::Sleep || self.dragging {
            return;
        }
        if self.opt.mouse_reactions && self.hover_since > 0.0 && t - self.hover_since > 2000.0 && t > self.day.heart_at {
            self.day.heart_at = t + 30000.0;
            self.happy_until = t + 1500.0;
            self.spawn(Kind::Heart, self.x + self.dw * 0.5, self.y + self.dh * 0.1);
        }
        let busy = self.acting(t);
        if self.day.app_reactions {
            let app = self.day.app;
            if app == Some("code") && t - self.day.app_since > 45.0 * 60000.0 && t > self.day.commit_at {
                self.day.commit_at = t + 40.0 * 60000.0;
                self.say("Commit nicht vergessen! 💾", 3000.0, false, t);
            }
            if app == Some("musik") {
                let beat = (t / 520.0).floor() as i64;
                if beat != self.day.beat {
                    self.day.beat = beat;
                    let calm = self.opt.lively == super::Lively::Ruhig;
                    if !busy && self.on_ground && (!calm || beat % 2 == 0) {
                        if calm { self.squash(1.025, 0.975, 170.0, t) } else { self.squash(1.05, 0.95, 170.0, t) }
                    }
                }
            }
            if (app == Some("browser") || app == Some("video")) && !busy && t > self.day.look_at {
                self.day.look_at =
                    t + if self.opt.lively == super::Lively::Ruhig { self.rand(150000.0, 300000.0) } else { self.rand(40000.0, 90000.0) };
                self.start_action("look", t);
            }
        }
        if self.day.pc_reactions && self.day.work_start > 0.0 {
            let on = t - self.day.work_start;
            if on < 60000.0 {
                self.day.stretched = false;
            }
            if on > 3600000.0 && !self.day.stretched && !busy {
                self.day.stretched = true;
                self.start_action("stretch", t);
            }
            if on > 2.0 * 3600000.0 && t > self.day.yawn_at && !busy {
                self.day.yawn_at = t + 12.0 * 60000.0;
                self.start_action("yawn", t);
            }
            if on > 3.0 * 3600000.0 && t > self.day.pause_at {
                self.day.pause_at = t + 15.0 * 60000.0;
                self.say("Pause? ☕", 4000.0, false, t);
            }
        }
        if self.day.pc_reactions && self.hour < 5.0 && t > self.day.bed_at && t - self.day.last_key_at < 60000.0 {
            self.day.bed_at = t + 30.0 * 60000.0;
            if !busy {
                self.start_action("yawn", t);
            }
            self.say("Ab ins Bett! 🌙", 3500.0, false, t);
        }
    }

    /// Dose sprudelt beim schnellen Tippen
    pub(super) fn update_fizz(&mut self, dt: f64, t: f64) {
        self.day.key_times.retain(|k| *k >= t - 1000.0);
        if !self.fig.flag("fizzy") || self.fig.pm <= 1 || self.hard_save() || self.state == State::Sleep || self.day.key_times.len() <= 2 {
            return;
        }
        self.day.fizz_acc += dt * (self.day.key_times.len() as f64 * 1.5).min(12.0);
        let (fc, fr) = self.fig.anchor_f("fizz").unwrap_or((11.5, 2.0));
        while self.day.fizz_acc >= 1.0 {
            self.day.fizz_acc -= 1.0;
            let x = self.x + if self.flipped() { self.fig.width as f64 - fc } else { fc } * self.scale;
            let (vx, vy) = (self.rand(-14.0, 14.0), self.rand(-70.0, -40.0));
            self.particles.push(Particle {
                kind: Kind::Fizz,
                x,
                y: self.y + fr * self.scale,
                vx,
                vy,
                life: 1.0,
                seed: 0.0,
                r: 0.0,
                grow: 0.0,
                green: false,
                ..Default::default()
            });
        }
    }

    /// Text über der Figur, wenn gerade etwas gesagt oder das Namensschild gezeigt wird
    pub fn label_now(&self, t: f64) -> Option<(String, bool, f64)> {
        let l = &self.day.label;
        let saying = l.until > t;
        if self.dragging {
            return None;
        }
        if saying {
            return Some((l.text.clone(), l.symbol, l.at));
        }
        let hovering = self.hover_since > 0.0 && t - self.hover_since > 700.0;
        if !self.day.name.is_empty() && (hovering || self.day.name_until > t) {
            return Some((self.day.name.clone(), false, 0.0));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programme_erkennen() {
        assert_eq!(classify("main.rs - buddy - Visual Studio Code", false), Some("code"));
        assert_eq!(classify("Claude", false), Some("claude"));
        assert_eq!(classify("(3) YouTube - Google Chrome", false), Some("video"));
        assert_eq!(classify("Spotify Premium", false), Some("musik"));
        assert_eq!(classify("Bericht.docx - Word", false), Some("office"));
        assert_eq!(classify("Neuer Tab - Mozilla Firefox", false), Some("browser"));
        assert_eq!(classify("Unbekannt", true), Some("spiel"));
        assert_eq!(classify("Claude Desktop Buddy", false), None);
        assert_eq!(classify("Steamroller.txt - Editor", false), None);
    }

    #[test]
    fn bilanz() {
        let cats = vec![("code".to_string(), 7500.0), ("video".to_string(), 2400.0), ("chat".to_string(), 100.0)];
        assert_eq!(summary(10800.0, &cats).unwrap(), "Heute 3 h am PC: 2 h 5 min Code, 40 min Videos");
        assert_eq!(summary(300.0, &cats), None);
    }
}
