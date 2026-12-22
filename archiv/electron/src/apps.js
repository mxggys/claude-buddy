// Erkennt am Titel des Fensters im Vordergrund, was gerade gemacht wird (nur lokal, nichts wird gespeichert
// außer den Minuten je Art für die Tagesbilanz). Wird von main.js benutzt und in test/check.js geprüft.
const RULES = [
  // Reihenfolge zählt: Spezielles vor Allgemeinem (YouTube im Browser ist „video“, nicht „browser“)
  ['claude', /\bClaude\b/],
  ['meeting', /Microsoft Teams|Teams-Besprechung|\bZoom\b|Google Meet|Webex|Skype/i],
  ['chat', /Discord|WhatsApp|Telegram|Signal|Slack|Messenger|Threema/i],
  ['musik', /Spotify|YouTube Music|Apple Music|SoundCloud|Deezer|Tidal|Amazon Music/i],
  ['video', /YouTube|Netflix|Twitch|Prime Video|Disney\+|VLC media player|Crunchyroll|Joyn|RTL\+|ZDF|ARD Mediathek/i],
  ['spiel', /\bSteam\b|Epic Games|Minecraft|Fortnite|League of Legends|VALORANT|Counter-Strike|Roblox|Battle\.net|Riot Client|EA app|Ubisoft Connect|GOG Galaxy|Xbox/i],
  ['code', /Visual Studio|\bCursor\b|IntelliJ|PyCharm|WebStorm|Android Studio|Sublime Text|Notepad\+\+|Windows PowerShell|PowerShell|Eingabeaufforderung|Command Prompt|Windows Terminal|Git Bash|\bvim\b|GitHub Desktop/i],
  ['office', /Microsoft Word|Microsoft Excel|PowerPoint|OneNote|Outlook| - Word$| - Excel$|LibreOffice|Google Docs|Google Tabellen|Google Sheets|Google Präsentationen|Google Slides/i],
  ['browser', /Google Chrome|Mozilla Firefox|Microsoft.?Edge|\bOpera\b|Brave|Vivaldi|Arc$/i],
];
const NAMES = { code: 'Code', video: 'Videos', musik: 'Musik', spiel: 'Spiele', chat: 'Chat', meeting: 'Meetings', office: 'Office', browser: 'Browser', claude: 'Claude' };

// title: Fenstertitel, fullscreen: läuft etwas im Vollbild. Die eigene App zählt nicht.
function classify(title, fullscreen = false) {
  const tt = String(title || '');
  if (!tt || /Claude (Desktop )?Buddy|Desktop Ente/.test(tt)) return null;
  for (const [cat, re] of RULES) if (re.test(tt)) return cat === 'claude' && !/\bClaude\b/.test(tt) ? null : cat;
  return fullscreen ? 'spiel' : null; // unbekanntes Vollbild ist meist ein Spiel
}

// Minuten → „2 h 5 min“ / „40 min“
function fmtMin(min) {
  const m = Math.round(min);
  if (m < 60) return `${m} min`;
  return m % 60 ? `${Math.floor(m / 60)} h ${m % 60} min` : `${Math.floor(m / 60)} h`;
}

// Tagesbilanz aus { pc: Sekunden, cats: { code: Sekunden, … } } – die drei größten Arten
function summary(day) {
  if (!day || !day.pc || day.pc < 10 * 60) return null;
  const top = Object.entries(day.cats || {}).filter(([, s]) => s >= 5 * 60).sort((a, b) => b[1] - a[1]).slice(0, 3);
  const parts = top.map(([c, s]) => `${fmtMin(s / 60)} ${NAMES[c] || c}`);
  return `Heute ${fmtMin(day.pc / 60)} am PC${parts.length ? ': ' + parts.join(', ') : ''}`;
}

module.exports = { classify, summary, fmtMin, NAMES };
