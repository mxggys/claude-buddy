// Claude-Code-Begleiter: merkt, wenn Claude Code bei dir arbeitet, fertig ist oder auf dich wartet.
// Liest nur die Verlaufsdateien, die Claude Code ohnehin schreibt (%USERPROFILE%\.claude\projects\<Projekt>\<Sitzung>.jsonl),
// und davon nur das Ende. Nichts wird verändert, keine Einrichtung nötig, nichts verlässt den PC.
const fs = require('fs');
const path = require('path');
const os = require('os');

const ASK_TOOLS = new Set(['AskUserQuestion', 'ExitPlanMode']); // Claude stellt dir eine Frage
const INSTANT_TOOLS = new Set(['Edit', 'Write', 'MultiEdit', 'NotebookEdit', 'WebFetch']); // laufen sofort: hängen sie, wartet Claude auf deine Erlaubnis
const PERMISSION_AFTER = 12 * 1000;
const STALE_AFTER = 10 * 60 * 1000; // so lange nichts geschrieben: Sitzung gilt als beendet
const DONE_MIN = 20 * 1000; // kurze Antworten zählen nicht als „fertig“
const TAIL = 96 * 1024;

const claudeDir = () => process.env.CLAUDE_CONFIG_DIR || path.join(os.homedir(), '.claude');
function projectsDir() { return path.join(claudeDir(), 'projects'); }

// ---------- Genauer verbinden (freiwillig, per Knopf) ----------
// Trägt zwei kleine Hooks in die Claude-Code-Einstellungen ein: „Stop“ (Claude ist fertig) und „Notification“ bei
// Erlaubnis-Fragen. Sie hängen nur ein Wort an eine Signal-Datei an; die Figur liest es. Lässt sich wieder entfernen.
const MARK = 'claude-buddy.signal';
const signalFile = () => path.join(claudeDir(), MARK);
const hookCmd = (word) => `printf '${word}\\n' >> "\${CLAUDE_CONFIG_DIR:-$HOME/.claude}/${MARK}"`;
const settingsFile = () => path.join(claudeDir(), 'settings.json');
function readSettings() {
  try { return JSON.parse(fs.readFileSync(settingsFile(), 'utf8')); } catch (e) { if (e.code === 'ENOENT') return {}; throw e; }
}
const ours = (entry) => Boolean(entry && Array.isArray(entry.hooks) && entry.hooks.some((h) => h && typeof h.command === 'string' && h.command.includes(MARK)));
function hooksInstalled() {
  try { const h = readSettings().hooks || {}; return ['Stop', 'Notification'].every((k) => Array.isArray(h[k]) && h[k].some(ours)); } catch { return false; }
}
function setHooks(on) {
  const s = readSettings(); // kaputte Einstellungen: Fehler werfen, nichts überschreiben
  const file = settingsFile();
  if (fs.existsSync(file)) fs.copyFileSync(file, file + '.buddy-backup');
  const hooks = s.hooks && typeof s.hooks === 'object' ? s.hooks : {};
  for (const k of ['Stop', 'Notification']) hooks[k] = (Array.isArray(hooks[k]) ? hooks[k] : []).filter((e) => !ours(e));
  if (on) {
    hooks.Stop.push({ hooks: [{ type: 'command', command: hookCmd('fertig') }] });
    hooks.Notification.push({ matcher: 'permission_prompt|elicitation_dialog', hooks: [{ type: 'command', command: hookCmd('warten') }] });
  }
  for (const k of ['Stop', 'Notification']) if (!hooks[k].length) delete hooks[k];
  if (Object.keys(hooks).length) s.hooks = hooks; else delete s.hooks;
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, JSON.stringify(s, null, 2) + '\n');
  return hooksInstalled() === on;
}

