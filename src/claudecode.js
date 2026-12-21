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

function projectsDir() {
  const base = process.env.CLAUDE_CONFIG_DIR || path.join(os.homedir(), '.claude');
  return path.join(base, 'projects');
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
      const s = judge(file, info);
      if (s === 'gone') { files.delete(file); continue; }
      if (s === 'working' && !info.busyStart) info.busyStart = t;
      if (s === 'idle' && info.state !== 'idle') {
        if (info.busyStart && t - info.busyStart >= DONE_MIN && onDone) onDone({ ms: t - info.busyStart });
        info.busyStart = 0;
      }
      info.state = s;
      if (s === 'question') next = 'question';
      else if (s === 'working' && next === 'idle') next = 'working';
    }
    if (next !== state) { state = next; if (onChange) onChange({ state }); }
    return state;
  }
  return { touch, tick, files, get state() { return state; } };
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
  const timer = setInterval(() => tracker.tick(), 1500);
  return () => { clearInterval(timer); clearTimeout(retry); if (watcher) watcher.close(); };
}

module.exports = { lastTurn, createTracker, watchClaudeCode, projectsDir };
