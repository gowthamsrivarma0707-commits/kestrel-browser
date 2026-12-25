pub const NEWTAB_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>New Tab</title>
<style>
  :root {
    --bg: #08080c;
    --glass: rgba(22, 22, 30, 0.72);
    --border: rgba(255, 255, 255, 0.10);
    --text: #fafafa;
    --muted: #a1a1aa;
    --accent: #f97316;
    --ok: #22c55e;
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, sans-serif;
    min-height: 100vh; display: flex; align-items: center; justify-content: center;
    color: var(--text); padding: 28px 16px; position: relative; overflow-x: hidden;
    background: #0b0b12;
  }
  #bgLayer {
    position: fixed; inset: -24px; z-index: 0; pointer-events: none;
    background-position: center; background-size: cover; background-repeat: no-repeat;
    transition: background 260ms ease, filter 180ms ease;
    background-image:
      radial-gradient(circle at 20% 16%, rgba(249,115,22,0.22), transparent 38%),
      radial-gradient(circle at 80% 78%, rgba(56,189,248,0.16), transparent 44%),
      linear-gradient(180deg, #0b0b12 0%, var(--bg) 100%);
  }
  #bgDim {
    position: fixed; inset: 0; z-index: 1; pointer-events: none;
    background: rgba(6, 7, 11, 0.35);
    transition: background 180ms ease;
  }
  #bgDots {
    content: ""; position: fixed; inset: 0; z-index: 2; pointer-events: none;
    background-image: radial-gradient(rgba(255,255,255,0.055) 1px, transparent 1px);
    background-size: 26px 26px;
    mask-image: radial-gradient(circle at center, black 35%, transparent 82%);
  }
  .wrap { position: relative; z-index: 3; width: min(760px, 94vw); text-align: center; }
  .customize-fab {
    position: fixed; right: 18px; bottom: 18px; z-index: 20;
    display: inline-flex; align-items: center; gap: 6px;
    padding: 8px 14px; border-radius: 999px; cursor: pointer;
    background: rgba(20, 22, 30, 0.80); border: 1px solid rgba(255,255,255,0.16);
    color: var(--text); font-size: 12.5px; font-weight: 600;
    backdrop-filter: blur(14px);
    transition: border-color 140ms ease, transform 120ms ease;
  }
  .customize-fab:hover { border-color: rgba(249,115,22,0.65); transform: translateY(-1px); }
  .drawer {
    position: fixed; right: 18px; bottom: 62px; z-index: 25;
    width: min(340px, 92vw); padding: 16px; border-radius: 16px;
    background: rgba(16, 18, 26, 0.94); border: 1px solid rgba(255,255,255,0.15);
    backdrop-filter: blur(22px); box-shadow: 0 22px 60px rgba(0,0,0,0.55);
    display: none; flex-direction: column; gap: 12px; text-align: left;
  }
  .drawer.open { display: flex; }
  .drawer h3 { font-size: 14px; display: flex; justify-content: space-between; align-items: center; }
  .drawer h3 button { background: transparent; border: none; color: var(--muted); font-size: 18px; cursor: pointer; }
  .d-lbl { font-size: 11px; text-transform: uppercase; letter-spacing: 0.06em; color: var(--muted); margin-bottom: 6px; }
  .swatches { display: grid; grid-template-columns: repeat(3, 1fr); gap: 7px; }
  .swatch {
    height: 40px; border-radius: 9px; cursor: pointer; position: relative;
    border: 2px solid rgba(255,255,255,0.12); overflow: hidden;
    display: flex; align-items: flex-end; justify-content: center; padding-bottom: 3px;
    font-size: 10px; font-weight: 600; color: #fff; text-shadow: 0 1px 3px rgba(0,0,0,0.85);
  }
  .swatch.active { border-color: #fb542b; }
  .d-row { display: flex; gap: 6px; align-items: center; flex-wrap: wrap; }
  .d-input {
    flex: 1; min-width: 0; padding: 7px 10px; border-radius: 8px;
    border: 1px solid rgba(255,255,255,0.14); background: #0c0e14;
    color: var(--text); font-size: 12px; outline: none;
  }
  .d-btn {
    padding: 7px 11px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.14);
    background: rgba(255,255,255,0.06); color: var(--text); font-size: 12px; font-weight: 600; cursor: pointer;
  }
  .d-btn.primary { background: var(--accent); border-color: var(--accent); color: #fff; }
  .d-btn:hover { filter: brightness(1.1); }
  .d-slider { display: flex; justify-content: space-between; align-items: center; gap: 10px; font-size: 12px; color: #d1d5db; }
  .d-slider input[type="range"] { flex: 1; accent-color: var(--accent); }
  .d-chk { display: flex; align-items: center; gap: 7px; font-size: 12px; color: #d1d5db; cursor: pointer; }
  .eyebrow {
    display: inline-flex; align-items: center; gap: 7px;
    padding: 5px 12px; border-radius: 999px; font-size: 12px; color: #fdba74;
    background: rgba(249,115,22,0.12); border: 1px solid rgba(249,115,22,0.30);
    margin-bottom: 16px;
  }
  h1 { font-size: clamp(30px, 5vw, 44px); letter-spacing: -0.03em; font-weight: 700; margin-bottom: 8px; }
  p.sub { color: var(--muted); font-size: 14px; margin-bottom: 24px; }
  .search {
    display: flex; align-items: center; gap: 10px;
    padding: 9px 10px 9px 18px; border-radius: 999px;
    background: var(--glass); border: 1px solid var(--border);
    backdrop-filter: blur(22px) saturate(160%);
    box-shadow: 0 20px 60px rgba(0,0,0,0.45);
    margin-bottom: 22px;
  }
  .search input {
    flex: 1; background: transparent; border: none; outline: none;
    color: var(--text); font-size: 15px;
  }
  .search button {
    padding: 9px 20px; border-radius: 999px; border: none; cursor: pointer;
    background: linear-gradient(135deg, #fb923c, #ea580c); color: #fff; font-weight: 600;
  }
  .stats {
    display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; margin-bottom: 22px;
  }
  .stat {
    padding: 14px; border-radius: 14px;
    background: var(--glass); border: 1px solid var(--border);
  }
  .stat .num { font-size: 24px; font-weight: 700; }
  .stat .lbl { font-size: 12px; color: var(--muted); margin-top: 3px; }
  .grid-title {
    display: flex; justify-content: space-between; align-items: center;
    font-size: 12px; color: var(--muted); text-transform: uppercase;
    letter-spacing: 0.06em; margin-bottom: 10px; padding: 0 2px;
  }
  .grid-title a { color: #fdba74; text-decoration: none; cursor: pointer; text-transform: none; letter-spacing: 0; }
  .shortcuts {
    display: grid; grid-template-columns: repeat(auto-fill, minmax(136px, 1fr)); gap: 10px;
  }
  .tile {
    display: flex; flex-direction: column; align-items: center; gap: 8px;
    padding: 14px 10px; border-radius: 14px; cursor: pointer;
    background: var(--glass); border: 1px solid var(--border);
    color: var(--text); text-decoration: none;
    transition: transform 140ms ease, border-color 140ms ease, background 140ms ease;
  }
  .tile:hover { transform: translateY(-2px); border-color: rgba(249,115,22,0.45); background: rgba(34,34,46,0.82); }
  .tile .ico {
    width: 36px; height: 36px; border-radius: 10px; display: grid; place-items: center;
    background: rgba(249,115,22,0.16); color: #fdba74; font-weight: 700; font-size: 15px;
  }
  .tile .name { font-size: 12px; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .links { margin-top: 20px; display: flex; justify-content: center; gap: 16px; font-size: 12px; }
  .links button {
    background: transparent; border: 1px solid var(--border); color: var(--muted);
    padding: 6px 12px; border-radius: 999px; cursor: pointer;
  }
  .links button:hover { color: var(--text); border-color: rgba(255,255,255,0.24); }
</style>
</head>
<body>
  <div id="bgLayer"></div>
  <div id="bgDim"></div>
  <div id="bgDots"></div>
  <div class="wrap">
    <div class="eyebrow" id="shieldBadge">&#128737; Shields Active &middot; Network Blocking &middot; HTTPS-First</div>
    <h1>Kestrel</h1>
    <p class="sub">Private, fast Rust browser with EasyList network adblocking, farbling &amp; built-in BitTorrent / turbo video downloads.</p>
    <form class="search" id="f">
      <input id="q" placeholder="Search privately or paste URL / magnet: link..." autofocus autocomplete="off" />
      <button type="submit">Go</button>
    </form>
    <div class="stats" id="statsSection">
      <div class="stat"><div class="num" style="color:#fb542b" id="statBlocked">0</div><div class="lbl">Ads &amp; Trackers Blocked</div></div>
      <div class="stat"><div class="num" style="color:#22c55e" id="statRules">0</div><div class="lbl">Active Filter Rules</div></div>
      <div class="stat"><div class="num" style="color:#38bdf8" id="statStripped">0</div><div class="lbl">Trackers Stripped &middot; <span id="statUpgraded">0</span> HTTPS</div></div>
    </div>
    <div id="linksSection">
      <div class="grid-title"><span>Quick Links</span><a id="manageBookmarks">Manage bookmarks</a></div>
      <div class="shortcuts" id="shortcuts"></div>
    </div>
    <div class="links">
      <button id="openHistory">History</button>
      <button id="openBookmarks">Bookmarks</button>
      <button id="openNetwork">Tor / VPN</button>
      <button id="openCheck">Leak Check</button>
      <button id="openExtensions">Extensions</button>
      <button id="openSettings">Settings</button>
      <button id="openLogin">Account</button>
      <button id="openDownloads">FluxDL Downloads</button>
      <button id="setDefaultBtn" style="border-color:rgba(249,115,22,0.45);color:#fdba74">Set as Default</button>
    </div>
  </div>

  <button type="button" class="customize-fab" id="customizeBtn">&#127912; Customize</button>
  <div class="drawer" id="customDrawer">
    <h3><span>Customize New Tab</span><button type="button" id="closeDrawerBtn">&times;</button></h3>
    <div>
      <div class="d-lbl">Background Presets</div>
      <div class="swatches" id="swatchGrid"></div>
    </div>
    <div>
      <div class="d-lbl">Custom Image (Upload or HTTPS URL)</div>
      <div class="d-row" style="margin-bottom:6px">
        <button type="button" class="d-btn primary" id="uploadBgBtn">Upload Image</button>
        <button type="button" class="d-btn" id="clearBgBtn">Reset</button>
        <input type="file" id="bgFileInput" accept="image/png,image/jpeg,image/webp,image/gif" style="display:none" />
      </div>
      <div class="d-row">
        <input class="d-input" id="bgUrlInput" placeholder="https://example.com/wallpaper.jpg" />
        <button type="button" class="d-btn" id="applyBgUrlBtn">Use</button>
      </div>
    </div>
    <div class="d-slider">
      <span>Dim</span>
      <input type="range" id="bgDimSlider" min="0" max="85" value="45" />
      <span id="bgDimVal">45%</span>
    </div>
    <div class="d-slider">
      <span>Blur</span>
      <input type="range" id="bgBlurSlider" min="0" max="16" value="0" />
      <span id="bgBlurVal">0px</span>
    </div>
    <div class="d-row" style="justify-content:space-between">
      <label class="d-chk"><input type="checkbox" id="showStatsChk" checked /> Show stats</label>
      <label class="d-chk"><input type="checkbox" id="showLinksChk" checked /> Show shortcuts</label>
    </div>
  </div>
<script>
  const send = (msg) => window.ipc && window.ipc.postMessage && window.ipc.postMessage(JSON.stringify(msg));
  const PRESETS = {
    default: { label: "Kestrel", css: "radial-gradient(circle at 20% 16%, rgba(249,115,22,0.24), transparent 38%), radial-gradient(circle at 80% 78%, rgba(56,189,248,0.18), transparent 44%), linear-gradient(180deg, #0b0b12 0%, #08080c 100%)" },
    aurora:  { label: "Aurora",  css: "radial-gradient(circle at 18% 22%, rgba(16,185,129,0.42), transparent 45%), radial-gradient(circle at 78% 18%, rgba(56,189,248,0.34), transparent 46%), radial-gradient(circle at 55% 86%, rgba(99,102,241,0.35), transparent 50%), linear-gradient(160deg, #06131a 0%, #090d1a 100%)" },
    sunset:  { label: "Sunset",  css: "radial-gradient(circle at 22% 82%, rgba(251,146,60,0.48), transparent 48%), radial-gradient(circle at 74% 24%, rgba(244,63,94,0.36), transparent 48%), linear-gradient(165deg, #1b0f21 0%, #140c14 100%)" },
    cosmos:  { label: "Cosmos",  css: "radial-gradient(circle at 28% 28%, rgba(168,85,247,0.42), transparent 44%), radial-gradient(circle at 82% 72%, rgba(59,130,246,0.36), transparent 46%), linear-gradient(180deg, #0a0618 0%, #05050b 100%)" },
    forest:  { label: "Forest",  css: "radial-gradient(circle at 25% 20%, rgba(20,184,166,0.32), transparent 46%), radial-gradient(circle at 80% 80%, rgba(34,197,94,0.24), transparent 48%), linear-gradient(180deg, #071310 0%, #080c0b 100%)" },
    minimal: { label: "Minimal", css: "linear-gradient(180deg, #101218 0%, #0a0b0f 100%)" }
  };
  let bgState = {
    preset: "default", url: "", useUpload: false, uploadData: null,
    dim: 45, blur: 0, showStats: true, showLinks: true
  };

  function applyBackground() {
    const layer = document.getElementById("bgLayer");
    const dimEl = document.getElementById("bgDim");
    const dotsEl = document.getElementById("bgDots");
    const hasCustomImg = (bgState.useUpload && bgState.uploadData) || (bgState.url && /^https:\/\//i.test(bgState.url));
    if (hasCustomImg) {
      const src = (bgState.useUpload && bgState.uploadData) ? bgState.uploadData : bgState.url;
      const safeSrc = src
        .replace(/\\/g, "%5C")
        .replace(/"/g, "%22")
        .replace(/\(/g, "%28")
        .replace(/\)/g, "%29")
        .replace(/\s/g, "%20");
      layer.style.backgroundImage = 'url("' + safeSrc + '")';
      dotsEl.style.display = "none";
      dimEl.style.background = "rgba(6, 7, 11, " + (bgState.dim / 100).toFixed(2) + ")";
    } else {
      const p = PRESETS[bgState.preset] || PRESETS.default;
      layer.style.backgroundImage = p.css;
      dotsEl.style.display = bgState.preset === "minimal" ? "none" : "block";
      dimEl.style.background = "rgba(6, 7, 11, " + (Math.min(bgState.dim, 60) / 140).toFixed(2) + ")";
    }
    layer.style.filter = bgState.blur > 0 ? "blur(" + bgState.blur + "px)" : "none";
    document.getElementById("bgDimSlider").value = String(bgState.dim);
    document.getElementById("bgDimVal").textContent = bgState.dim + "%";
    document.getElementById("bgBlurSlider").value = String(bgState.blur);
    document.getElementById("bgBlurVal").textContent = bgState.blur + "px";
    document.getElementById("statsSection").style.display = bgState.showStats ? "grid" : "none";
    document.getElementById("linksSection").style.display = bgState.showLinks ? "block" : "none";
    document.getElementById("showStatsChk").checked = bgState.showStats;
    document.getElementById("showLinksChk").checked = bgState.showLinks;
    renderSwatches();
  }

  function pushBg() {
    send({
      type: "save_newtab_bg",
      preset: bgState.preset,
      url: bgState.url || null,
      dim: Number(bgState.dim),
      blur: Number(bgState.blur),
      show_stats: !!bgState.showStats,
      show_links: !!bgState.showLinks
    });
  }

  function renderSwatches() {
    const grid = document.getElementById("swatchGrid");
    grid.innerHTML = "";
    Object.keys(PRESETS).forEach((key) => {
      const b = document.createElement("button");
      b.type = "button";
      const isAct = !bgState.useUpload && !bgState.url && bgState.preset === key;
      b.className = "swatch" + (isAct ? " active" : "");
      b.style.backgroundImage = PRESETS[key].css;
      b.textContent = PRESETS[key].label;
      b.onclick = () => {
        bgState.preset = key;
        bgState.url = "";
        bgState.useUpload = false;
        applyBackground();
        send({ type: "clear_newtab_bg_upload", preset: key });
      };
      grid.appendChild(b);
    });
  }

  document.getElementById("customizeBtn").onclick = () => {
    document.getElementById("customDrawer").classList.toggle("open");
  };
  document.getElementById("closeDrawerBtn").onclick = () => {
    document.getElementById("customDrawer").classList.remove("open");
  };
  document.getElementById("uploadBgBtn").onclick = () => document.getElementById("bgFileInput").click();
  document.getElementById("bgFileInput").addEventListener("change", (e) => {
    const file = e.target.files && e.target.files[0];
    if (!file) return;
    if (file.size > 12 * 1024 * 1024) {
      alert("Please choose an image smaller than 12 MB.");
      e.target.value = "";
      return;
    }
    const reader = new FileReader();
    reader.onload = () => {
      const dataUrl = String(reader.result || "");
      bgState.uploadData = dataUrl;
      bgState.useUpload = true;
      bgState.url = "";
      applyBackground();
      send({ type: "upload_newtab_bg", data_url: dataUrl });
    };
    reader.readAsDataURL(file);
    e.target.value = "";
  });
  document.getElementById("applyBgUrlBtn").onclick = () => {
    const u = document.getElementById("bgUrlInput").value.trim();
    if (!u) return;
    if (!/^https:\/\//i.test(u)) {
      alert("Please enter an https:// image URL.");
      return;
    }
    bgState.url = u;
    bgState.useUpload = false;
    applyBackground();
    pushBg();
  };
  document.getElementById("clearBgBtn").onclick = () => {
    bgState.preset = "default";
    bgState.url = "";
    bgState.useUpload = false;
    bgState.uploadData = null;
    bgState.dim = 45;
    bgState.blur = 0;
    document.getElementById("bgUrlInput").value = "";
    applyBackground();
    send({ type: "clear_newtab_bg_upload", preset: "default" });
  };
  document.getElementById("bgDimSlider").addEventListener("input", (e) => {
    bgState.dim = Number(e.target.value);
    applyBackground();
  });
  document.getElementById("bgDimSlider").addEventListener("change", pushBg);
  document.getElementById("bgBlurSlider").addEventListener("input", (e) => {
    bgState.blur = Number(e.target.value);
    applyBackground();
  });
  document.getElementById("bgBlurSlider").addEventListener("change", pushBg);
  document.getElementById("showStatsChk").addEventListener("change", (e) => {
    bgState.showStats = e.target.checked;
    applyBackground();
    pushBg();
  });
  document.getElementById("showLinksChk").addEventListener("change", (e) => {
    bgState.showLinks = e.target.checked;
    applyBackground();
    pushBg();
  });
  applyBackground();

  document.getElementById("f").addEventListener("submit", (e) => {
    e.preventDefault();
    const v = document.getElementById("q").value.trim();
    if (!v) return;
    send({ type: "page_navigate", url: v });
  });
  document.getElementById("manageBookmarks").onclick = () => send({ type: "page_navigate", url: "fluxdl://bookmarks" });
  document.getElementById("openHistory").onclick = () => send({ type: "page_navigate", url: "fluxdl://history" });
  document.getElementById("openBookmarks").onclick = () => send({ type: "page_navigate", url: "fluxdl://bookmarks" });
  document.getElementById("openNetwork").onclick = () => send({ type: "page_navigate", url: "fluxdl://network" });
  document.getElementById("openCheck").onclick = () => send({ type: "page_navigate", url: "fluxdl://check" });
  document.getElementById("openExtensions").onclick = () => send({ type: "page_navigate", url: "fluxdl://extensions" });
  document.getElementById("openSettings").onclick = () => send({ type: "page_navigate", url: "fluxdl://settings" });
  document.getElementById("openLogin").onclick = () => send({ type: "page_navigate", url: "fluxdl://login" });
  document.getElementById("openDownloads").onclick = () => send({ type: "page_open_downloads" });
  document.getElementById("setDefaultBtn").onclick = () => send({ type: "open_default_browser_settings" });

  window.fluxdlPage = {
    render(data) {
      if (data.settings) {
        const s = data.settings;
        bgState.preset = s.newtab_bg_preset || "default";
        bgState.url = s.newtab_bg_url || "";
        bgState.useUpload = !!s.newtab_bg_use_upload;
        bgState.dim = typeof s.newtab_bg_dim === "number" ? s.newtab_bg_dim : 45;
        bgState.blur = typeof s.newtab_bg_blur === "number" ? s.newtab_bg_blur : 0;
        bgState.showStats = s.newtab_show_stats !== false;
        bgState.showLinks = s.newtab_show_links !== false;
        if ("newtabBgDataUrl" in data) {
          bgState.uploadData = data.newtabBgDataUrl || null;
        }
        if (document.activeElement !== document.getElementById("bgUrlInput")) {
          document.getElementById("bgUrlInput").value = bgState.url;
        }
        applyBackground();
      }
      if (data.totals) {
        document.getElementById("statBlocked").textContent = String(data.totals.blocked_requests || 0);
        document.getElementById("statUpgraded").textContent = String(data.totals.upgraded_https || 0);
        document.getElementById("statStripped").textContent = String(data.totals.stripped_params || 0);
      }
      if (typeof data.ruleCount === "number") {
        const rc = data.ruleCount;
        document.getElementById("statRules").textContent = rc >= 1000 ? (rc / 1000).toFixed(1) + "k" : String(rc);
      }
      if (typeof data.globalEnabled === "boolean") {
        document.getElementById("shieldBadge").textContent = data.globalEnabled
          ? "Shields Active \u00B7 EasyList + Farbling + HTTPS-First"
          : "Shields Paused Globally";
      }
      const grid = document.getElementById("shortcuts");
      grid.innerHTML = "";
      (data.bookmarks || []).slice(0, 8).forEach((b) => {
        const el = document.createElement("button");
        el.type = "button";
        el.className = "tile";
        el.onclick = () => send({ type: "page_navigate", url: b.url });
        const ico = document.createElement("div");
        ico.className = "ico";
        ico.textContent = (b.title || b.url || "?").trim().charAt(0).toUpperCase();
        const name = document.createElement("div");
        name.className = "name";
        name.textContent = b.title || b.url;
        el.appendChild(ico);
        el.appendChild(name);
        grid.appendChild(el);
      });
    }
  };
</script>
</body>
</html>"##;

pub const BOOKMARKS_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<title>Bookmarks</title>
<style>
  :root { --bg: #09090d; --card: rgba(24,24,32,0.85); --border: rgba(255,255,255,0.10); --text: #fafafa; --muted: #a1a1aa; --accent: #f97316; }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, sans-serif; background: var(--bg); color: var(--text); padding: 32px 20px; }
  .wrap { max-width: 900px; margin: 0 auto; }
  h1 { font-size: 26px; margin-bottom: 6px; }
  .sub { color: var(--muted); font-size: 13px; margin-bottom: 18px; }
  .folders { display: flex; gap: 7px; flex-wrap: wrap; align-items: center; margin-bottom: 16px; }
  .chip {
    display: inline-flex; align-items: center; gap: 6px; padding: 6px 12px;
    border-radius: 999px; border: 1px solid var(--border); background: var(--card);
    color: var(--muted); font-size: 12.5px; cursor: pointer;
  }
  .chip:hover { color: var(--text); }
  .chip.active { background: rgba(249,115,22,0.18); border-color: rgba(249,115,22,0.55); color: #fdba74; font-weight: 600; }
  .chip .cnt { font-size: 11px; opacity: 0.78; }
  .folder-tools { display: flex; gap: 8px; margin-bottom: 16px; flex-wrap: wrap; align-items: center; }
  form { display: flex; gap: 8px; margin-bottom: 18px; flex-wrap: wrap; }
  input, select { padding: 9px 12px; border-radius: 10px; border: 1px solid var(--border); background: var(--card); color: var(--text); outline: none; font-size: 13px; }
  input { flex: 1; min-width: 180px; }
  button { padding: 9px 15px; border-radius: 10px; border: 1px solid var(--border); background: var(--accent); color: #fff; font-weight: 600; cursor: pointer; font-size: 12.5px; }
  button.sec { background: rgba(255,255,255,0.06); color: #f3f4f6; font-weight: 500; }
  button.ghost { background: transparent; color: var(--muted); font-weight: 500; padding: 6px 10px; }
  button.ghost:hover { color: #fca5a5; border-color: rgba(248,113,113,0.45); }
  .list { display: flex; flex-direction: column; gap: 8px; }
  .row { display: flex; align-items: center; gap: 10px; padding: 11px 14px; border-radius: 12px; background: var(--card); border: 1px solid var(--border); flex-wrap: wrap; }
  .meta { flex: 1; min-width: 200px; cursor: pointer; }
  .title { font-size: 14px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .url { font-size: 12px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; margin-top: 2px; }
  .empty { color: var(--muted); font-size: 14px; padding: 24px; text-align: center; background: var(--card); border-radius: 12px; border: 1px dashed var(--border); }
</style>
</head>
<body>
  <div class="wrap">
    <h1>Bookmarks &amp; Folders</h1>
    <p class="sub">Organize bookmarks into folders and import/export Netscape HTML (Chrome/Brave/Edge/Firefox compatible).</p>

    <div class="folders" id="folderChips"></div>

    <div class="folder-tools">
      <input id="newFolderInput" placeholder="New folder name (e.g. Work, Study)" style="max-width:260px" />
      <button type="button" class="sec" id="addFolderBtn">+ New Folder</button>
      <button type="button" class="sec" id="renameFolderBtn" style="display:none">Rename Folder</button>
      <button type="button" class="ghost" id="deleteFolderBtn" style="display:none">Delete Folder</button>
      <span style="flex:1"></span>
      <button type="button" class="sec" id="exportBtn">Export HTML</button>
      <button type="button" class="sec" id="importBtn">Import HTML</button>
      <input type="file" id="importFile" accept=".html,.htm" style="display:none" />
    </div>

    <form id="addForm">
      <input id="titleInput" placeholder="Title (optional)" />
      <input id="urlInput" placeholder="https://example.com" required />
      <select id="folderSelect"></select>
      <button type="submit">Add Bookmark</button>
    </form>

    <div class="list" id="list"></div>
  </div>
<script>
  const send = (msg) => window.ipc && window.ipc.postMessage && window.ipc.postMessage(JSON.stringify(msg));
  let activeFolder = "__all__";
  let lastData = { bookmarks: [], bookmarkFolders: [] };

  document.getElementById("exportBtn").onclick = () => send({ type: "export_bookmarks" });
  document.getElementById("importBtn").onclick = () => document.getElementById("importFile").click();
  document.getElementById("importFile").addEventListener("change", (e) => {
    const file = e.target.files && e.target.files[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => send({ type: "import_bookmarks", html: String(reader.result || "") });
    reader.readAsText(file);
    e.target.value = "";
  });

  document.getElementById("addFolderBtn").onclick = () => {
    const name = document.getElementById("newFolderInput").value.trim();
    if (!name) return;
    send({ type: "add_bookmark_folder", name });
    document.getElementById("newFolderInput").value = "";
    activeFolder = name;
  };
  document.getElementById("renameFolderBtn").onclick = () => {
    if (activeFolder === "__all__" || activeFolder === "__none__") return;
    const next = prompt("Rename folder:", activeFolder);
    if (next && next.trim() && next.trim() !== activeFolder) {
      send({ type: "rename_bookmark_folder", old_name: activeFolder, new_name: next.trim() });
      activeFolder = next.trim();
    }
  };
  document.getElementById("deleteFolderBtn").onclick = () => {
    if (activeFolder === "__all__" || activeFolder === "__none__") return;
    if (confirm("Delete folder \"" + activeFolder + "\"? Bookmarks inside will move to Unfiled.")) {
      send({ type: "delete_bookmark_folder", name: activeFolder });
      activeFolder = "__all__";
    }
  };

  document.getElementById("addForm").addEventListener("submit", (e) => {
    e.preventDefault();
    const url = document.getElementById("urlInput").value.trim();
    const title = document.getElementById("titleInput").value.trim();
    const folder = document.getElementById("folderSelect").value || null;
    if (!url) return;
    send({ type: "add_bookmark", url, title, folder });
    document.getElementById("urlInput").value = "";
    document.getElementById("titleInput").value = "";
  });

  function draw() {
    const items = lastData.bookmarks || [];
    const folders = lastData.bookmarkFolders || [];
    if (lastData.selectedBookmarkFolder) {
      activeFolder = lastData.selectedBookmarkFolder;
    }

    const chips = document.getElementById("folderChips");
    chips.innerHTML = "";
    const mkChip = (key, label, count) => {
      const c = document.createElement("button");
      c.type = "button";
      c.className = "chip" + (activeFolder === key ? " active" : "");
      c.innerHTML = "";
      const s1 = document.createElement("span");
      s1.textContent = label;
      const s2 = document.createElement("span");
      s2.className = "cnt";
      s2.textContent = "(" + count + ")";
      c.appendChild(s1); c.appendChild(s2);
      c.onclick = () => {
        activeFolder = key;
        lastData.selectedBookmarkFolder = null;
        draw();
      };
      chips.appendChild(c);
    };
    mkChip("__all__", "All", items.length);
    mkChip("__none__", "Unfiled", items.filter(b => !b.folder).length);
    folders.forEach(f => mkChip(f, "📁 " + f, items.filter(b => b.folder === f).length));

    const isCustom = activeFolder !== "__all__" && activeFolder !== "__none__" && folders.includes(activeFolder);
    document.getElementById("renameFolderBtn").style.display = isCustom ? "inline-flex" : "none";
    document.getElementById("deleteFolderBtn").style.display = isCustom ? "inline-flex" : "none";

    const sel = document.getElementById("folderSelect");
    const prevSel = sel.value;
    sel.innerHTML = '<option value="">Unfiled</option>';
    folders.forEach(f => {
      const o = document.createElement("option");
      o.value = f; o.textContent = f;
      sel.appendChild(o);
    });
    sel.value = isCustom ? activeFolder : (folders.includes(prevSel) ? prevSel : "");

    const list = document.getElementById("list");
    list.innerHTML = "";
    const visible = items.filter(b => {
      if (activeFolder === "__all__") return true;
      if (activeFolder === "__none__") return !b.folder;
      return b.folder === activeFolder;
    });
    if (!visible.length) {
      const empty = document.createElement("div");
      empty.className = "empty";
      empty.textContent = "No bookmarks in this folder yet.";
      list.appendChild(empty);
      return;
    }
    visible.forEach((b) => {
      const row = document.createElement("div");
      row.className = "row";
      const meta = document.createElement("div");
      meta.className = "meta";
      meta.onclick = () => send({ type: "page_navigate", url: b.url });
      const t = document.createElement("div");
      t.className = "title";
      t.textContent = b.title || b.url;
      const u = document.createElement("div");
      u.className = "url";
      u.textContent = b.url;
      meta.appendChild(t);
      meta.appendChild(u);

      const moveSel = document.createElement("select");
      moveSel.title = "Move to folder";
      moveSel.innerHTML = '<option value="">Unfiled</option>';
      folders.forEach(f => {
        const o = document.createElement("option");
        o.value = f; o.textContent = f;
        moveSel.appendChild(o);
      });
      moveSel.value = b.folder || "";
      moveSel.onchange = () => send({ type: "move_bookmark_folder", id: b.id, folder: moveSel.value || null });

      const del = document.createElement("button");
      del.type = "button";
      del.className = "ghost";
      del.textContent = "Delete";
      del.onclick = () => send({ type: "remove_bookmark", id: b.id });

      row.appendChild(meta);
      row.appendChild(moveSel);
      row.appendChild(del);
      list.appendChild(row);
    });
  }

  window.fluxdlPage = {
    render(data) {
      lastData = data || lastData;
      if (data && data.selectedBookmarkFolder) {
        activeFolder = data.selectedBookmarkFolder;
      }
      draw();
    }
  };
</script>
</body>
</html>"##;

pub const HISTORY_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<title>History</title>
<style>
  :root { --bg: #09090d; --card: rgba(24,24,32,0.85); --border: rgba(255,255,255,0.10); --text: #fafafa; --muted: #a1a1aa; --danger: #ef4444; }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, sans-serif; background: var(--bg); color: var(--text); padding: 32px 20px; }
  .wrap { max-width: 820px; margin: 0 auto; }
  .head { display: flex; justify-content: space-between; align-items: center; margin-bottom: 16px; gap: 12px; }
  h1 { font-size: 26px; }
  .bar { display: flex; gap: 10px; margin-bottom: 18px; }
  input { flex: 1; padding: 10px 12px; border-radius: 10px; border: 1px solid var(--border); background: var(--card); color: var(--text); outline: none; }
  button { padding: 8px 14px; border-radius: 10px; border: 1px solid rgba(239,68,68,0.45); background: rgba(239,68,68,0.14); color: #fecaca; cursor: pointer; font-weight: 500; }
  button.ghost { border-color: var(--border); background: transparent; color: var(--muted); padding: 6px 10px; }
  button.ghost:hover { color: #fca5a5; }
  .list { display: flex; flex-direction: column; gap: 8px; }
  .row { display: flex; align-items: center; gap: 12px; padding: 11px 14px; border-radius: 12px; background: var(--card); border: 1px solid var(--border); }
  .meta { flex: 1; min-width: 0; cursor: pointer; }
  .title { font-size: 14px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .url { font-size: 12px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; margin-top: 2px; }
  .when { font-size: 11px; color: var(--muted); white-space: nowrap; }
  .empty { color: var(--muted); font-size: 14px; padding: 24px; text-align: center; background: var(--card); border-radius: 12px; border: 1px dashed var(--border); }
</style>
</head>
<body>
  <div class="wrap">
    <div class="head">
      <h1>History</h1>
      <button id="clearBtn">Clear All</button>
    </div>
    <div class="bar"><input id="filter" placeholder="Search history..." /></div>
    <div class="list" id="list"></div>
  </div>
<script>
  const send = (msg) => window.ipc && window.ipc.postMessage && window.ipc.postMessage(JSON.stringify(msg));
  let allItems = [];
  function draw() {
    const q = document.getElementById("filter").value.trim().toLowerCase();
    const list = document.getElementById("list");
    list.innerHTML = "";
    const filtered = allItems.filter((h) => !q || (h.title || "").toLowerCase().includes(q) || (h.url || "").toLowerCase().includes(q));
    if (!filtered.length) {
      const empty = document.createElement("div");
      empty.className = "empty";
      empty.textContent = q ? "No matching history entries." : "Browsing history is empty.";
      list.appendChild(empty);
      return;
    }
    filtered.forEach((h) => {
      const row = document.createElement("div");
      row.className = "row";
      const meta = document.createElement("div");
      meta.className = "meta";
      meta.onclick = () => send({ type: "page_navigate", url: h.url });
      const t = document.createElement("div");
      t.className = "title";
      t.textContent = h.title || h.url;
      const u = document.createElement("div");
      u.className = "url";
      u.textContent = h.url + (h.visit_count > 1 ? " (" + h.visit_count + " visits)" : "");
      meta.appendChild(t);
      meta.appendChild(u);
      const when = document.createElement("div");
      when.className = "when";
      when.textContent = h.visited_at ? new Date(h.visited_at).toLocaleString() : "";
      const del = document.createElement("button");
      del.type = "button";
      del.className = "ghost";
      del.textContent = "Remove";
      del.onclick = () => send({ type: "remove_history", url: h.url });
      row.appendChild(meta);
      row.appendChild(when);
      row.appendChild(del);
      list.appendChild(row);
    });
  }
  document.getElementById("filter").addEventListener("input", draw);
  document.getElementById("clearBtn").addEventListener("click", () => send({ type: "clear_history" }));
  window.fluxdlPage = {
    render(data) {
      allItems = data.history || [];
      draw();
    }
  };
</script>
</body>
</html>"##;

pub const SETTINGS_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>Settings</title>
<style>
  :root {
    --bg: #0b0d12;
    --sidebar: #11141b;
    --card: #161922;
    --border: rgba(255,255,255,0.09);
    --text: #f3f4f6;
    --muted: #9ca3af;
    --accent: #fb542b;
    --ok: #22c55e;
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, sans-serif;
    background: var(--bg); color: var(--text); min-height: 100vh;
    display: flex;
  }
  .sidebar {
    width: 240px; flex: 0 0 240px; background: var(--sidebar);
    border-right: 1px solid var(--border); padding: 20px 14px;
    position: sticky; top: 0; height: 100vh; overflow-y: auto;
    display: flex; flex-direction: column; gap: 6px;
  }
  .brand { font-size: 16px; font-weight: 700; padding: 4px 10px 12px; color: #fff; display: flex; align-items: center; gap: 8px; }
  .brand span { color: var(--accent); }
  .search-box {
    width: 100%; padding: 8px 11px; border-radius: 9px; margin-bottom: 10px;
    border: 1px solid var(--border); background: #0c0e14; color: var(--text);
    font-size: 12.5px; outline: none;
  }
  .search-box:focus { border-color: rgba(251,84,43,0.6); }
  .nav-btn {
    display: flex; align-items: center; gap: 9px; width: 100%;
    padding: 9px 11px; border-radius: 9px; border: none;
    background: transparent; color: var(--muted); font-size: 13px; font-weight: 500;
    cursor: pointer; text-align: left; transition: background 110ms ease, color 110ms ease;
  }
  .nav-btn:hover { background: rgba(255,255,255,0.05); color: var(--text); }
  .nav-btn.active { background: rgba(251,84,43,0.16); color: #fdba74; font-weight: 600; }
  .nav-btn svg { width: 16px; height: 16px; flex: 0 0 auto; }

  .main {
    flex: 1; padding: 28px 34px 60px; max-width: 860px;
    display: flex; flex-direction: column; gap: 18px;
  }
  .topbar { display: flex; justify-content: space-between; align-items: center; gap: 12px; }
  h1 { font-size: 24px; letter-spacing: -0.02em; }
  .status { font-size: 12px; color: #86efac; min-height: 16px; }
  .section { display: flex; flex-direction: column; gap: 12px; }
  .section.hidden { display: none; }
  .sec-title { font-size: 12px; text-transform: uppercase; letter-spacing: 0.08em; color: var(--muted); padding-left: 2px; margin-top: 6px; }
  .card {
    background: var(--card); border: 1px solid var(--border);
    border-radius: 14px; overflow: hidden;
  }
  .row {
    display: flex; align-items: center; justify-content: space-between; gap: 18px;
    padding: 15px 18px; border-bottom: 1px solid var(--border); flex-wrap: wrap;
  }
  .row:last-child { border-bottom: none; }
  .row.col { flex-direction: column; align-items: stretch; gap: 8px; }
  .row.match-hidden { display: none; }
  .lbl { font-size: 13.5px; font-weight: 600; }
  .desc { font-size: 12px; color: var(--muted); margin-top: 2px; line-height: 1.4; }
  input[type="text"], select {
    padding: 8px 11px; border-radius: 8px; border: 1px solid var(--border);
    background: #0d1016; color: var(--text); font-size: 12.5px; outline: none; min-width: 190px;
  }
  input[type="text"]:focus, select:focus { border-color: rgba(251,84,43,0.6); }

  /* Toggle switch */
  .switch { position: relative; width: 40px; height: 22px; flex: 0 0 40px; display: inline-block; }
  .switch input { opacity: 0; width: 0; height: 0; }
  .slider {
    position: absolute; inset: 0; border-radius: 999px; cursor: pointer;
    background: rgba(255,255,255,0.16); transition: background 150ms ease;
  }
  .slider::before {
    content: ""; position: absolute; left: 3px; top: 3px; width: 16px; height: 16px;
    border-radius: 50%; background: #fff; transition: transform 150ms ease;
  }
  .switch input:checked + .slider { background: var(--accent); }
  .switch input:checked + .slider::before { transform: translateX(18px); }

  button.btn {
    padding: 7px 13px; border-radius: 8px; border: 1px solid var(--border);
    background: rgba(255,255,255,0.04); color: var(--text); cursor: pointer;
    font-size: 12.5px; font-weight: 500;
  }
  button.btn:hover { border-color: rgba(251,84,43,0.55); color: #fdba74; }
  button.btn.primary { background: var(--accent); border-color: var(--accent); color: #fff; font-weight: 600; }
  button.btn.primary:hover { filter: brightness(1.08); color: #fff; }
  button.btn.danger { border-color: rgba(239,68,68,0.45); color: #fca5a5; }
  button.btn.danger:hover { background: rgba(239,68,68,0.15); }

  .shortcuts { width: 100%; border-collapse: collapse; font-size: 12.5px; }
  .shortcuts td { padding: 9px 18px; border-bottom: 1px solid var(--border); }
  .shortcuts tr:last-child td { border-bottom: none; }
  .shortcuts td:first-child { width: 190px; }
  kbd {
    display: inline-block; padding: 2px 7px; border-radius: 6px;
    background: #0d1016; border: 1px solid rgba(255,255,255,0.16);
    font-family: ui-monospace, Consolas, monospace; font-size: 11px; color: #e5e7eb;
  }
  .badge {
    display: inline-block; padding: 2px 8px; border-radius: 999px; font-size: 11px; font-weight: 600;
    background: rgba(34,197,94,0.16); color: #86efac;
  }
  .badge.off { background: rgba(255,255,255,0.08); color: var(--muted); }
  @media (max-width: 720px) {
    body { flex-direction: column; }
    .sidebar { width: 100%; height: auto; position: static; flex-direction: row; flex-wrap: wrap; border-right: none; border-bottom: 1px solid var(--border); }
    .main { padding: 18px 16px 40px; }
  }
</style>
</head>
<body>
  <aside class="sidebar">
    <div class="brand"><span>&#9679;</span> Kestrel Settings</div>
    <input class="search-box" id="settingsSearch" placeholder="Search settings..." />
    <button class="nav-btn active" data-sec="general">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M12 1v2m0 18v2M4.22 4.22l1.42 1.42m12.72 12.72 1.42 1.42M1 12h2m18 0h2M4.22 19.78l1.42-1.42M18.36 5.64l1.42-1.42"/></svg>
      <span>General &amp; Startup</span>
    </button>
    <button class="nav-btn" data-sec="shields">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 2 4 5v6.09c0 5.05 3.41 9.76 8 10.91 4.59-1.15 8-5.86 8-10.91V5l-8-3z"/></svg>
      <span>Shields &amp; Adblock</span>
    </button>
    <button class="nav-btn" data-sec="network">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"/><path d="M2 12h20M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>
      <span>Tor, VPN &amp; Proxy</span>
    </button>
    <button class="nav-btn" data-sec="privacy">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>
      <span>Privacy &amp; Data</span>
    </button>
    <button class="nav-btn" data-sec="downloads">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>
      <span>Downloads (FluxDL)</span>
    </button>
    <button class="nav-btn" data-sec="account">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="8" r="4"/><path d="M4 20c0-4 3.6-7 8-7s8 3 8 7"/></svg>
      <span>Account &amp; Google</span>
    </button>
    <button class="nav-btn" data-sec="shortcuts">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="4" width="20" height="16" rx="2"/><path d="M6 8h.01M10 8h.01M14 8h.01M18 8h.01M8 12h.01M12 12h.01M16 12h.01M7 16h10"/></svg>
      <span>Shortcuts &amp; About</span>
    </button>
  </aside>

  <main class="main">
    <div class="topbar">
      <h1 id="pageTitle">General &amp; Startup</h1>
      <div class="status" id="savedStatus"></div>
    </div>

    <!-- GENERAL -->
    <section class="section" id="sec-general">
      <div class="card">
        <div class="row">
          <div>
            <div class="lbl">Default Search Engine</div>
            <div class="desc">Used when typing search queries in the address bar or New Tab.</div>
          </div>
          <select id="searchEngine">
            <option value="brave">Brave Search</option>
            <option value="duck_duck_go">DuckDuckGo</option>
            <option value="google">Google</option>
            <option value="startpage">Startpage</option>
          </select>
        </div>
        <div class="row">
          <div>
            <div class="lbl">New Tab Wallpaper</div>
            <div class="desc">Pick a preset, upload your own photo (PNG/JPG/WebP/GIF), or adjust blur &amp; dim using the Customize button on New Tab.</div>
          </div>
          <button class="btn primary" id="openNewTabCustomizeBtn">Open New Tab</button>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Browser Theme</div>
            <div class="desc">Applies live across the toolbar, tabs, and bookmarks bar.</div>
          </div>
          <select id="themeSelect">
            <option value="obsidian">Obsidian (Kestrel Orange)</option>
            <option value="midnight">Midnight Blue</option>
            <option value="emerald">Emerald</option>
            <option value="crimson">Crimson</option>
            <option value="violet">Violet</option>
            <option value="nord">Nord Frost</option>
            <option value="sunset">Sunset Amber</option>
            <option value="ocean">Ocean Teal</option>
            <option value="rose">Rose Quartz</option>
            <option value="forest">Deep Forest</option>
            <option value="solarized">Solarized Dark</option>
            <option value="light">Soft Light</option>
          </select>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Ember Private Tab Timer</div>
            <div class="desc">Automatically close &amp; clear private tabs after inactivity.</div>
          </div>
          <select id="emberMinutes">
            <option value="0">Off</option>
            <option value="5">5 minutes</option>
            <option value="15">15 minutes</option>
            <option value="30">30 minutes</option>
            <option value="60">60 minutes</option>
          </select>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Auto-Sleep Background Tabs</div>
            <div class="desc">Drop inactive tabs to low WebView2 memory level automatically to save RAM.</div>
          </div>
          <label class="switch"><input type="checkbox" id="autoSleepTabs" /><span class="slider"></span></label>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Auto-Sleep RAM Threshold</div>
            <div class="desc">Automatically sleep idle background tabs when Kestrel's working set reaches this limit.</div>
          </div>
          <select id="autoSleepRamMb">
            <option value="0">Off (10-min idle only)</option>
            <option value="400">400 MB</option>
            <option value="600">600 MB</option>
            <option value="800">800 MB</option>
            <option value="1200">1200 MB</option>
            <option value="1600">1600 MB</option>
          </select>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Show Bookmarks Bar</div>
            <div class="desc">Display saved quick-access bookmarks right below the address bar.</div>
          </div>
          <label class="switch"><input type="checkbox" id="showBookmarksBar" /><span class="slider"></span></label>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Restore Previous Tabs on Startup</div>
            <div class="desc">Automatically reopen your non-private tabs when Kestrel launches.</div>
          </div>
          <label class="switch"><input type="checkbox" id="restoreSession" /><span class="slider"></span></label>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Custom Search URL Template</div>
            <div class="desc">Optional override with <code>{query}</code>. Also supports bangs: <code>!gh</code>, <code>!yt</code>, <code>!w</code>, <code>!rs</code>, <code>!docs</code>, <code>!ddg</code>, <code>!g</code>, <code>!b</code>, <code>!r</code>, <code>!so</code>.</div>
          </div>
          <input type="text" id="customSearchTemplate" placeholder="https://kagi.com/search?q={query}" />
        </div>
        <div class="row">
          <div>
            <div class="lbl">Custom Home URL</div>
            <div class="desc">Optional URL for home/reference (leave blank for Kestrel New Tab).</div>
          </div>
          <input type="text" id="homeUrl" placeholder="fluxdl://newtab" />
        </div>
        <div class="row">
          <div>
            <div class="lbl">Chrome / Edge Extensions</div>
            <div class="desc">Manage unpacked Chromium MV3/MV2 extensions loaded natively inside WebView2.</div>
          </div>
          <button class="btn primary" id="openExtensionsBtn">Manage Extensions</button>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Set Kestrel as Default Browser</div>
            <div class="desc">Registers Kestrel for HTTP/HTTPS &amp; HTML links (no admin required) and opens Windows Default Apps so you can pick Kestrel in one click.</div>
          </div>
          <button class="btn primary" id="defaultBrowserBtn">Set as Default Browser</button>
        </div>
      </div>
    </section>

    <!-- SHIELDS -->
    <section class="section hidden" id="sec-shields">
      <div class="card">
        <div class="row">
          <div>
            <div class="lbl">Shields Global Protection</div>
            <div class="desc">Master switch for EasyList network ad/tracker blocking and cosmetic hiding.</div>
          </div>
          <label class="switch"><input type="checkbox" id="blockAdsGlobally" /><span class="slider"></span></label>
        </div>
        <div class="row">
          <div>
            <div class="lbl">HTTPS-First Upgrades</div>
            <div class="desc">Automatically upgrade public HTTP connections to encrypted HTTPS (exempts localhost &amp; .onion).</div>
          </div>
          <label class="switch"><input type="checkbox" id="httpsUpgrade" /><span class="slider"></span></label>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Strip Tracking Params &amp; Debounce Redirects</div>
            <div class="desc">Remove utm_*, fbclid, gclid, si and unwrap google.com/url, l.facebook.com redirect trackers.</div>
          </div>
          <label class="switch"><input type="checkbox" id="stripTrackers" /><span class="slider"></span></label>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Anti-Fingerprinting Farbling</div>
            <div class="desc">Deterministic per-origin noise for Canvas 2D, AudioBuffer, and WebGL renderer masking.</div>
          </div>
          <label class="switch"><input type="checkbox" id="fingerprintFarbling" /><span class="slider"></span></label>
        </div>
      </div>
      <div class="card">
        <div class="row">
          <div>
            <div class="lbl">Filter Lists (EasyList + EasyPrivacy + Peter Lowe)</div>
            <div class="desc" id="rulesCountText">Checking active rules...</div>
          </div>
          <button class="btn primary" id="updateFiltersBtn">Update Filter Lists</button>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Per-Site Shields Allowlist</div>
            <div class="desc" id="allowlistText">No sites allowlisted.</div>
          </div>
          <button class="btn" id="resetAllowlistBtn">Reset Allowlist</button>
        </div>
      </div>
    </section>

    <!-- NETWORK -->
    <section class="section hidden" id="sec-network">
      <div class="card">
        <div class="row">
          <div>
            <div class="lbl">Active Routing Mode</div>
            <div class="desc" id="netHealthText">Checking Tor / WireGuard SOCKS5 reachability...</div>
          </div>
          <select id="routingMode">
            <option value="direct">Direct (.onion blocked)</option>
            <option value="tor">Tor (SOCKS5 remote DNS)</option>
            <option value="wire_guard">WireGuard VPN (BYO)</option>
            <option value="tor_over_wire_guard">Tor + WireGuard (Double Hop)</option>
          </select>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Fail-Closed Kill-Switch</div>
            <div class="desc">Block all non-local traffic (HTTP 403) if Tor or WireGuard drops — never falls back to Direct.</div>
          </div>
          <label class="switch"><input type="checkbox" id="killSwitch" /><span class="slider"></span></label>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Tor Security Level</div>
            <div class="desc">Safest enforces strict fingerprinting protection &amp; script blocking preset.</div>
          </div>
          <select id="torLevel">
            <option value="standard">Standard</option>
            <option value="safer">Safer</option>
            <option value="safest">Safest</option>
          </select>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Encrypted DNS (DoH)</div>
            <div class="desc">Native Chromium DNS-over-HTTPS (takes full effect on restart).</div>
          </div>
          <select id="dnsProvider">
            <option value="cloudflare">Cloudflare (1.1.1.1)</option>
            <option value="quad9">Quad9 (Security)</option>
            <option value="ad_guard">AdGuard (Ad-blocking)</option>
            <option value="google">Google DNS</option>
            <option value="open_dns">OpenDNS</option>
            <option value="clean_browsing">CleanBrowsing</option>
            <option value="custom">Custom DoH URL</option>
            <option value="system">System Default</option>
          </select>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Custom DoH Template URL</div>
            <div class="desc">Used only when Encrypted DNS is set to Custom.</div>
          </div>
          <input type="text" id="customDohUrl" placeholder="https://dns.example/dns-query" />
        </div>
        <div class="row">
          <div>
            <div class="lbl">Tor SOCKS5 Address</div>
            <div class="desc">Default: 127.0.0.1:9050 (tor.exe) or 127.0.0.1:9150 (Tor Browser).</div>
          </div>
          <input type="text" id="torSocks" placeholder="127.0.0.1:9050" />
        </div>
        <div class="row">
          <div>
            <div class="lbl">WireGuard SOCKS5 Address</div>
            <div class="desc">Optional local SOCKS5 bridge (Mullvad, gluetun, self-hosted).</div>
          </div>
          <input type="text" id="wgSocks" placeholder="127.0.0.1:1080" />
        </div>
        <div class="row">
          <div>
            <div class="lbl">Proxy Bypass List</div>
            <div class="desc">Comma-separated hosts that bypass the proxy (e.g. localhost, 127.0.0.1, *.local).</div>
          </div>
          <input type="text" id="proxyBypassHosts" placeholder="localhost,127.0.0.1,*.local" />
        </div>
        <div class="row">
          <div>
            <div class="lbl">Full Network &amp; WireGuard .conf Center</div>
            <div class="desc" id="proxyAddrText">Validate BYO WireGuard configs &amp; inspect live proxy stats.</div>
          </div>
          <div style="display:flex;gap:8px">
            <button class="btn" id="probeNetBtn">Re-check Health</button>
            <button class="btn primary" id="openNetworkBtn">Open Tor / VPN Hub</button>
          </div>
        </div>
      </div>
    </section>

    <!-- PRIVACY -->
    <section class="section hidden" id="sec-privacy">
      <div class="card">
        <div class="row">
          <div>
            <div class="lbl">Send Privacy Headers (Sec-GPC &amp; DNT)</div>
            <div class="desc">Attach Sec-GPC: 1 and DNT: 1 on HTTP requests routed through aegis-proxy.</div>
          </div>
          <label class="switch"><input type="checkbox" id="sendPrivacyHeaders" /><span class="slider"></span></label>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Clear History on Exit</div>
            <div class="desc">Automatically wipe saved browsing history every time you close Kestrel.</div>
          </div>
          <label class="switch"><input type="checkbox" id="clearHistoryOnExit" /><span class="slider"></span></label>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Clear Cookies on Exit (Forgetful Browsing)</div>
            <div class="desc">Delete WebView2 cookies whenever Kestrel closes cleanly.</div>
          </div>
          <label class="switch"><input type="checkbox" id="clearCookiesOnExit" /><span class="slider"></span></label>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Privacy &amp; Leak Self-Test</div>
            <div class="desc">Inspect Shields, DoH, routing mode, kill-switch, GPC, and WebRTC exposure.</div>
          </div>
          <button class="btn primary" id="openCheckBtn">Run Leak Check</button>
        </div>
      </div>
      <div class="card">
        <div class="row">
          <div>
            <div class="lbl">Browsing History</div>
            <div class="desc" id="historyCountText">0 saved entries.</div>
          </div>
          <button class="btn danger" id="clearHistoryBtn">Clear History</button>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Lifetime Privacy Totals</div>
            <div class="desc" id="totalsText">0 blocked · 0 HTTPS upgrades · 0 trackers stripped</div>
          </div>
          <button class="btn" id="resetTotalsBtn">Reset Counters</button>
        </div>
      </div>
    </section>

    <!-- DOWNLOADS -->
    <section class="section hidden" id="sec-downloads">
      <div class="card">
        <div class="row">
          <div>
            <div class="lbl">Route Downloads to FluxDL Daemon</div>
            <div class="desc">Automatically send HTTP, magnet:, .torrent, and FTP downloads to FluxDL.</div>
          </div>
          <label class="switch"><input type="checkbox" id="interceptDownloads" /><span class="slider"></span></label>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Parallel HTTP Connections</div>
            <div class="desc">Number of segmented streams per HTTP file download (more = faster on high-speed links).</div>
          </div>
          <select id="downloadConnections">
            <option value="4">4 connections</option>
            <option value="8">8 connections</option>
            <option value="16">16 connections (default)</option>
            <option value="32">32 connections (turbo)</option>
          </select>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Default Video Quality (yt-dlp)</div>
            <div class="desc">Applied when clicking the toolbar ⚡ button or queuing videos.</div>
          </div>
          <select id="videoQuality">
            <option value="best">Best Available (MP4)</option>
            <option value="1080p">1080p HD (MP4)</option>
            <option value="720p">720p (MP4)</option>
            <option value="480p">480p (Compact)</option>
            <option value="audio_mp3">Audio Only (MP3)</option>
          </select>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Clipboard Link Check</div>
            <div class="desc">Remember preference for detecting copied magnet/video URLs on demand.</div>
          </div>
          <label class="switch"><input type="checkbox" id="watchClipboard" /><span class="slider"></span></label>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Max Download Speed (MB/s)</div>
            <div class="desc">Saved cap preference (0 = unlimited).</div>
          </div>
          <input type="text" id="maxDownloadMbps" placeholder="0" style="min-width:90px;max-width:110px" />
        </div>
        <div class="row">
          <div>
            <div class="lbl">Video Acceleration Engine</div>
            <div class="desc">Uses yt-dlp (--concurrent-fragments 8, --http-chunk-size 10M) + aria2c + ffmpeg merge.</div>
          </div>
          <button class="btn primary" id="openDownloadsBtn">Open FluxDL Downloads</button>
        </div>
      </div>
    </section>

    <!-- ACCOUNT -->
    <section class="section hidden" id="sec-account">
      <div class="card">
        <div class="row">
          <div>
            <div class="lbl" id="acctTitle">Not Signed In</div>
            <div class="desc" id="acctDesc">Sign in with Google (OAuth 2.0 + PKCE) or create a local profile.</div>
          </div>
          <button class="btn primary" id="openLoginBtn">Manage Account</button>
        </div>
        <div class="row col">
          <div>
            <div class="lbl">Google OAuth Client ID (Desktop App)</div>
            <div class="desc">Optional. Used by "Continue with Google" on fluxdl://login (no client secret needed with PKCE).</div>
          </div>
          <input type="text" id="googleClientId" placeholder="123456-abc.apps.googleusercontent.com" style="width:100%" />
        </div>
      </div>
    </section>

    <!-- SHORTCUTS & ABOUT -->
    <section class="section hidden" id="sec-shortcuts">
      <div class="card">
        <table class="shortcuts">
          <tr><td><kbd>Ctrl</kbd> + <kbd>T</kbd></td><td>New tab</td></tr>
          <tr><td><kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>N</kbd></td><td>New private (incognito) tab</td></tr>
          <tr><td><kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>T</kbd></td><td>Reopen last closed tab</td></tr>
          <tr><td><kbd>Ctrl</kbd> + <kbd>W</kbd></td><td>Close active tab (skipped on pinned tabs)</td></tr>
          <tr><td><kbd>Alt</kbd> + <kbd>P</kbd></td><td>Pin / unpin active tab</td></tr>
          <tr><td><kbd>Alt</kbd> + <kbd>M</kbd></td><td>Mute / unmute active tab</td></tr>
          <tr><td><kbd>Alt</kbd> + <kbd>S</kbd></td><td>Toggle Split View (2 tabs side-by-side)</td></tr>
          <tr><td><kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>A</kbd></td><td>Quick Switcher (tabs, bookmarks &amp; history)</td></tr>
          <tr><td><kbd>Ctrl</kbd> + <kbd>+</kbd> / <kbd>-</kbd> / <kbd>0</kbd></td><td>Per-site Zoom in / out / reset</td></tr>
          <tr><td><kbd>Ctrl</kbd> + <kbd>Tab</kbd></td><td>Switch to next tab</td></tr>
          <tr><td><kbd>Ctrl</kbd> + <kbd>L</kbd></td><td>Focus address bar (with autocomplete)</td></tr>
          <tr><td><kbd>Ctrl</kbd> + <kbd>F</kbd></td><td>Find in page</td></tr>
          <tr><td><kbd>Ctrl</kbd> + <kbd>R</kbd> / <kbd>F5</kbd></td><td>Reload page</td></tr>
          <tr><td><kbd>Ctrl</kbd> + <kbd>D</kbd></td><td>Bookmark / unbookmark current page</td></tr>
          <tr><td><kbd>Ctrl</kbd> + <kbd>B</kbd></td><td>Open Bookmarks</td></tr>
          <tr><td><kbd>Ctrl</kbd> + <kbd>H</kbd></td><td>Open History</td></tr>
          <tr><td><kbd>Ctrl</kbd> + <kbd>J</kbd></td><td>Open FluxDL Downloads</td></tr>
        </table>
      </div>
      <div class="card">
        <div class="row">
          <div>
            <div class="lbl">GitHub Update Repository</div>
            <div class="desc">Optional <code>owner/repo</code> to check GitHub Releases for newer versions.</div>
          </div>
          <div style="display:flex;gap:8px;align-items:center">
            <input type="text" id="updateRepo" placeholder="username/kestrel-browser" />
            <button class="btn" id="checkUpdateBtn">Check Updates</button>
          </div>
        </div>
        <div class="row">
          <div>
            <div class="lbl">Kestrel &times; Aegis <span id="settingsVerLabel">v0.6.3</span></div>
            <div class="desc">Rust + WebView2 + adblock-rust + Tokio HTTP/CONNECT/SOCKS5 proxy + FluxDL (HTTP/FTP/yt-dlp/aria2c/BitTorrent).</div>
          </div>
          <div style="display:flex;gap:8px">
            <button class="btn" id="openAboutBtn">About &amp; Licenses</button>
            <button class="btn danger" id="resetSettingsBtn">Reset All Settings</button>
          </div>
        </div>
      </div>
    </section>
  </main>

<script>
  const send = (msg) => window.ipc && window.ipc.postMessage && window.ipc.postMessage(JSON.stringify(msg));
  const titles = {
    general: "General & Startup",
    shields: "Shields & Adblock",
    network: "Tor, VPN & Proxy",
    privacy: "Privacy & Data",
    downloads: "Downloads (FluxDL)",
    account: "Account & Google",
    shortcuts: "Shortcuts & About"
  };

  function showSection(sec) {
    document.querySelectorAll(".nav-btn").forEach((b) => b.classList.toggle("active", b.dataset.sec === sec));
    document.querySelectorAll(".section").forEach((s) => s.classList.toggle("hidden", s.id !== "sec-" + sec));
    document.getElementById("pageTitle").textContent = titles[sec] || "Settings";
  }

  document.querySelectorAll(".nav-btn").forEach((btn) => {
    btn.onclick = () => {
      document.getElementById("settingsSearch").value = "";
      document.querySelectorAll(".row").forEach((r) => r.classList.remove("match-hidden"));
      showSection(btn.dataset.sec);
    };
  });

  // Live settings search across all categories
  document.getElementById("settingsSearch").addEventListener("input", (e) => {
    const q = e.target.value.trim().toLowerCase();
    if (!q) {
      document.querySelectorAll(".row").forEach((r) => r.classList.remove("match-hidden"));
      const active = document.querySelector(".nav-btn.active");
      showSection(active ? active.dataset.sec : "general");
      return;
    }
    document.getElementById("pageTitle").textContent = "Search Results";
    document.querySelectorAll(".section").forEach((sec) => {
      let anyMatch = false;
      sec.querySelectorAll(".row").forEach((row) => {
        const match = row.textContent.toLowerCase().includes(q);
        row.classList.toggle("match-hidden", !match);
        if (match) anyMatch = true;
      });
      sec.classList.toggle("hidden", !anyMatch);
    });
  });

  let saveTimer = null;
  function saveSettings() {
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      send({
        type: "update_settings",
        search_engine: document.getElementById("searchEngine").value,
        theme: document.getElementById("themeSelect").value,
        ember_minutes: Number(document.getElementById("emberMinutes").value) || 0,
        auto_sleep_tabs: document.getElementById("autoSleepTabs").checked,
        auto_sleep_ram_mb: Number(document.getElementById("autoSleepRamMb").value) || 0,
        block_ads_globally: document.getElementById("blockAdsGlobally").checked,
        https_upgrade: document.getElementById("httpsUpgrade").checked,
        strip_trackers: document.getElementById("stripTrackers").checked,
        fingerprint_farbling: document.getElementById("fingerprintFarbling").checked,
        send_privacy_headers: document.getElementById("sendPrivacyHeaders").checked,
        restore_session: document.getElementById("restoreSession").checked,
        show_bookmarks_bar: document.getElementById("showBookmarksBar").checked,
        clear_history_on_exit: document.getElementById("clearHistoryOnExit").checked,
        clear_cookies_on_exit: document.getElementById("clearCookiesOnExit").checked,
        intercept_downloads: document.getElementById("interceptDownloads").checked,
        download_connections: Number(document.getElementById("downloadConnections").value) || 16,
        video_quality: document.getElementById("videoQuality").value,
        max_download_mbps: Number(document.getElementById("maxDownloadMbps").value) || 0,
        watch_clipboard: document.getElementById("watchClipboard").checked,
        custom_search_template: document.getElementById("customSearchTemplate").value.trim(),
        home_url: document.getElementById("homeUrl").value.trim(),
        google_client_id: document.getElementById("googleClientId").value.trim(),
        update_repo: document.getElementById("updateRepo").value.trim()
      });
      document.getElementById("savedStatus").textContent = "Saved.";
      setTimeout(() => { document.getElementById("savedStatus").textContent = ""; }, 2000);
    }, 80);
  }

  function saveNetwork() {
    send({
      type: "update_network",
      mode: document.getElementById("routingMode").value,
      kill_switch: document.getElementById("killSwitch").checked,
      tor_level: document.getElementById("torLevel").value,
      dns_provider: document.getElementById("dnsProvider").value,
      custom_doh_url: document.getElementById("customDohUrl").value.trim(),
      tor_socks_addr: document.getElementById("torSocks").value.trim() || "127.0.0.1:9050",
      wg_socks_addr: document.getElementById("wgSocks").value.trim(),
      proxy_bypass_hosts: document.getElementById("proxyBypassHosts").value.trim()
    });
    document.getElementById("savedStatus").textContent = "Network policy updated.";
  }

  [
    "searchEngine","themeSelect","emberMinutes","autoSleepTabs","autoSleepRamMb",
    "showBookmarksBar","restoreSession","customSearchTemplate","homeUrl",
    "blockAdsGlobally","httpsUpgrade","stripTrackers","fingerprintFarbling",
    "sendPrivacyHeaders","clearHistoryOnExit","clearCookiesOnExit",
    "interceptDownloads","downloadConnections","videoQuality","maxDownloadMbps",
    "watchClipboard","googleClientId","updateRepo"
  ].forEach((id) => {
    const el = document.getElementById(id);
    if (el) el.addEventListener("change", saveSettings);
  });

  ["routingMode","killSwitch","torLevel","dnsProvider","customDohUrl","torSocks","wgSocks","proxyBypassHosts"].forEach((id) => {
    const el = document.getElementById(id);
    if (el) el.addEventListener("change", saveNetwork);
  });

  document.getElementById("updateFiltersBtn").onclick = () => {
    document.getElementById("savedStatus").textContent = "Downloading EasyList + EasyPrivacy + Peter Lowe...";
    send({ type: "update_filters" });
  };
  document.getElementById("resetAllowlistBtn").onclick = () => send({ type: "reset_allowlist" });
  document.getElementById("clearHistoryBtn").onclick = () => send({ type: "clear_history" });
  document.getElementById("resetTotalsBtn").onclick = () => send({ type: "reset_totals" });
  document.getElementById("resetSettingsBtn").onclick = () => send({ type: "reset_settings" });
  document.getElementById("probeNetBtn").onclick = () => send({ type: "probe_network" });
  document.getElementById("openNetworkBtn").onclick = () => send({ type: "page_navigate", url: "fluxdl://network" });
  document.getElementById("openCheckBtn").onclick = () => send({ type: "page_navigate", url: "fluxdl://check" });
  document.getElementById("openAboutBtn").onclick = () => send({ type: "page_navigate", url: "fluxdl://about" });
  document.getElementById("defaultBrowserBtn").onclick = () => send({ type: "open_default_browser_settings" });
  document.getElementById("checkUpdateBtn").onclick = () => send({ type: "check_updates" });
  document.getElementById("openDownloadsBtn").onclick = () => send({ type: "page_open_downloads" });
  document.getElementById("openNewTabCustomizeBtn").onclick = () => send({ type: "page_navigate", url: "fluxdl://newtab" });
  document.getElementById("openExtensionsBtn").onclick = () => send({ type: "page_navigate", url: "fluxdl://extensions" });
  document.getElementById("openLoginBtn").onclick = () => send({ type: "page_navigate", url: "fluxdl://login" });

  window.fluxdlPage = {
    render(data) {
      if (data.settings) {
        const s = data.settings;
        document.getElementById("searchEngine").value = s.search_engine || "brave";
        document.getElementById("themeSelect").value = s.theme || "obsidian";
        document.getElementById("emberMinutes").value = String(s.ember_minutes ?? 15);
        document.getElementById("autoSleepTabs").checked = s.auto_sleep_tabs !== false;
        document.getElementById("autoSleepRamMb").value = String(s.auto_sleep_ram_mb || 0);
        document.getElementById("showBookmarksBar").checked = s.show_bookmarks_bar !== false;
        document.getElementById("restoreSession").checked = s.restore_session !== false;
        if (document.activeElement !== document.getElementById("homeUrl")) {
          document.getElementById("homeUrl").value = s.home_url || "";
        }
        document.getElementById("blockAdsGlobally").checked = s.block_ads_globally !== false;
        document.getElementById("httpsUpgrade").checked = s.https_upgrade !== false;
        document.getElementById("stripTrackers").checked = s.strip_trackers !== false;
        document.getElementById("fingerprintFarbling").checked = s.fingerprint_farbling !== false;
        document.getElementById("sendPrivacyHeaders").checked = s.send_privacy_headers !== false;
        document.getElementById("clearHistoryOnExit").checked = !!s.clear_history_on_exit;
        document.getElementById("clearCookiesOnExit").checked = !!s.clear_cookies_on_exit;
        document.getElementById("interceptDownloads").checked = s.intercept_downloads !== false;
        document.getElementById("downloadConnections").value = String(s.download_connections || 16);
        document.getElementById("videoQuality").value = s.video_quality || "best";
        document.getElementById("watchClipboard").checked = !!s.watch_clipboard;
        if (document.activeElement !== document.getElementById("maxDownloadMbps")) {
          document.getElementById("maxDownloadMbps").value = String(s.max_download_mbps || 0);
        }
        if (document.activeElement !== document.getElementById("customSearchTemplate")) {
          document.getElementById("customSearchTemplate").value = s.custom_search_template || "";
        }
        if (document.activeElement !== document.getElementById("googleClientId")) {
          document.getElementById("googleClientId").value = s.google_client_id || "";
        }
        if (document.activeElement !== document.getElementById("updateRepo")) {
          document.getElementById("updateRepo").value = s.update_repo || "";
        }
      }
      if (data.network) {
        document.getElementById("routingMode").value = data.network.mode || "direct";
        document.getElementById("killSwitch").checked = data.network.kill_switch !== false;
        document.getElementById("torLevel").value = data.network.tor_level || "standard";
        document.getElementById("dnsProvider").value = data.network.dns_provider || "cloudflare";
        if (document.activeElement !== document.getElementById("customDohUrl")) {
          document.getElementById("customDohUrl").value = data.network.custom_doh_url || "";
        }
        if (document.activeElement !== document.getElementById("torSocks")) {
          document.getElementById("torSocks").value = data.network.tor_socks_addr || "127.0.0.1:9050";
        }
        if (document.activeElement !== document.getElementById("wgSocks")) {
          document.getElementById("wgSocks").value = data.network.wg_socks_addr || "";
        }
        if (document.activeElement !== document.getElementById("proxyBypassHosts")) {
          document.getElementById("proxyBypassHosts").value = data.network.proxy_bypass_hosts || "localhost,127.0.0.1,*.local";
        }
      }
      if (data.netHealth) {
        const t = data.netHealth.tor_connected ? "Tor REACHABLE" : "Tor offline";
        const w = data.netHealth.wireguard_connected ? "WireGuard REACHABLE" : "WireGuard offline";
        document.getElementById("netHealthText").textContent = t + " · " + w;
      }
      if (data.proxyAddr) {
        document.getElementById("proxyAddrText").textContent = "Live proxy: http://" + data.proxyAddr;
      }
      if (typeof data.ruleCount === "number") {
        document.getElementById("rulesCountText").textContent =
          data.ruleCount.toLocaleString() + " active rules loaded (EasyList / EasyPrivacy / Peter Lowe).";
      }
      const hosts = data.disabledHosts || [];
      document.getElementById("allowlistText").textContent = hosts.length
        ? "Shields OFF for: " + hosts.join(", ")
        : "No sites allowlisted.";
      const hlen = typeof data.historyCount === "number"
        ? data.historyCount
        : (Array.isArray(data.history) ? data.history.length : 0);
      document.getElementById("historyCountText").textContent = hlen + " saved history entries.";
      if (data.version) {
        const vl = document.getElementById("settingsVerLabel");
        if (vl) vl.textContent = "v" + data.version;
      }
      if (data.totals) {
        document.getElementById("totalsText").textContent =
          (data.totals.blocked_requests || 0) + " blocked · " +
          (data.totals.upgraded_https || 0) + " HTTPS upgrades · " +
          (data.totals.stripped_params || 0) + " trackers stripped";
      }
      if (data.profile) {
        document.getElementById("acctTitle").textContent = data.profile.name + " (" + (data.profile.provider || "local") + ")";
        document.getElementById("acctDesc").textContent = data.profile.email || "Local profile active.";
      } else {
        document.getElementById("acctTitle").textContent = "Not Signed In";
        document.getElementById("acctDesc").textContent = "Sign in with Google (OAuth 2.0 + PKCE) or create a local profile.";
      }
    }
  };
</script>
</body>
</html>"##;

pub const LOGIN_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>Account</title>
<style>
  :root {
    --bg: #08080c;
    --card: rgba(22, 22, 30, 0.86);
    --border: rgba(255,255,255,0.10);
    --text: #fafafa;
    --muted: #a1a1aa;
    --accent: #f97316;
    --ok: #22c55e;
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, sans-serif;
    min-height: 100vh; display: grid; place-items: center; padding: 24px 16px;
    color: var(--text);
    background:
      radial-gradient(circle at 22% 18%, rgba(249,115,22,0.18), transparent 36%),
      radial-gradient(circle at 78% 76%, rgba(59,130,246,0.16), transparent 42%),
      linear-gradient(180deg, #0b0b12 0%, var(--bg) 100%);
  }
  .card {
    width: min(440px, 94vw); padding: 28px; border-radius: 20px;
    background: var(--card); border: 1px solid var(--border);
    box-shadow: 0 24px 70px rgba(0,0,0,0.48);
    display: flex; flex-direction: column; gap: 16px;
  }
  .brand { display: flex; align-items: center; gap: 10px; font-weight: 700; font-size: 15px; color: #fdba74; }
  h1 { font-size: 24px; letter-spacing: -0.02em; }
  p.sub { font-size: 13px; color: var(--muted); line-height: 1.5; }
  .btn-google {
    display: flex; align-items: center; justify-content: center; gap: 10px;
    width: 100%; padding: 11px 16px; border-radius: 12px; border: 1px solid rgba(255,255,255,0.18);
    background: #ffffff; color: #111827; font-size: 14px; font-weight: 600; cursor: pointer;
    transition: transform 120ms ease, filter 120ms ease;
  }
  .btn-google:hover { filter: brightness(0.95); }
  .btn-google:active { transform: scale(0.98); }
  .btn-secondary {
    width: 100%; padding: 10px 14px; border-radius: 12px; border: 1px solid var(--border);
    background: rgba(255,255,255,0.04); color: var(--text); font-size: 13px; font-weight: 500; cursor: pointer;
  }
  .btn-secondary:hover { border-color: rgba(255,255,255,0.24); background: rgba(255,255,255,0.08); }
  .btn-accent {
    width: 100%; padding: 10px 14px; border-radius: 12px; border: none;
    background: linear-gradient(135deg, #fb923c, #ea580c); color: #fff; font-size: 13px; font-weight: 600; cursor: pointer;
  }
  .btn-danger {
    width: 100%; padding: 10px 14px; border-radius: 12px; border: 1px solid rgba(239,68,68,0.45);
    background: rgba(239,68,68,0.14); color: #fecaca; font-size: 13px; font-weight: 600; cursor: pointer;
  }
  .divider {
    display: flex; align-items: center; gap: 10px; font-size: 11px; color: var(--muted);
    text-transform: uppercase; letter-spacing: 0.08em;
  }
  .divider::before, .divider::after { content: ""; flex: 1; height: 1px; background: var(--border); }
  input {
    width: 100%; padding: 10px 12px; border-radius: 10px; border: 1px solid var(--border);
    background: #101017; color: var(--text); font-size: 13px; outline: none;
  }
  input:focus { border-color: rgba(249,115,22,0.55); }
  form { display: flex; flex-direction: column; gap: 10px; }
  .setup-box {
    padding: 12px; border-radius: 12px; background: rgba(249,115,22,0.09);
    border: 1px solid rgba(249,115,22,0.28); font-size: 12px; color: #fed7aa;
    display: none; flex-direction: column; gap: 8px; line-height: 1.45;
  }
  .setup-box.show { display: flex; }
  .profile-row { display: flex; align-items: center; gap: 14px; }
  .avatar {
    width: 54px; height: 54px; border-radius: 50%; flex: 0 0 auto;
    display: grid; place-items: center; font-size: 22px; font-weight: 700;
    background: linear-gradient(135deg, #fb923c, #ea580c); color: #fff;
    object-fit: cover; border: 2px solid rgba(34,197,94,0.65);
  }
  .pname { font-size: 17px; font-weight: 700; }
  .pemail { font-size: 13px; color: var(--muted); }
  .badge {
    display: inline-block; margin-top: 4px; padding: 2px 8px; border-radius: 999px;
    font-size: 11px; font-weight: 600; background: rgba(34,197,94,0.16); color: #86efac;
  }
  .status { font-size: 12px; color: var(--muted); text-align: center; min-height: 16px; }
  .hidden { display: none !important; }
</style>
</head>
<body>
  <div class="card" id="signedOutView">
    <div class="brand">&#128737; Kestrel</div>
    <h1>Sign in to your profile</h1>
    <p class="sub">Use Google (OAuth 2.0 + PKCE via system browser), sign into Google sites directly, or create an instant local profile.</p>

    <button type="button" class="btn-google" id="googleBtn">
      <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
        <path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"/>
        <path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"/>
        <path fill="#FBBC05" d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.07H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.93l2.85-2.22.81-.62z"/>
        <path fill="#EA4335" d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.07l3.66 2.84c.87-2.6 3.3-4.53 6.16-4.53z"/>
      </svg>
      <span>Continue with Google</span>
    </button>

    <div class="setup-box" id="googleSetup">
      <div><strong>One-time setup:</strong> Paste a Google Cloud <em>Desktop app</em> OAuth Client ID (no secret needed for PKCE):</div>
      <input id="clientIdInput" placeholder="123456-abc.apps.googleusercontent.com" />
      <button type="button" class="btn-accent" id="saveAndGoogleBtn">Save Client ID &amp; Sign in</button>
    </div>

    <button type="button" class="btn-secondary" id="googleWebBtn">Sign into Gmail / YouTube / Google in Tab</button>

    <div class="divider">or local profile</div>

    <form id="localForm">
      <input id="localName" placeholder="Your name" required />
      <input id="localEmail" placeholder="Email (optional)" type="email" />
      <button type="submit" class="btn-accent">Continue Locally</button>
    </form>

    <div class="status" id="statusMsg"></div>
  </div>

  <div class="card hidden" id="signedInView">
    <div class="brand">&#128737; Kestrel Account</div>
    <div class="profile-row">
      <div class="avatar" id="avatarEl">U</div>
      <div>
        <div class="pname" id="profileName">User</div>
        <div class="pemail" id="profileEmail"></div>
        <span class="badge" id="profileProvider">Local</span>
      </div>
    </div>
    <button type="button" class="btn-secondary" id="signedInGoogleWebBtn">Open Google Account (Gmail / Drive)</button>
    <button type="button" class="btn-secondary" id="goNewTabBtn">Back to New Tab</button>
    <button type="button" class="btn-danger" id="signOutBtn">Sign Out</button>
  </div>

<script>
  const send = (msg) => window.ipc && window.ipc.postMessage && window.ipc.postMessage(JSON.stringify(msg));
  let currentClientId = "";

  document.getElementById("googleBtn").addEventListener("click", () => {
    if (!currentClientId) {
      document.getElementById("googleSetup").classList.add("show");
      document.getElementById("clientIdInput").focus();
      document.getElementById("statusMsg").textContent = "Add a Google OAuth Client ID once to enable Google Sign-In.";
      return;
    }
    document.getElementById("statusMsg").textContent = "Opening Google Sign-In in your default browser...";
    send({ type: "google_sign_in", client_id: currentClientId });
  });

  document.getElementById("saveAndGoogleBtn").addEventListener("click", () => {
    const id = document.getElementById("clientIdInput").value.trim();
    if (!id) return;
    currentClientId = id;
    document.getElementById("statusMsg").textContent = "Opening Google Sign-In in your default browser...";
    send({ type: "google_sign_in", client_id: id });
  });

  document.getElementById("googleWebBtn").addEventListener("click", () => {
    send({ type: "page_navigate", url: "https://accounts.google.com" });
  });
  document.getElementById("signedInGoogleWebBtn").addEventListener("click", () => {
    send({ type: "page_navigate", url: "https://myaccount.google.com" });
  });
  document.getElementById("goNewTabBtn").addEventListener("click", () => {
    send({ type: "page_navigate", url: "fluxdl://newtab" });
  });
  document.getElementById("signOutBtn").addEventListener("click", () => {
    send({ type: "sign_out" });
  });

  document.getElementById("localForm").addEventListener("submit", (e) => {
    e.preventDefault();
    const name = document.getElementById("localName").value.trim();
    const email = document.getElementById("localEmail").value.trim();
    if (!name) return;
    send({ type: "local_sign_in", name, email });
  });

  window.fluxdlPage = {
    render(data) {
      currentClientId = (data.settings && data.settings.google_client_id) || "";
      if (currentClientId) {
        document.getElementById("clientIdInput").value = currentClientId;
      }
      const outView = document.getElementById("signedOutView");
      const inView = document.getElementById("signedInView");
      if (data.profile) {
        outView.classList.add("hidden");
        inView.classList.remove("hidden");
        document.getElementById("profileName").textContent = data.profile.name || "User";
        document.getElementById("profileEmail").textContent = data.profile.email || "Local profile";
        document.getElementById("profileProvider").textContent =
          data.profile.provider === "google" ? "Signed in with Google" : "Local Profile";
        const av = document.getElementById("avatarEl");
        av.innerHTML = "";
        if (data.profile.picture && /^https:\/\//i.test(data.profile.picture)) {
          const img = document.createElement("img");
          img.src = data.profile.picture;
          img.className = "avatar";
          img.style.border = "none";
          img.alt = "avatar";
          av.appendChild(img);
        } else {
          av.textContent = (data.profile.name || "U").trim().charAt(0).toUpperCase();
        }
      } else {
        inView.classList.add("hidden");
        outView.classList.remove("hidden");
      }
    }
  };
</script>
</body>
</html>"##;

pub const NETWORK_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>Network &amp; Anonymity</title>
<style>
  :root {
    --bg: #08090e;
    --card: rgba(20, 22, 30, 0.90);
    --border: rgba(255,255,255,0.10);
    --text: #f3f4f6;
    --muted: #9ca3af;
    --accent: #fb542b;
    --tor: #a855f7;
    --vpn: #22c55e;
    --danger: #ef4444;
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, sans-serif;
    background:
      radial-gradient(circle at 18% 12%, rgba(168,85,247,0.14), transparent 36%),
      radial-gradient(circle at 82% 84%, rgba(34,197,94,0.12), transparent 40%),
      var(--bg);
    color: var(--text); padding: 28px 20px; min-height: 100vh;
  }
  .wrap { max-width: 820px; margin: 0 auto; display: flex; flex-direction: column; gap: 16px; }
  .head { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap; }
  h1 { font-size: 26px; letter-spacing: -0.02em; }
  .pill {
    padding: 5px 12px; border-radius: 999px; font-size: 12px; font-weight: 700;
    background: rgba(255,255,255,0.06); border: 1px solid var(--border); color: var(--muted);
  }
  .pill.tor { color: #e9d5ff; border-color: rgba(168,85,247,0.55); background: rgba(168,85,247,0.18); }
  .pill.vpn { color: #bbf7d0; border-color: rgba(34,197,94,0.55); background: rgba(34,197,94,0.16); }
  .pill.tripped { color: #fecaca; border-color: rgba(239,68,68,0.65); background: rgba(239,68,68,0.18); }
  .card {
    padding: 18px; border-radius: 14px; background: var(--card);
    border: 1px solid var(--border); display: flex; flex-direction: column; gap: 14px;
  }
  .modes { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
  .mode-btn {
    padding: 12px 10px; border-radius: 11px; border: 1px solid var(--border);
    background: rgba(255,255,255,0.03); color: var(--text); cursor: pointer;
    font-size: 13px; font-weight: 600; text-align: center;
    transition: border-color 120ms ease, background 120ms ease;
  }
  .mode-btn small { display: block; font-size: 10.5px; color: var(--muted); font-weight: 400; margin-top: 3px; }
  .mode-btn.active { border-color: var(--accent); background: rgba(251,84,43,0.16); }
  .mode-btn.active.tor { border-color: var(--tor); background: rgba(168,85,247,0.20); }
  .mode-btn.active.vpn { border-color: var(--vpn); background: rgba(34,197,94,0.18); }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 14px; flex-wrap: wrap; }
  .lbl { font-size: 14px; font-weight: 600; }
  .desc { font-size: 12px; color: var(--muted); margin-top: 2px; line-height: 1.4; }
  input[type="checkbox"] { width: 18px; height: 18px; accent-color: var(--accent); cursor: pointer; }
  input[type="text"], select, textarea {
    padding: 9px 11px; border-radius: 9px; border: 1px solid var(--border);
    background: #0e1017; color: var(--text); font-size: 12.5px; outline: none;
  }
  textarea { width: 100%; min-height: 108px; font-family: ui-monospace, Consolas, monospace; resize: vertical; }
  button.primary {
    padding: 9px 15px; border-radius: 10px; border: none;
    background: linear-gradient(135deg, #fb542b, #ea580c); color: #fff; font-weight: 600; cursor: pointer;
  }
  button.ghost {
    padding: 8px 13px; border-radius: 10px; border: 1px solid var(--border);
    background: transparent; color: var(--text); cursor: pointer; font-size: 12.5px;
  }
  button.ghost:hover { border-color: rgba(255,255,255,0.28); }
  .stats { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; }
  .stat { padding: 12px; border-radius: 11px; background: rgba(255,255,255,0.03); border: 1px solid var(--border); }
  .stat .num { font-size: 20px; font-weight: 700; }
  .stat .k { font-size: 11px; color: var(--muted); margin-top: 2px; }
  .status-line { font-size: 12px; color: var(--muted); }
  .status-line.ok { color: #86efac; }
  .status-line.err { color: #fca5a5; }
  @media (max-width: 640px) { .modes, .stats { grid-template-columns: repeat(2, 1fr); } }
</style>
</head>
<body>
  <div class="wrap">
    <div class="head">
      <div>
        <h1>Kestrel &times; Aegis Network</h1>
        <p class="desc">Fail-closed routing over the live local Tokio HTTP/CONNECT + SOCKS5 proxy.</p>
      </div>
      <span class="pill" id="liveBadge">DIRECT</span>
    </div>

    <div class="card">
      <div class="lbl">Routing Mode</div>
      <div class="modes">
        <button class="mode-btn" data-mode="direct">Direct<small>.onion blocked</small></button>
        <button class="mode-btn" data-mode="tor">Tor<small>SOCKS5 remote DNS</small></button>
        <button class="mode-btn" data-mode="wire_guard">WireGuard<small>BYO VPN proxy</small></button>
        <button class="mode-btn" data-mode="tor_over_wire_guard">Tor + VPN<small>Double hop</small></button>
      </div>
      <div class="row">
        <div>
          <div class="lbl">Fail-Closed Kill-Switch</div>
          <div class="desc">Block all non-local traffic with HTTP 403 when Tor or WireGuard is disconnected (never falls back to Direct).</div>
        </div>
        <input type="checkbox" id="killSwitch" checked />
      </div>
      <div class="row">
        <div>
          <div class="lbl">Encrypted DNS (DoH)</div>
          <div class="desc">Mirrored with Settings. Takes full effect after restart.</div>
        </div>
        <select id="netDnsProvider">
          <option value="cloudflare">Cloudflare (1.1.1.1)</option>
          <option value="quad9">Quad9 (Security)</option>
          <option value="ad_guard">AdGuard (Ad-blocking)</option>
          <option value="google">Google DNS</option>
          <option value="open_dns">OpenDNS</option>
          <option value="clean_browsing">CleanBrowsing</option>
          <option value="system">System Default</option>
        </select>
      </div>
      <div class="row">
        <div>
          <div class="lbl">Tor Security Level</div>
          <div class="desc">Safest enforces strict anti-fingerprinting and blocks scripts.</div>
        </div>
        <select id="torLevel">
          <option value="standard">Standard</option>
          <option value="safer">Safer</option>
          <option value="safest">Safest</option>
        </select>
      </div>
    </div>

    <div class="card">
      <div class="row">
        <div>
          <div class="lbl">Upstream SOCKS5 Endpoints</div>
          <div class="desc" id="healthLine">Checking local transport reachability...</div>
        </div>
        <button class="ghost" id="probeBtn">Re-check Health</button>
      </div>
      <div class="row">
        <div style="flex:1;min-width:200px">
          <div class="desc" style="margin-bottom:4px">Tor SOCKS5 Address (e.g. 127.0.0.1:9050 or 9150)</div>
          <input type="text" id="torSocks" style="width:100%" placeholder="127.0.0.1:9050" />
        </div>
        <div style="flex:1;min-width:200px">
          <div class="desc" style="margin-bottom:4px">WireGuard SOCKS5 Address (optional)</div>
          <input type="text" id="wgSocks" style="width:100%" placeholder="127.0.0.1:1080" />
        </div>
      </div>
      <div class="row">
        <span class="status-line" id="proxyAddrLine">Proxy: starting...</span>
        <button class="primary" id="saveNetBtn">Apply Policy Live</button>
      </div>
    </div>

    <div class="card">
      <div class="lbl">BYO WireGuard <code>.conf</code> Validator</div>
      <div class="desc">Paste a Mullvad, Proton, or self-hosted WireGuard config to validate syntax &amp; extract endpoint summary. Private keys are never saved or logged.</div>
      <textarea id="wgConf" placeholder="[Interface]&#10;PrivateKey = ...&#10;Address = 10.64.0.2/32&#10;&#10;[Peer]&#10;PublicKey = ...&#10;Endpoint = 185.213.154.68:51820&#10;AllowedIPs = 0.0.0.0/0"></textarea>
      <div class="row">
        <span class="status-line" id="wgStatus"></span>
        <button class="ghost" id="validateWgBtn">Validate Config</button>
      </div>
    </div>

    <div class="card">
      <div class="row">
        <div class="lbl">Live Loopback Proxy Telemetry</div>
        <button class="ghost" id="refreshStatsBtn">Refresh</button>
      </div>
      <div class="stats">
        <div class="stat"><div class="num" id="stAllowed">0</div><div class="k">Allowed</div></div>
        <div class="stat"><div class="num" style="color:#fb542b" id="stBlocked">0</div><div class="k">Blocked</div></div>
        <div class="stat"><div class="num" style="color:#ef4444" id="stKill">0</div><div class="k">Kill-Switch 403</div></div>
        <div class="stat"><div class="num" style="color:#a855f7" id="stOnion">0</div><div class="k">.onion Guarded</div></div>
      </div>
      <div class="stats">
        <div class="stat"><div class="num" style="color:#22c55e" id="stRedir">0</div><div class="k">HTTPS 308 Upgrades</div></div>
        <div class="stat"><div class="num" id="stTunnels">0</div><div class="k">CONNECT Tunnels</div></div>
        <div class="stat"><div class="num" id="stActive">0</div><div class="k">Active Conns</div></div>
        <div class="stat"><div class="num" id="stErrors">0</div><div class="k">Errors</div></div>
      </div>
    </div>
  </div>
<script>
  const send = (msg) => window.ipc && window.ipc.postMessage && window.ipc.postMessage(JSON.stringify(msg));
  let selectedMode = "direct";

  function highlightMode() {
    document.querySelectorAll(".mode-btn").forEach((btn) => {
      const m = btn.getAttribute("data-mode");
      btn.className = "mode-btn" + (m === selectedMode
        ? " active" + (m.includes("tor") ? " tor" : m === "wire_guard" ? " vpn" : "")
        : "");
    });
  }

  function pushPolicy() {
    send({
      type: "update_network",
      mode: selectedMode,
      kill_switch: document.getElementById("killSwitch").checked,
      tor_level: document.getElementById("torLevel").value,
      dns_provider: document.getElementById("netDnsProvider").value,
      tor_socks_addr: document.getElementById("torSocks").value.trim() || "127.0.0.1:9050",
      wg_socks_addr: document.getElementById("wgSocks").value.trim()
    });
  }

  document.querySelectorAll(".mode-btn").forEach((btn) => {
    btn.onclick = () => {
      selectedMode = btn.getAttribute("data-mode");
      highlightMode();
      pushPolicy();
    };
  });
  document.getElementById("killSwitch").addEventListener("change", pushPolicy);
  document.getElementById("torLevel").addEventListener("change", pushPolicy);
  document.getElementById("netDnsProvider").addEventListener("change", pushPolicy);
  document.getElementById("saveNetBtn").addEventListener("click", pushPolicy);
  document.getElementById("probeBtn").addEventListener("click", () => send({ type: "probe_network" }));
  document.getElementById("refreshStatsBtn").addEventListener("click", () => send({ type: "probe_network" }));
  document.getElementById("validateWgBtn").addEventListener("click", () => {
    send({ type: "validate_wg", conf: document.getElementById("wgConf").value });
  });

  window.fluxdlPage = {
    render(data) {
      if (data.network) {
        selectedMode = data.network.mode || "direct";
        highlightMode();
        document.getElementById("killSwitch").checked = data.network.kill_switch !== false;
        document.getElementById("torLevel").value = data.network.tor_level || "standard";
        document.getElementById("netDnsProvider").value = data.network.dns_provider || "cloudflare";
        if (document.activeElement !== document.getElementById("torSocks")) {
          document.getElementById("torSocks").value = data.network.tor_socks_addr || "127.0.0.1:9050";
        }
        if (document.activeElement !== document.getElementById("wgSocks")) {
          document.getElementById("wgSocks").value = data.network.wg_socks_addr || "";
        }
      }
      if (data.proxyAddr) {
        document.getElementById("proxyAddrLine").textContent = "Live loopback proxy: http://" + data.proxyAddr;
      }
      if (data.netHealth) {
        const t = data.netHealth.tor_connected ? "Tor: REACHABLE" : "Tor: offline";
        const w = data.netHealth.wireguard_connected ? "WireGuard SOCKS5: REACHABLE" : "WireGuard SOCKS5: offline";
        const el = document.getElementById("healthLine");
        el.textContent = t + "  |  " + w;
        el.className = "desc status-line" + ((data.netHealth.tor_connected || data.netHealth.wireguard_connected) ? " ok" : "");
      }
      const badge = document.getElementById("liveBadge");
      const labels = { direct: "DIRECT", tor: "TOR", wire_guard: "VPN", tor_over_wire_guard: "TOR+VPN" };
      badge.textContent = (data.killSwitchTripped ? "KILL-SWITCH BLOCKING · " : "") + (labels[selectedMode] || "DIRECT");
      badge.className = "pill" + (data.killSwitchTripped ? " tripped" : selectedMode.includes("tor") ? " tor" : selectedMode === "wire_guard" ? " vpn" : "");

      if (data.proxyStats) {
        const s = data.proxyStats;
        document.getElementById("stAllowed").textContent = String(s.allowed_requests || 0);
        document.getElementById("stBlocked").textContent = String(s.blocked_requests || 0);
        document.getElementById("stKill").textContent = String(s.kill_switch_blocks || 0);
        document.getElementById("stOnion").textContent = String(s.onion_blocks || 0);
        document.getElementById("stRedir").textContent = String(s.redirected_requests || 0);
        document.getElementById("stTunnels").textContent = String(s.connect_tunnels || 0);
        document.getElementById("stActive").textContent = String(s.active_connections || 0);
        document.getElementById("stErrors").textContent = String(s.error_count || 0);
      }
      if (data.wgMessage) {
        const el = document.getElementById("wgStatus");
        el.textContent = data.wgMessage.text;
        el.className = "status-line " + (data.wgMessage.ok ? "ok" : "err");
      }
    }
  };
</script>
</body>
</html>"##;

pub const DOWNLOADS_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>Downloads</title>
<style>
  :root {
    --bg: #0b0d12;
    --card: #161922;
    --border: rgba(255,255,255,0.09);
    --text: #f3f4f6;
    --muted: #9ca3af;
    --accent: #fb542b;
    --ok: #22c55e;
    --err: #ef4444;
    --video: #f97316;
    --torrent: #a855f7;
    --http: #38bdf8;
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, sans-serif;
    background: var(--bg); color: var(--text); padding: 28px 24px 60px; min-height: 100vh;
  }
  .wrap { max-width: 900px; margin: 0 auto; display: flex; flex-direction: column; gap: 16px; }
  .head { display: flex; justify-content: space-between; align-items: center; gap: 12px; flex-wrap: wrap; }
  h1 { font-size: 26px; letter-spacing: -0.02em; }
  .sub { font-size: 12.5px; color: var(--muted); margin-top: 3px; }
  .head-right { display: flex; align-items: center; gap: 8px; }
  .pill {
    display: inline-flex; align-items: center; gap: 6px; padding: 5px 11px; border-radius: 999px;
    font-size: 11.5px; font-weight: 600; background: rgba(239,68,68,0.16); color: #fecaca;
    border: 1px solid rgba(239,68,68,0.4);
  }
  .pill.on { background: rgba(34,197,94,0.15); color: #bbf7d0; border-color: rgba(34,197,94,0.45); }
  .dot { width: 7px; height: 7px; border-radius: 50%; background: currentColor; }

  .add-card {
    background: var(--card); border: 1px solid var(--border); border-radius: 14px;
    padding: 14px; display: flex; gap: 8px; flex-wrap: wrap; align-items: center;
  }
  .add-card input {
    flex: 1; min-width: 240px; padding: 10px 13px; border-radius: 10px;
    border: 1px solid var(--border); background: #0d1016; color: var(--text);
    font-size: 13px; outline: none;
  }
  .add-card input:focus { border-color: rgba(251,84,43,0.65); }
  select {
    padding: 10px 11px; border-radius: 10px; border: 1px solid var(--border);
    background: #0d1016; color: var(--text); font-size: 12.5px; outline: none;
  }
  button.btn {
    padding: 8px 13px; border-radius: 9px; border: 1px solid var(--border);
    background: rgba(255,255,255,0.04); color: var(--text); cursor: pointer;
    font-size: 12.5px; font-weight: 500;
  }
  button.btn:hover { border-color: rgba(255,255,255,0.26); }
  button.btn.primary {
    padding: 10px 18px; background: linear-gradient(135deg, #fb542b, #ea580c);
    border-color: transparent; color: #fff; font-weight: 600;
  }
  button.btn.primary:hover { filter: brightness(1.08); }
  button.btn.danger:hover { border-color: rgba(239,68,68,0.55); color: #fca5a5; }

  .summary { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; }
  .stat { background: var(--card); border: 1px solid var(--border); border-radius: 12px; padding: 12px 14px; }
  .stat .num { font-size: 20px; font-weight: 700; }
  .stat .k { font-size: 11px; color: var(--muted); margin-top: 2px; }

  .list { display: flex; flex-direction: column; gap: 10px; }
  .task {
    background: var(--card); border: 1px solid var(--border); border-radius: 14px;
    padding: 14px 16px; display: flex; flex-direction: column; gap: 9px;
  }
  .t-top { display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-wrap: wrap; }
  .t-left { display: flex; align-items: center; gap: 9px; min-width: 0; flex: 1; }
  .proto {
    padding: 2px 7px; border-radius: 6px; font-size: 10px; font-weight: 700;
    letter-spacing: 0.05em; text-transform: uppercase; flex: 0 0 auto;
    background: rgba(56,189,248,0.16); color: #7dd3fc;
  }
  .proto.video { background: rgba(249,115,22,0.18); color: #fdba74; }
  .proto.magnet, .proto.torrent_file, .proto.torrent_url { background: rgba(168,85,247,0.18); color: #e9d5ff; }
  .proto.ftp { background: rgba(34,197,94,0.16); color: #86efac; }
  .t-name { font-size: 14px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .t-actions { display: flex; align-items: center; gap: 6px; flex: 0 0 auto; }
  .t-actions button { padding: 5px 10px; font-size: 11.5px; }

  .bar-bg { height: 6px; border-radius: 999px; background: rgba(255,255,255,0.08); overflow: hidden; }
  .bar-fill {
    height: 100%; border-radius: 999px;
    background: linear-gradient(90deg, #fb542b, #ff8f3f);
    transition: width 250ms ease;
  }
  .bar-fill.done { background: var(--ok); }
  .bar-fill.failed { background: var(--err); }

  .t-meta { display: flex; justify-content: space-between; align-items: center; gap: 10px; font-size: 11.5px; color: var(--muted); flex-wrap: wrap; }
  .err-txt { color: #fca5a5; }
  .empty {
    background: var(--card); border: 1px dashed var(--border); border-radius: 14px;
    padding: 36px 20px; text-align: center; color: var(--muted); font-size: 13.5px;
  }
  @media (max-width: 640px) { .summary { grid-template-columns: repeat(2, 1fr); } }
</style>
</head>
<body>
  <div class="wrap">
    <div class="head">
      <div>
        <h1>Downloads</h1>
        <div class="sub">Segmented HTTP (up to 32x) &middot; yt-dlp + aria2c Video &middot; BitTorrent &middot; FTP</div>
      </div>
      <div class="head-right">
        <span class="pill" id="daemonPill"><span class="dot"></span><span id="daemonTxt">Checking...</span></span>
        <button class="btn" id="openFolderBtn">Open Folder</button>
        <button class="btn" id="clearDoneBtn">Clear Completed</button>
      </div>
    </div>

    <form class="add-card" id="addForm">
      <input id="urlInput" placeholder="Paste HTTP/HTTPS link, YouTube/Instagram video URL, magnet:, .torrent, or FTP..." autocomplete="off" />
      <select id="modeSelect">
        <option value="auto">Auto</option>
        <option value="video">Fast Video (yt-dlp + aria2c)</option>
        <option value="http">HTTP (Segmented)</option>
        <option value="torrent">Torrent / Magnet</option>
      </select>
      <select id="qualitySelect" title="Video quality">
        <option value="best">Best MP4</option>
        <option value="1080p">1080p</option>
        <option value="720p">720p</option>
        <option value="480p">480p</option>
        <option value="audio_mp3">MP3 Audio</option>
      </select>
      <button type="submit" class="btn primary">Download</button>
    </form>

    <div class="summary">
      <div class="stat"><div class="num" id="sumActive">0</div><div class="k">Active</div></div>
      <div class="stat"><div class="num" style="color:#22c55e" id="sumDone">0</div><div class="k">Completed</div></div>
      <div class="stat"><div class="num" style="color:#fb923c" id="sumSpeed">0 B/s</div><div class="k">Total Speed</div></div>
      <div class="stat"><div class="num" id="sumTotal">0</div><div class="k">Total Tasks</div></div>
    </div>

    <div class="list" id="taskList"></div>
  </div>

<script>
  const send = (msg) => window.ipc && window.ipc.postMessage && window.ipc.postMessage(JSON.stringify(msg));

  function fmtBytes(n) {
    if (!n || n <= 0) return "0 B";
    const u = ["B","KB","MB","GB","TB"];
    let i = 0, v = n;
    while (v >= 1024 && i < u.length - 1) { v /= 1024; i++; }
    return (v >= 10 || i === 0 ? v.toFixed(0) : v.toFixed(1)) + " " + u[i];
  }
  function fmtEta(s) {
    if (!s || s <= 0) return "";
    if (s < 60) return s + "s left";
    const m = Math.floor(s / 60), r = s % 60;
    if (m < 60) return m + "m " + r + "s left";
    return Math.floor(m / 60) + "h " + (m % 60) + "m left";
  }

  document.getElementById("addForm").addEventListener("submit", (e) => {
    e.preventDefault();
    const url = document.getElementById("urlInput").value.trim();
    if (!url) return;
    const mode = document.getElementById("modeSelect").value;
    const video_quality = document.getElementById("qualitySelect").value;
    send({ type: "dl_add", url, mode, video_quality });
    document.getElementById("urlInput").value = "";
  });
  document.getElementById("openFolderBtn").onclick = () => send({ type: "dl_open_folder", path: "" });
  document.getElementById("clearDoneBtn").onclick = () => send({ type: "dl_clear_completed" });

  // Live refresh every 1s while Downloads page is open
  setInterval(() => send({ type: "dl_refresh" }), 1000);

  function renderTasks(tasks, online) {
    const pill = document.getElementById("daemonPill");
    const txt = document.getElementById("daemonTxt");
    pill.className = "pill" + (online ? " on" : "");
    txt.textContent = online ? "FluxDL Online" : "FluxDL Offline";

    let active = 0, done = 0, totalSpeed = 0;
    (tasks || []).forEach((t) => {
      const st = (t.status && t.status.state) || "";
      if (st === "downloading" || st === "resolving" || st === "queued") {
        active++;
        totalSpeed += t.download_speed_bps || 0;
      } else if (st === "completed") {
        done++;
      }
    });
    document.getElementById("sumActive").textContent = String(active);
    document.getElementById("sumDone").textContent = String(done);
    document.getElementById("sumSpeed").textContent = fmtBytes(totalSpeed) + "/s";
    document.getElementById("sumTotal").textContent = String((tasks || []).length);

    const list = document.getElementById("taskList");
    list.innerHTML = "";
    if (!tasks || !tasks.length) {
      const empty = document.createElement("div");
      empty.className = "empty";
      empty.textContent = online
        ? "No downloads yet. Paste any link, magnet:, or video URL above — or press the ⚡ button on any video page."
        : "FluxDL daemon is offline. Kestrel auto-starts it, or run fluxdl.exe start.";
      list.appendChild(empty);
      return;
    }

    tasks.forEach((t) => {
      const st = (t.status && t.status.state) || "queued";
      const isVideo = t.protocol === "video";
      const pct = st === "completed"
        ? 100
        : (t.total_bytes && t.total_bytes > 0)
          ? Math.min(100, Math.round((t.downloaded_bytes / t.total_bytes) * 100))
          : 0;

      const card = document.createElement("div");
      card.className = "task";

      const top = document.createElement("div");
      top.className = "t-top";
      const left = document.createElement("div");
      left.className = "t-left";
      const proto = document.createElement("span");
      proto.className = "proto " + (t.protocol || "http");
      proto.textContent = (t.protocol || "http").replace("_", " ");
      const name = document.createElement("div");
      name.className = "t-name";
      name.textContent = t.name || t.url;
      name.title = t.url;
      left.appendChild(proto);
      left.appendChild(name);

      const acts = document.createElement("div");
      acts.className = "t-actions";
      if (st === "downloading" || st === "resolving" || st === "queued") {
        const pb = document.createElement("button");
        pb.className = "btn";
        pb.textContent = "Pause";
        pb.onclick = () => send({ type: "dl_pause", id: t.id });
        acts.appendChild(pb);
      } else if (st === "paused" || st === "failed") {
        const rb = document.createElement("button");
        rb.className = "btn";
        rb.textContent = "Resume";
        rb.onclick = () => send({ type: "dl_resume", id: t.id });
        acts.appendChild(rb);
      }
      if (t.output_path) {
        const fb = document.createElement("button");
        fb.className = "btn";
        fb.textContent = "Show";
        fb.onclick = () => send({ type: "dl_open_folder", path: t.output_path });
        acts.appendChild(fb);
      }
      const del = document.createElement("button");
      del.className = "btn danger";
      del.textContent = "Remove";
      del.onclick = () => send({ type: "dl_remove", id: t.id });
      acts.appendChild(del);

      top.appendChild(left);
      top.appendChild(acts);

      const barBg = document.createElement("div");
      barBg.className = "bar-bg";
      const barFill = document.createElement("div");
      barFill.className = "bar-fill" + (st === "completed" ? " done" : st === "failed" ? " failed" : "");
      barFill.style.width = pct + "%";
      barBg.appendChild(barFill);

      const meta = document.createElement("div");
      meta.className = "t-meta";
      const mLeft = document.createElement("span");
      const sizePart = isVideo && t.total_bytes === 100
        ? pct + "%"
        : (fmtBytes(t.downloaded_bytes) + (t.total_bytes ? " / " + fmtBytes(t.total_bytes) : "") + " (" + pct + "%)");
      mLeft.textContent = st.toUpperCase() + " · " + sizePart
        + (t.peers_or_connections > 0 ? " · " + t.peers_or_connections + " conn" : "");
      if (st === "failed" && t.status.error) {
        mLeft.textContent = "FAILED · " + t.status.error;
        mLeft.className = "err-txt";
      }
      const mRight = document.createElement("span");
      const spd = (t.download_speed_bps && t.download_speed_bps > 0) ? fmtBytes(t.download_speed_bps) + "/s" : "";
      const eta = fmtEta(t.eta_seconds);
      mRight.textContent = [spd, eta].filter(Boolean).join(" · ");

      meta.appendChild(mLeft);
      meta.appendChild(mRight);

      card.appendChild(top);
      card.appendChild(barBg);
      card.appendChild(meta);
      list.appendChild(card);
    });
  }

  window.fluxdlPage = {
    render(data) {
      if ("downloadsOnline" in data) {
        renderTasks(data.downloads || [], !!data.downloadsOnline);
      }
    }
  };
</script>
</body>
</html>"##;

pub const CHECK_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>Privacy &amp; Leak Check</title>
<style>
  :root { --bg:#08090e; --card:#141720; --border:rgba(255,255,255,0.10); --text:#f3f4f6; --muted:#9ca3af; --ok:#22c55e; --warn:#f59e0b; --err:#ef4444; --accent:#fb542b; }
  * { box-sizing:border-box; margin:0; padding:0; }
  body { font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Inter,sans-serif; background:var(--bg); color:var(--text); padding:28px 20px; }
  .wrap { max-width:820px; margin:0 auto; display:flex; flex-direction:column; gap:14px; }
  h1 { font-size:26px; letter-spacing:-0.02em; }
  .sub { color:var(--muted); font-size:13px; }
  .card { background:var(--card); border:1px solid var(--border); border-radius:14px; overflow:hidden; }
  .row { display:flex; align-items:center; justify-content:space-between; gap:14px; padding:13px 16px; border-bottom:1px solid var(--border); flex-wrap:wrap; }
  .row:last-child { border-bottom:none; }
  .lbl { font-size:13.5px; font-weight:600; }
  .val { font-size:12.5px; color:var(--muted); text-align:right; max-width:460px; word-break:break-word; }
  .pill { padding:3px 10px; border-radius:999px; font-size:11px; font-weight:700; }
  .pill.ok { background:rgba(34,197,94,0.16); color:#86efac; }
  .pill.warn { background:rgba(245,158,11,0.18); color:#fde68a; }
  .pill.err { background:rgba(239,68,68,0.18); color:#fca5a5; }
  button { padding:8px 14px; border-radius:9px; border:1px solid var(--border); background:rgba(255,255,255,0.05); color:var(--text); cursor:pointer; font-size:12.5px; }
  button:hover { border-color:var(--accent); color:#fdba74; }
  .btns { display:flex; gap:8px; flex-wrap:wrap; }
</style>
</head>
<body>
  <div class="wrap">
    <div>
      <h1>Privacy &amp; Leak Self-Test</h1>
      <p class="sub">Local audit of Kestrel Shields, Aegis routing, DoH, privacy headers, and browser WebRTC surface.</p>
    </div>
    <div class="card">
      <div class="row"><div class="lbl">Shields Adblock Engine</div><span class="pill ok" id="ckRules">—</span></div>
      <div class="row"><div class="lbl">Routing Mode &amp; Kill-Switch</div><span class="pill ok" id="ckRoute">—</span></div>
      <div class="row"><div class="lbl">Encrypted DNS (DoH)</div><div class="val" id="ckDoh">—</div></div>
      <div class="row"><div class="lbl">HTTPS-First &amp; Tracker Stripping</div><span class="pill ok" id="ckHttps">—</span></div>
      <div class="row"><div class="lbl">Anti-Fingerprinting Farbling</div><span class="pill ok" id="ckFp">—</span></div>
      <div class="row"><div class="lbl">Global Privacy Control (Sec-GPC: 1)</div><div class="val" id="ckGpc">—</div></div>
      <div class="row"><div class="lbl">Live Loopback Proxy</div><div class="val" id="ckProxy">—</div></div>
      <div class="row"><div class="lbl">WebRTC Local Candidate Check</div><span class="pill warn" id="ckWebrtc">Click Run WebRTC Probe</span></div>
    </div>
    <div class="btns">
      <button id="webrtcBtn">Run WebRTC Probe</button>
      <button id="extDns">dnsleaktest.com</button>
      <button id="extBl">browserleaks.com/webrtc</button>
      <button id="extTor">check.torproject.org</button>
      <button id="openNet">Open Tor / VPN Hub</button>
    </div>
  </div>
<script>
  const send = (msg) => window.ipc && window.ipc.postMessage && window.ipc.postMessage(JSON.stringify(msg));
  document.getElementById("extDns").onclick = () => send({ type: "page_navigate", url: "https://dnsleaktest.com" });
  document.getElementById("extBl").onclick = () => send({ type: "page_navigate", url: "https://browserleaks.com/webrtc" });
  document.getElementById("extTor").onclick = () => send({ type: "page_navigate", url: "https://check.torproject.org" });
  document.getElementById("openNet").onclick = () => send({ type: "page_navigate", url: "fluxdl://network" });
  document.getElementById("webrtcBtn").onclick = async () => {
    const el = document.getElementById("ckWebrtc");
    el.textContent = "Probing...";
    try {
      const pc = new RTCPeerConnection({ iceServers: [] });
      pc.createDataChannel("kestrel");
      const found = new Set();
      pc.onicecandidate = (e) => {
        if (!e || !e.candidate) {
          pc.close();
          if (found.size === 0) { el.className = "pill ok"; el.textContent = "No local IPs exposed"; }
          else { el.className = "pill warn"; el.textContent = "Candidates: " + Array.from(found).join(", "); }
          return;
        }
        const m = e.candidate.candidate.match(/(\d+\.\d+\.\d+\.\d+)/);
        if (m) found.add(m[1]);
      };
      const offer = await pc.createOffer();
      await pc.setLocalDescription(offer);
      setTimeout(() => {
        pc.close();
        if (found.size === 0) { el.className = "pill ok"; el.textContent = "No local IPs exposed"; }
        else { el.className = "pill warn"; el.textContent = "Candidates: " + Array.from(found).join(", "); }
      }, 1500);
    } catch (err) {
      el.className = "pill ok";
      el.textContent = "WebRTC blocked / unavailable";
    }
  };
  window.fluxdlPage = {
    render(data) {
      const s = data.settings || {};
      const n = data.network || {};
      const rEl = document.getElementById("ckRules");
      rEl.className = "pill " + (data.globalEnabled ? "ok" : "err");
      rEl.textContent = (data.globalEnabled ? "ON · " : "OFF · ") + (data.ruleCount || 0).toLocaleString() + " rules";
      const rt = document.getElementById("ckRoute");
      const mode = (n.mode || "direct").toUpperCase();
      rt.className = "pill " + (data.killSwitchTripped ? "err" : "ok");
      rt.textContent = mode + " · Kill-Switch " + (n.kill_switch !== false ? "ON" : "OFF") + (data.killSwitchTripped ? " (BLOCKING)" : "");
      document.getElementById("ckDoh").textContent = (n.dns_provider || "cloudflare") + (n.custom_doh_url ? " · " + n.custom_doh_url : "");
      document.getElementById("ckHttps").textContent = (s.https_upgrade !== false ? "HTTPS ON" : "HTTPS OFF") + " · " + (s.strip_trackers !== false ? "Strip ON" : "Strip OFF");
      document.getElementById("ckHttps").className = "pill " + (s.https_upgrade !== false ? "ok" : "warn");
      document.getElementById("ckFp").textContent = s.fingerprint_farbling !== false ? "Active (Canvas/Audio/WebGL)" : "Disabled";
      document.getElementById("ckFp").className = "pill " + (s.fingerprint_farbling !== false ? "ok" : "warn");
      document.getElementById("ckGpc").textContent = (s.send_privacy_headers !== false ? "Proxy header ON" : "OFF") + " · navigator.globalPrivacyControl=" + String(!!navigator.globalPrivacyControl);
      document.getElementById("ckProxy").textContent = data.proxyAddr ? "http://" + data.proxyAddr : "Not running";
    }
  };
</script>
</body>
</html>"##;

pub const ABOUT_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>About Kestrel</title>
<style>
  :root { --bg:#08090e; --card:#141720; --border:rgba(255,255,255,0.10); --text:#f3f4f6; --muted:#9ca3af; --accent:#fb542b; }
  * { box-sizing:border-box; margin:0; padding:0; }
  body { font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Inter,sans-serif; background:var(--bg); color:var(--text); padding:32px 20px; }
  .wrap { max-width:760px; margin:0 auto; display:flex; flex-direction:column; gap:14px; }
  h1 { font-size:28px; }
  .sub { color:var(--muted); font-size:13.5px; line-height:1.5; }
  .card { background:var(--card); border:1px solid var(--border); border-radius:14px; padding:18px; display:flex; flex-direction:column; gap:10px; }
  .item { font-size:13px; color:#d1d5db; line-height:1.55; }
  .item strong { color:#fff; }
  button { padding:8px 14px; border-radius:9px; border:1px solid var(--border); background:var(--accent); color:#fff; font-weight:600; cursor:pointer; align-self:flex-start; }
</style>
</head>
<body>
  <div class="wrap">
    <div>
      <h1>Kestrel &times; Aegis <span id="verLabel">v0.6.3</span></h1>
      <p class="sub">Lightweight Rust privacy browser with Brave-grade adblock, fail-closed Tor/WireGuard routing, tab groups, bookmark folders, and FluxDL turbo downloads.</p>
    </div>
    <div class="card" id="updateCard" style="display:none;border-color:rgba(251,84,43,0.5);">
      <div class="item">A new version <strong id="updateTag"></strong> is available. Click Update now to download, verify, and restart automatically.</div>
      <button id="applyUpdBtn">Update now</button>
    </div>
    <div class="card">
      <div class="item"><strong>Core Stack:</strong> Rust (Edition 2024), <code>tao</code>, <code>wry</code> (WebView2), <code>tokio</code>, <code>reqwest</code>, <code>axum</code></div>
      <div class="item"><strong>Ad &amp; Tracker Blocking:</strong> Brave <code>adblock-rust</code> with EasyList, EasyPrivacy, and Peter Lowe's Ad/Tracker List</div>
      <div class="item"><strong>Download Engine:</strong> FluxDL (up to 32x segmented HTTP, FTP, <code>yt-dlp</code> + <code>aria2c</code> + <code>ffmpeg</code>, optional <code>librqbit</code> BitTorrent)</div>
      <div class="item"><strong>Portable Mode:</strong> Place an empty <code>portable.flag</code> file beside <code>fluxdl-browser.exe</code> to store profile/data in <code>./data/</code> next to the executable.</div>
      <div class="item"><strong>License:</strong> Dual-licensed under MIT OR Apache-2.0.</div>
      <div style="display:flex;gap:8px;flex-wrap:wrap;">
        <button id="updBtn">Check for updates</button>
        <button id="applyUpdBtn2" style="display:none;background:rgba(255,255,255,0.08);">Update now</button>
      </div>
    </div>
  </div>
<script>
  const send = (msg) => window.ipc && window.ipc.postMessage && window.ipc.postMessage(JSON.stringify(msg));
  const doUpdate = () => send({ type: "apply_update" });
  document.getElementById("updBtn").onclick = () => send({ type: "check_updates" });
  document.getElementById("applyUpdBtn").onclick = doUpdate;
  document.getElementById("applyUpdBtn2").onclick = doUpdate;
  window.fluxdlPage = {
    render(data) {
      if (!data) return;
      if (data.version) document.getElementById("verLabel").textContent = "v" + data.version;
      const avail = data.updateAvailable;
      document.getElementById("updateCard").style.display = avail ? "flex" : "none";
      document.getElementById("applyUpdBtn2").style.display = avail ? "inline-block" : "none";
      if (avail) document.getElementById("updateTag").textContent = avail;
    }
  };
</script>
</body>
</html>"##;

pub const EXTENSIONS_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>Extensions</title>
<style>
  :root { --bg:#08090e; --card:#141720; --border:rgba(255,255,255,0.10); --text:#f3f4f6; --muted:#9ca3af; --accent:#fb542b; --ok:#22c55e; --err:#ef4444; }
  * { box-sizing:border-box; margin:0; padding:0; }
  body { font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Inter,sans-serif; background:var(--bg); color:var(--text); padding:28px 20px 60px; min-height:100vh; }
  .wrap { max-width:860px; margin:0 auto; display:flex; flex-direction:column; gap:16px; }
  .head { display:flex; justify-content:space-between; align-items:center; gap:12px; flex-wrap:wrap; }
  h1 { font-size:26px; letter-spacing:-0.02em; }
  .sub { font-size:13px; color:var(--muted); margin-top:3px; line-height:1.45; }
  .card { background:var(--card); border:1px solid var(--border); border-radius:14px; padding:16px; display:flex; flex-direction:column; gap:12px; }
  .row { display:flex; gap:8px; flex-wrap:wrap; align-items:center; }
  input[type="text"] { flex:1; min-width:240px; padding:10px 12px; border-radius:10px; border:1px solid var(--border); background:#0c0e14; color:var(--text); font-size:13px; outline:none; }
  input[type="text"]:focus { border-color:rgba(251,84,43,0.65); }
  button.btn { padding:8px 13px; border-radius:9px; border:1px solid var(--border); background:rgba(255,255,255,0.05); color:var(--text); cursor:pointer; font-size:12.5px; font-weight:500; }
  button.btn:hover { border-color:rgba(255,255,255,0.28); }
  button.btn.primary { background:var(--accent); border-color:var(--accent); color:#fff; font-weight:600; padding:10px 16px; }
  button.btn.danger { border-color:rgba(239,68,68,0.45); color:#fca5a5; }
  .note { padding:11px 13px; border-radius:10px; background:rgba(56,189,248,0.10); border:1px solid rgba(56,189,248,0.28); color:#bae6fd; font-size:12px; line-height:1.5; }
  .list { display:flex; flex-direction:column; gap:10px; }
  .ext { background:var(--card); border:1px solid var(--border); border-radius:14px; padding:14px 16px; display:flex; justify-content:space-between; align-items:center; gap:12px; flex-wrap:wrap; }
  .meta { min-width:0; flex:1; }
  .name { font-size:14.5px; font-weight:700; display:flex; align-items:center; gap:8px; }
  .pill { font-size:10px; font-weight:700; padding:2px 7px; border-radius:999px; background:rgba(34,197,94,0.16); color:#86efac; text-transform:uppercase; }
  .pill.off { background:rgba(255,255,255,0.08); color:var(--muted); }
  .id { font-size:11px; color:var(--muted); margin-top:3px; font-family:ui-monospace,Consolas,monospace; word-break:break-all; }
  .empty { background:var(--card); border:1px dashed var(--border); border-radius:14px; padding:30px 18px; text-align:center; color:var(--muted); font-size:13px; line-height:1.55; }
</style>
</head>
<body>
  <div class="wrap">
    <div class="head">
      <div>
        <h1>Chrome &amp; Edge Extensions</h1>
        <div class="sub">Native Chromium MV3/MV2 extension support powered by WebView2.</div>
      </div>
      <div class="row">
        <button class="btn" id="openDirBtn">Open Folder</button>
        <button class="btn" id="refreshBtn">Refresh</button>
      </div>
    </div>

    <div class="card">
      <div style="font-size:13.5px;font-weight:600">Load Extension (Folder, .crx3, or .zip)</div>
      <form class="row" id="loadForm">
        <input type="text" id="extPathInput" placeholder="Paste folder path, or .crx / .crx3 / .zip file path (e.g. C:\Downloads\uBlock.crx)" />
        <button type="submit" class="btn primary">Install Extension</button>
      </form>
      <div id="extDropZone" style="border:1.5px dashed var(--border);border-radius:10px;padding:14px;text-align:center;font-size:12.5px;color:var(--muted);cursor:pointer;transition:border-color 140ms ease,background 140ms ease">
        Drag &amp; drop a <strong>.crx</strong>, <strong>.crx3</strong>, or <strong>.zip</strong> extension file here — or click to browse
        <input type="file" id="extFileInput" accept=".crx,.crx3,.zip" style="display:none" />
      </div>
      <div class="row">
        <button class="btn" id="cwsBtn">Browse Chrome Web Store</button>
        <button class="btn" id="edgeBtn">Browse Edge Add-ons</button>
      </div>
      <div class="note">
        <strong>How Google Chrome extensions work in Kestrel:</strong> WebView2 runs real Chromium MV3/MV2 extensions, but Google does not expose Chrome Web Store's proprietary one-click installer popup to third-party WebView2 browsers. Drop a <code>.crx</code>/<code>.crx3</code>/<code>.zip</code> archive above, paste an unpacked folder path (with <code>manifest.json</code>), or copy folders into your Kestrel <code>extensions/</code> folder to auto-load on every startup.
      </div>
    </div>

    <div class="list" id="extList"></div>
  </div>
<script>
  const send = (msg) => window.ipc && window.ipc.postMessage && window.ipc.postMessage(JSON.stringify(msg));
  document.getElementById("loadForm").addEventListener("submit", (e) => {
    e.preventDefault();
    const p = document.getElementById("extPathInput").value.trim().replace(/^"(.*)"$/, "$1");
    if (!p) return;
    send({ type: "ext_install_path", path: p });
    document.getElementById("extPathInput").value = "";
  });
  const dropZone = document.getElementById("extDropZone");
  const fileInput = document.getElementById("extFileInput");
  function handleExtFile(file) {
    if (!file) return;
    if (file.size > 50 * 1024 * 1024) {
      dropZone.textContent = "Archive exceeds 50 MB limit.";
      return;
    }
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === "string") {
        send({ type: "ext_install_archive", filename: file.name || "extension.zip", data_url: reader.result });
      }
    };
    reader.readAsDataURL(file);
  }
  dropZone.onclick = () => fileInput.click();
  fileInput.onchange = () => { handleExtFile(fileInput.files && fileInput.files[0]); fileInput.value = ""; };
  dropZone.addEventListener("dragover", (e) => {
    e.preventDefault();
    dropZone.style.borderColor = "#fb542b";
    dropZone.style.background = "rgba(251,84,43,0.08)";
  });
  dropZone.addEventListener("dragleave", () => {
    dropZone.style.borderColor = "var(--border)";
    dropZone.style.background = "transparent";
  });
  dropZone.addEventListener("drop", (e) => {
    e.preventDefault();
    dropZone.style.borderColor = "var(--border)";
    dropZone.style.background = "transparent";
    const file = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
    handleExtFile(file);
  });
  document.getElementById("openDirBtn").onclick = () => send({ type: "ext_open_folder" });
  document.getElementById("refreshBtn").onclick = () => send({ type: "ext_refresh" });
  document.getElementById("cwsBtn").onclick = () => send({ type: "page_navigate", url: "https://chromewebstore.google.com/" });
  document.getElementById("edgeBtn").onclick = () => send({ type: "page_navigate", url: "https://microsoftedge.microsoft.com/addons" });

  window.fluxdlPage = {
    render(data) {
      const list = document.getElementById("extList");
      list.innerHTML = "";
      const items = data.extensions || [];
      if (!items.length) {
        const empty = document.createElement("div");
        empty.className = "empty";
        empty.textContent = data.extensionsDir
          ? "No extensions installed yet. Paste an unpacked Chrome extension folder path above, or copy folders into:\n" + data.extensionsDir
          : "No extensions installed yet.";
        empty.style.whiteSpace = "pre-line";
        list.appendChild(empty);
        return;
      }
      items.forEach((ext) => {
        const card = document.createElement("div");
        card.className = "ext";
        const meta = document.createElement("div");
        meta.className = "meta";
        const nm = document.createElement("div");
        nm.className = "name";
        const t = document.createElement("span");
        t.textContent = ext.name || ext.id;
        const badge = document.createElement("span");
        badge.className = "pill" + (ext.enabled ? "" : " off");
        badge.textContent = ext.enabled ? "Enabled" : "Disabled";
        nm.appendChild(t);
        nm.appendChild(badge);
        const idEl = document.createElement("div");
        idEl.className = "id";
        idEl.textContent = "ID: " + ext.id;
        meta.appendChild(nm);
        meta.appendChild(idEl);

        const acts = document.createElement("div");
        acts.className = "row";
        const tog = document.createElement("button");
        tog.type = "button";
        tog.className = "btn";
        tog.textContent = ext.enabled ? "Disable" : "Enable";
        tog.onclick = () => send({ type: "ext_toggle", id: ext.id, enabled: !ext.enabled });
        const rem = document.createElement("button");
        rem.type = "button";
        rem.className = "btn danger";
        rem.textContent = "Remove";
        rem.onclick = () => {
          if (confirm("Remove extension \"" + (ext.name || ext.id) + "\"?")) {
            send({ type: "ext_remove", id: ext.id });
          }
        };
        acts.appendChild(tog);
        acts.appendChild(rem);
        card.appendChild(meta);
        card.appendChild(acts);
        list.appendChild(card);
      });
    }
  };
</script>
</body>
</html>"##;