// letzter Schritt im Verlauf: 'end' (fertig), 'busy' (arbeitet) oder { tool } (wartet auf ein Werkzeug)
function lastTurn(text) {
  const lines = text.split('\n');
  for (let i = lines.length - 1; i >= 0; i--) {
    const line = lines[i].trim();
    if (!line.startsWith('{')) continue;
    let d;
    try { d = JSON.parse(line); } catch { continue; } // erste Zeile ist oft abgeschnitten
    if (!d || d.isSidechain) continue;
    if (d.type === 'assistant') {
      const m = d.message || {};
      if (m.stop_reason === 'end_turn' || m.stop_reason === 'stop_sequence' || m.stop_reason === 'refusal') return { kind: 'end' };
      const c = Array.isArray(m.content) ? m.content : [];
      const tool = c.find((x) => x && x.type === 'tool_use');
      return tool ? { kind: 'tool', name: String(tool.name || '') } : { kind: 'busy' };
    }
    if (d.type === 'user') {
      const c = d.message && d.message.content;
      const text = typeof c === 'string' ? c : Array.isArray(c) ? c.map((x) => (x && x.type === 'text' ? x.text : '')).join('') : '';
      if (/\[Request interrupted by user/.test(text) || /^\s*<(local-command|command-name|command-message)/.test(text)) return { kind: 'end' };
      return { kind: 'busy' };
    }
  }
  return null;
}

function readTail(file) {
  const fd = fs.openSync(file, 'r');
  try {
    const size = fs.fstatSync(fd).size;
    const len = Math.min(size, TAIL);
    const buf = Buffer.alloc(len);
    fs.readSync(fd, buf, 0, len, size - len);
    return buf.toString('utf8');
  } finally { fs.closeSync(fd); }
}

// onChange({ state: 'idle' | 'working' | 'question' }) und onDone({ ms }) werden aufgerufen
function createTracker({ dir = projectsDir(), onChange, onDone, now = Date.now, read = readTail, stat = (f) => fs.statSync(f) } = {}) {
  const files = new Map(); // Datei → { state, busyStart }
  let state = 'idle';
  let waitingSince = 0; // Hook „warten“: Claude fragt nach Erlaubnis, bis sich im Verlauf wieder etwas tut

  // Wort aus der Signal-Datei (nur mit „genauer verbinden“)
  function signal(word) {
    const t = now();
    if (word === 'warten') waitingSince = t;
    if (word === 'fertig') {
      waitingSince = 0;
      for (const info of files.values()) {
        if (info.busyStart && t - info.busyStart >= DONE_MIN && onDone) onDone({ ms: t - info.busyStart });
        info.busyStart = 0; info.doneAt = t;
      }
    }
  }
  function touch(file) {
    if (!file.endsWith('.jsonl')) return;
    if (!files.has(file)) files.set(file, { state: 'idle', busyStart: 0 });
  }
  function judge(file, info) {
    let mtime;
    try { mtime = stat(file).mtimeMs; } catch { return 'gone'; }
    const t = now();
    if (t - mtime > STALE_AFTER) return 'gone';
    let turn = null;
    try { turn = lastTurn(read(file)); } catch { return info.state; }
    if (!turn || turn.kind === 'end') return 'idle';
    if (turn.kind === 'tool') {
      if (ASK_TOOLS.has(turn.name)) return 'question';
      if (INSTANT_TOOLS.has(turn.name) && t - mtime > PERMISSION_AFTER) return 'question';
    }
    return 'working';
  }
  function tick() {
    const t = now();
    let next = 'idle';
    for (const [file, info] of files) {
      let s = judge(file, info);
      if (s === 'gone') { files.delete(file); continue; }
      let mtime = 0;
      try { mtime = stat(file).mtimeMs; } catch { /* egal */ }
      if (waitingSince && s === 'working' && mtime <= waitingSince + 500) s = 'question';
      if (info.doneAt && s === 'working' && mtime <= info.doneAt + 500) s = 'idle'; // Hook war schneller als der Verlauf
      if (s === 'working' && !info.busyStart) info.busyStart = t;
      if (s === 'idle' && info.state !== 'idle') {
        if (info.busyStart && t - info.busyStart >= DONE_MIN && onDone) onDone({ ms: t - info.busyStart });
        info.busyStart = 0;
      }
      info.state = s;
      if (s === 'question') next = 'question';
      else if (s === 'working' && next === 'idle') next = 'working';
    }
    if (next !== 'question') waitingSince = waitingSince && t - waitingSince < 2000 ? waitingSince : 0;
    if (next !== state) { state = next; if (onChange) onChange({ state }); }
    return state;
  }
  return { touch, tick, signal, files, get state() { return state; } };
}

// Startet die Beobachtung: Dateiänderungen über fs.watch, alle 1,5 s auswerten. Gibt eine Stopp-Funktion zurück.
function watchClaudeCode({ onChange, onDone, log = () => {} }) {
  const dir = projectsDir();
  const tracker = createTracker({ dir, onChange, onDone });
  let watcher = null, retry = null;
  const start = () => {
    retry = null;
    try {
      // Sitzungen, die gerade laufen, gleich mitnehmen
      for (const p of fs.readdirSync(dir)) {
        const pd = path.join(dir, p);
        let names = [];
        try { names = fs.readdirSync(pd); } catch { continue; }
        for (const n of names) {
          const f = path.join(pd, n);
          try { if (n.endsWith('.jsonl') && Date.now() - fs.statSync(f).mtimeMs < STALE_AFTER) tracker.touch(f); } catch { /* weg */ }
        }
      }
      watcher = fs.watch(dir, { recursive: true }, (_e, name) => {
        if (!name) return;
        const parts = String(name).split(/[\\/]/);
        if (parts.length === 2) tracker.touch(path.join(dir, String(name))); // nur Projekt\Sitzung.jsonl, keine Unteragenten
      });
      watcher.on('error', () => { try { watcher.close(); } catch { /* egal */ } watcher = null; retry = setTimeout(start, 60000); });
      log('claude code', 'beobachte', dir);
    } catch {
      retry = setTimeout(start, 60000); // Claude Code noch nicht installiert: später nochmal
    }
  };
  start();
  // Signal-Datei der Hooks: neue Zeilen lesen, danach leeren
  let sigSize = 0;
  try { sigSize = fs.statSync(signalFile()).size; } catch { /* noch keine */ }
  const readSignals = () => {
    let size = 0;
    try { size = fs.statSync(signalFile()).size; } catch { return; }
    if (size < sigSize) sigSize = 0;
    if (size === sigSize) return;
    try {
      const fd = fs.openSync(signalFile(), 'r');
      const buf = Buffer.alloc(Math.min(size - sigSize, 4096));
      fs.readSync(fd, buf, 0, buf.length, size - buf.length);
      fs.closeSync(fd);
      sigSize = size;
      for (const w of buf.toString('utf8').split(/\s+/)) if (w === 'fertig' || w === 'warten') tracker.signal(w);
      if (size > 32 * 1024) { fs.writeFileSync(signalFile(), ''); sigSize = 0; }
    } catch { /* gerade in Arbeit */ }
  };
  const timer = setInterval(() => { readSignals(); tracker.tick(); }, 1500);
  return () => { clearInterval(timer); clearTimeout(retry); if (watcher) watcher.close(); };
}

module.exports = { lastTurn, createTracker, watchClaudeCode, projectsDir, hooksInstalled, setHooks };
