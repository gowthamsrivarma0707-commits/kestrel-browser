const DEFAULT_SETTINGS = {
  port: 7878,
  token: "",
  interceptTorrents: true,
  interceptMinMB: 0,
};

const NATIVE_HOST = "com.fluxdl.host";

async function getSettings() {
  const saved = await chrome.storage.local.get(DEFAULT_SETTINGS);
  return { ...DEFAULT_SETTINGS, ...saved };
}

async function sendNative(message) {
  return new Promise((resolve) => {
    chrome.runtime.sendNativeMessage(NATIVE_HOST, message, (resp) => {
      if (chrome.runtime.lastError) {
        resolve({ ok: false, error: chrome.runtime.lastError.message });
      } else {
        resolve(resp || { ok: false, error: "empty native response" });
      }
    });
  });
}

async function sendToFluxDL(url, mode = "auto") {
  const cfg = await getSettings();
  if (cfg.token) {
    try {
      const res = await fetch(`http://127.0.0.1:${cfg.port}/api/tasks`, {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          Authorization: `Bearer ${cfg.token}`,
        },
        body: JSON.stringify({ url, mode }),
      });
      if (res.ok) {
        return { ok: true, via: "http", task: await res.json() };
      }
    } catch (_) {
      // Daemon offline — fall back to Native Messaging auto-launch.
    }
  }

  const nativeResp = await sendNative({ type: "add", url, mode });
  if (nativeResp.ok && nativeResp.token) {
    await chrome.storage.local.set({
      port: nativeResp.port || cfg.port,
      token: nativeResp.token,
    });
  }
  return { ...nativeResp, via: "native" };
}

async function pingFluxDL() {
  const cfg = await getSettings();
  try {
    const res = await fetch(`http://127.0.0.1:${cfg.port}/api/health`);
    if (res.ok) return { ok: true, port: cfg.port, token: cfg.token };
  } catch (_) {}
  const nativeResp = await sendNative({ type: "ping" });
  if (nativeResp.ok && nativeResp.token) {
    await chrome.storage.local.set({
      port: nativeResp.port || cfg.port,
      token: nativeResp.token,
    });
  }
  return nativeResp;
}

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({
    id: "fluxdl-download-link",
    title: "Download with FluxDL",
    contexts: ["link", "image", "audio", "video"],
  });
  chrome.contextMenus.create({
    id: "fluxdl-download-video",
    title: "Download Video with FluxDL (yt-dlp)",
    contexts: ["page", "link", "video"],
  });
});

chrome.contextMenus.onClicked.addListener(async (info) => {
  if (info.menuItemId === "fluxdl-download-link") {
    const url = info.linkUrl || info.srcUrl;
    if (url) await sendToFluxDL(url, "auto");
  } else if (info.menuItemId === "fluxdl-download-video") {
    const url = info.linkUrl || info.srcUrl || info.pageUrl;
    if (url) await sendToFluxDL(url, "video");
  }
});

chrome.downloads.onCreated.addListener(async (item) => {
  const cfg = await getSettings();
  const url = item.finalUrl || item.url || "";
  if (!url) return;

  const isTorrent =
    url.toLowerCase().endsWith(".torrent") ||
    (item.filename || "").toLowerCase().endsWith(".torrent") ||
    item.mime === "application/x-bittorrent";

  const minBytes = (cfg.interceptMinMB || 0) * 1024 * 1024;
  const largeEnough = minBytes > 0 && item.totalBytes >= minBytes;

  if ((cfg.interceptTorrents && isTorrent) || largeEnough) {
    const sent = await sendToFluxDL(url, "auto");
    if (sent.ok) {
      chrome.downloads.cancel(item.id);
    }
  }
});

chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  if (msg?.type === "add") {
    sendToFluxDL(msg.url, msg.mode || "auto").then(sendResponse);
    return true;
  }
  if (msg?.type === "ping") {
    pingFluxDL().then(sendResponse);
    return true;
  }
  return false;
});
