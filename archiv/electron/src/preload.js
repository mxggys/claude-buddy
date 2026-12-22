const { contextBridge, ipcRenderer, webFrame } = require('electron');

contextBridge.exposeInMainWorld('duckApp', {
  area: ipcRenderer.sendSync('get-area'),
  config: ipcRenderer.sendSync('get-config'),
  setHome: (x, bottom) => ipcRenderer.send('set-home', x, bottom),
  saveSize: (size) => ipcRenderer.send('save-size', size),
  openMenu: () => ipcRenderer.send('open-menu'),
  moveWindow: (x, y) => ipcRenderer.send('move-window', x, y),
  visit: (side) => ipcRenderer.send('visit', side),
  setIgnoreMouse: (ignore) => ipcRenderer.send('ignore-mouse', ignore),
  // DesktopFlora: wo die Figur im Fenster ist (Schnee liegt nur dort), null = nirgends
  setSurface: (rect) => ipcRenderer.send('surface', rect),
  // „Auf Fenster setzen“: Fensterkante unter den Füßen suchen / wieder loslassen
  findPerch: (box) => ipcRenderer.sendSync('perch-find', box),
  probePerch: (box) => ipcRenderer.invoke('perch-probe', box),
  releasePerch: () => ipcRenderer.send('perch-release'),
  perchForeground: () => ipcRenderer.sendSync('perch-foreground'),
  platforms: () => ipcRenderer.sendSync('platforms'),
  adoptPerch: (id) => ipcRenderer.sendSync('perch-adopt', id),
  onPerch: (cb) => ipcRenderer.on('perch', (_e, rect) => cb(rect)),
  log: (text) => ipcRenderer.send('renderer-log', text),
  // zwei Figuren, Laune, Ballspiel
  sendState: (state) => ipcRenderer.send('pet-state', state),
  onFriend: (cb) => ipcRenderer.on('friend', (_e, state) => cb(state)),
  sendEvent: (ev) => ipcRenderer.send('pet-event', ev),
  onFriendEvent: (cb) => ipcRenderer.on('friend-event', (_e, ev) => cb(ev)),
  mood: (delta) => ipcRenderer.send('mood', delta),
  setWide: (on) => ipcRenderer.send('wide', on),
  ballState: (on) => ipcRenderer.send('ball-state', on),
  getSettings: () => ipcRenderer.invoke('get-settings'),
  onKey: (cb) => ipcRenderer.on('key', () => cb()),
  onRightButton: (cb) => ipcRenderer.on('rbutton', (_e, down) => cb(down)),
  stat: (key) => ipcRenderer.send('stat', key),
  openGift: () => ipcRenderer.send('gift-open'),
  onPower: (cb) => ipcRenderer.on('power', (_e, battery) => cb(battery)),
  onWeather: (cb) => ipcRenderer.on('weather', (_e, w) => cb(w)),
  onClaude: (cb) => ipcRenderer.on('claude', (_e, active) => cb(active)),
  onApp: (cb) => ipcRenderer.on('app', (_e, cat, full) => cb(cat, full)),
  onAppSwitch: (cb) => ipcRenderer.on('app-switch', () => cb()),
  onSummary: (cb) => ipcRenderer.on('summary', (_e, text) => cb(text)),
  onCursor: (cb) => ipcRenderer.on('cursor', (_e, pos) => cb(pos)),
  onWindow: (cb) => ipcRenderer.on('window', (_e, rect) => cb(rect)),
  onSettings: (cb) => ipcRenderer.on('settings', (_e, s) => cb(s)),
  onCommand: (cb) => ipcRenderer.on('command', (_e, cmd) => {
    if (cmd === 'trim') webFrame.clearCache(); // Energiesparmodus: Bild- und Skript-Zwischenspeicher leeren
    cb(cmd);
  }),
});
