const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('electronAPI', {
  handleKeyPress: (callback) => ipcRenderer.on('key-press', callback),
  sendEvent: (channel, data) => ipcRenderer.send(channel, data),
  getAppVersion: () => ipcRenderer.invoke('get-app-version'),
  importExportSettings: (action) => ipcRenderer.invoke('settings-import-export', action),
  // Add an 'on' method to listen to events
  on: (channel, func) => {
    const validChannels = ['settings', 'keybinds', 'message', 'sib']; // Add more channels as needed
    if (validChannels.includes(channel)) {
      // Strip off the event as it includes 'sender' and we don't want to expose that to the renderer
      ipcRenderer.on(channel, (event, ...args) => func(...args));
    }
  },
});
