const pill = document.getElementById("statusPill");
const msg = document.getElementById("msg");

chrome.runtime.sendMessage({ type: "ping" }, (resp) => {
  if (resp && resp.ok) {
    pill.textContent = `Online :${resp.port}`;
    pill.classList.add("ok");
  } else {
    pill.textContent = "Offline";
    msg.textContent = resp?.error || "Start FluxDL or install native host.";
  }
});

document.getElementById("addForm").addEventListener("submit", (e) => {
  e.preventDefault();
  const url = document.getElementById("urlInput").value.trim();
  if (!url) return;
  msg.textContent = "Sending...";
  chrome.runtime.sendMessage({ type: "add", url, mode: "auto" }, (resp) => {
    if (resp && resp.ok) {
      msg.textContent = `Queued via ${resp.via}!`;
      document.getElementById("urlInput").value = "";
    } else {
      msg.textContent = resp?.error || "Failed to queue download.";
    }
  });
});

document.getElementById("openUiBtn").addEventListener("click", async () => {
  const { port = 7878 } = await chrome.storage.local.get({ port: 7878 });
  chrome.tabs.create({ url: `http://127.0.0.1:${port}` });
});
