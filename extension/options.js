const DEFAULTS = { port: 7878, token: "", interceptTorrents: true, interceptMinMB: 0 };

chrome.storage.local.get(DEFAULTS, (cfg) => {
  document.getElementById("port").value = cfg.port;
  document.getElementById("token").value = cfg.token;
  document.getElementById("interceptTorrents").checked = cfg.interceptTorrents;
  document.getElementById("interceptMinMB").value = cfg.interceptMinMB;
});

document.getElementById("cmd").textContent = `fluxdl install-chrome-host ${chrome.runtime.id}`;

document.getElementById("saveBtn").addEventListener("click", () => {
  chrome.storage.local.set(
    {
      port: Number(document.getElementById("port").value) || 7878,
      token: document.getElementById("token").value.trim(),
      interceptTorrents: document.getElementById("interceptTorrents").checked,
      interceptMinMB: Number(document.getElementById("interceptMinMB").value) || 0,
    },
    () => {
      document.getElementById("saved").textContent = "Settings saved.";
    }
  );
});
