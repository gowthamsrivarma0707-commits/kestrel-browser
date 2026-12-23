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
    color: var(--text); padding: 28px 16px;
    background:
      radial-gradient(circle at 20% 16%, rgba(249,115,22,0.18), transparent 36%),
      radial-gradient(circle at 80% 78%, rgba(56,189,248,0.13), transparent 42%),
      linear-gradient(180deg, #0b0b12 0%, var(--bg) 100%);
  }
  body::before {
    content: ""; position: fixed; inset: 0; pointer-events: none;
    background-image: radial-gradient(rgba(255,255,255,0.055) 1px, transparent 1px);
    background-size: 26px 26px;
    mask-image: radial-gradient(circle at center, black 35%, transparent 82%);
  }
  .wrap { position: relative; width: min(760px, 94vw); text-align: center; }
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
  <div class="wrap">
    <div class="eyebrow" id="shieldBadge">&#128737; Shields Active &middot; Network Blocking &middot; HTTPS-First</div>
    <h1>Kestrel</h1>
    <p class="sub">Private, fast Rust browser with EasyList network adblocking, farbling &amp; built-in BitTorrent / turbo video downloads.</p>
    <form class="search" id="f">
      <input id="q" placeholder="Search privately or paste URL / magnet: link..." autofocus autocomplete="off" />
      <button type="submit">Go</button>
    </form>
    <div class="stats">
      <div class="stat"><div class="num" style="color:#fb542b" id="statBlocked">0</div><div class="lbl">Ads &amp; Trackers Blocked</div></div>
      <div class="stat"><div class="num" style="color:#22c55e" id="statRules">0</div><div class="lbl">Active Filter Rules</div></div>
      <div class="stat"><div class="num" style="color:#38bdf8" id="statStripped">0</div><div class="lbl">Trackers Stripped &middot; <span id="statUpgraded">0</span> HTTPS</div></div>
    </div>
    <div class="grid-title"><span>Quick Links</span><a id="manageBookmarks">Manage bookmarks</a></div>
    <div class="shortcuts" id="shortcuts"></div>
    <div class="links">
      <button id="openHistory">History</button>
      <button id="openBookmarks">Bookmarks</button>
      <button id="openNetwork">Tor / VPN</button>
      <button id="openSettings">Settings</button>
      <button id="openLogin">Account</button>
      <button id="openDownloads">FluxDL Downloads</button>
    </div>
  </div>
<script>
  const send = (msg) => window.ipc && window.ipc.postMessage && window.ipc.postMessage(JSON.stringify(msg));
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
  document.getElementById("openSettings").onclick = () => send({ type: "page_navigate", url: "fluxdl://settings" });
  document.getElementById("openLogin").onclick = () => send({ type: "page_navigate", url: "fluxdl://login" });
  document.getElementById("openDownloads").onclick = () => send({ type: "page_open_downloads" });

  window.fluxdlPage = {
    render(data) {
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
  .wrap { max-width: 820px; margin: 0 auto; }
  h1 { font-size: 26px; margin-bottom: 6px; }
  .sub { color: var(--muted); font-size: 13px; margin-bottom: 20px; }
  form { display: flex; gap: 8px; margin-bottom: 20px; flex-wrap: wrap; }
  input { flex: 1; min-width: 200px; padding: 10px 12px; border-radius: 10px; border: 1px solid var(--border); background: var(--card); color: var(--text); outline: none; }
  button { padding: 10px 16px; border-radius: 10px; border: 1px solid var(--border); background: var(--accent); color: #fff; font-weight: 600; cursor: pointer; }
  button.ghost { background: transparent; color: var(--muted); font-weight: 500; padding: 6px 10px; }
  button.ghost:hover { color: #fca5a5; border-color: rgba(248,113,113,0.45); }
  .list { display: flex; flex-direction: column; gap: 8px; }
  .row { display: flex; align-items: center; gap: 12px; padding: 12px 14px; border-radius: 12px; background: var(--card); border: 1px solid var(--border); }
  .meta { flex: 1; min-width: 0; cursor: pointer; }
  .title { font-size: 14px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .url { font-size: 12px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; margin-top: 2px; }
  .empty { color: var(--muted); font-size: 14px; padding: 24px; text-align: center; background: var(--card); border-radius: 12px; border: 1px dashed var(--border); }
</style>
</head>
<body>
  <div class="wrap">
    <h1>Bookmarks</h1>
    <p class="sub">Saved locally in your FluxDL browser profile.</p>
    <form id="addForm">
      <input id="titleInput" placeholder="Title (optional)" />
      <input id="urlInput" placeholder="https://example.com" required />
      <button type="submit">Add Bookmark</button>
    </form>
    <div class="list" id="list"></div>
  </div>
<script>
  const send = (msg) => window.ipc && window.ipc.postMessage && window.ipc.postMessage(JSON.stringify(msg));
  document.getElementById("addForm").addEventListener("submit", (e) => {
    e.preventDefault();
    const url = document.getElementById("urlInput").value.trim();
    const title = document.getElementById("titleInput").value.trim();
    if (!url) return;
    send({ type: "add_bookmark", url, title });
    document.getElementById("urlInput").value = "";
    document.getElementById("titleInput").value = "";
  });
  window.fluxdlPage = {
    render(data) {
      const list = document.getElementById("list");
      list.innerHTML = "";
      const items = data.bookmarks || [];
      if (!items.length) {
        const empty = document.createElement("div");
        empty.className = "empty";
        empty.textContent = "No bookmarks yet. Click the star in the address bar or add one above.";
        list.appendChild(empty);
        return;
      }
      items.forEach((b) => {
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
        const del = document.createElement("button");
        del.type = "button";
        del.className = "ghost";
        del.textContent = "Delete";
        del.onclick = () => send({ type: "remove_bookmark", id: b.id });
        row.appendChild(meta);
        row.appendChild(del);
        list.appendChild(row);
      });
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
<title>Settings</title>
<style>
  :root { --bg: #09090d; --card: rgba(24,24,32,0.85); --border: rgba(255,255,255,0.10); --text: #fafafa; --muted: #a1a1aa; --accent: #f97316; }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, sans-serif; background: var(--bg); color: var(--text); padding: 32px 20px; }
  .wrap { max-width: 720px; margin: 0 auto; display: flex; flex-direction: column; gap: 16px; }
  h1 { font-size: 26px; }
  .card { padding: 18px; border-radius: 14px; background: var(--card); border: 1px solid var(--border); display: flex; flex-direction: column; gap: 14px; }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 16px; }
  .lbl { font-size: 14px; font-weight: 600; }
  .desc { font-size: 12px; color: var(--muted); margin-top: 2px; }
  select { padding: 8px 12px; border-radius: 9px; border: 1px solid var(--border); background: #111118; color: var(--text); }
  input[type="checkbox"] { width: 18px; height: 18px; accent-color: var(--accent); cursor: pointer; }
  button { padding: 8px 14px; border-radius: 9px; border: 1px solid var(--border); background: transparent; color: var(--text); cursor: pointer; }
  button:hover { border-color: rgba(249,115,22,0.5); color: #fdba74; }
  .status { font-size: 12px; color: #86efac; }
  .allowlist { font-size: 12px; color: var(--muted); }
</style>
</head>
<body>
  <div class="wrap">
    <h1>Settings</h1>
    <div class="card">
      <div class="row">
        <div>
          <div class="lbl">Default Search Engine</div>
          <div class="desc">Used when typing queries in the address bar.</div>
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
          <div class="lbl">FluxDL Shields (Global)</div>
          <div class="desc">Network-level ad/tracker blocking, HTTPS-first upgrade, and URL tracker stripping.</div>
        </div>
        <input type="checkbox" id="blockAdsGlobally" />
      </div>
      <div class="row">
        <div>
          <div class="lbl">Route Downloads to FluxDL Daemon</div>
          <div class="desc">Forward browser downloads automatically when fluxdl-daemon is running.</div>
        </div>
        <input type="checkbox" id="interceptDownloads" />
      </div>
      <div class="row" style="flex-direction:column; align-items:stretch; gap:6px;">
        <div>
          <div class="lbl">Google OAuth Client ID (Desktop App)</div>
          <div class="desc">Optional. Used for "Continue with Google" on <code>fluxdl://login</code> (OAuth 2.0 + PKCE).</div>
        </div>
        <input id="googleClientId" placeholder="123456-abc.apps.googleusercontent.com" style="padding:8px 12px;border-radius:9px;border:1px solid var(--border);background:#111118;color:var(--text);outline:none;" />
      </div>
    </div>
    <div class="card">
      <div class="row">
        <div>
          <div class="lbl">Adblock Filter Lists (Brave / EasyList)</div>
          <div class="desc" id="rulesCountText">Baseline rules loaded. Click Update to fetch EasyList, EasyPrivacy &amp; Peter Lowe.</div>
        </div>
        <button id="updateFiltersBtn">Update Lists</button>
      </div>
      <div class="row">
        <div>
          <div class="lbl">Shields Allowlist</div>
          <div class="desc allowlist" id="allowlistText">No sites allowlisted.</div>
        </div>
        <button id="resetAllowlistBtn">Reset Allowlist</button>
      </div>
      <div class="row">
        <div>
          <div class="lbl">Browsing History</div>
          <div class="desc">Remove all saved visited URLs from this profile.</div>
        </div>
        <button id="clearHistoryBtn">Clear History</button>
      </div>
      <div class="status" id="savedStatus"></div>
    </div>
    <div class="card">
      <div class="lbl">Keyboard Shortcuts</div>
      <div class="desc">
        Ctrl+T New tab &middot; Ctrl+Shift+N Private tab &middot; Ctrl+Shift+T Reopen tab &middot; Ctrl+W Close tab<br/>
        Ctrl+Tab Next tab &middot; Ctrl+L Address bar &middot; Ctrl+F Find &middot; Ctrl+R / F5 Reload<br/>
        Ctrl+D Bookmark &middot; Ctrl+H History &middot; Ctrl+B Bookmarks &middot; Ctrl+J Downloads
      </div>
    </div>
  </div>
<script>
  const send = (msg) => window.ipc && window.ipc.postMessage && window.ipc.postMessage(JSON.stringify(msg));
  function save() {
    send({
      type: "update_settings",
      search_engine: document.getElementById("searchEngine").value,
      block_ads_globally: document.getElementById("blockAdsGlobally").checked,
      intercept_downloads: document.getElementById("interceptDownloads").checked,
      google_client_id: document.getElementById("googleClientId").value.trim()
    });
    document.getElementById("savedStatus").textContent = "Saved.";
  }
  document.getElementById("searchEngine").addEventListener("change", save);
  document.getElementById("blockAdsGlobally").addEventListener("change", save);
  document.getElementById("interceptDownloads").addEventListener("change", save);
  document.getElementById("googleClientId").addEventListener("change", save);
  document.getElementById("updateFiltersBtn").addEventListener("click", () => {
    document.getElementById("savedStatus").textContent = "Downloading EasyList + EasyPrivacy + Peter Lowe...";
    send({ type: "update_filters" });
  });
  document.getElementById("resetAllowlistBtn").addEventListener("click", () => send({ type: "reset_allowlist" }));
  document.getElementById("clearHistoryBtn").addEventListener("click", () => send({ type: "clear_history" }));
  window.fluxdlPage = {
    render(data) {
      if (data.settings) {
        document.getElementById("searchEngine").value = data.settings.search_engine || "brave";
        document.getElementById("blockAdsGlobally").checked = data.settings.block_ads_globally !== false;
        document.getElementById("interceptDownloads").checked = data.settings.intercept_downloads !== false;
        document.getElementById("googleClientId").value = data.settings.google_client_id || "";
      }
      if (typeof data.ruleCount === "number") {
        document.getElementById("rulesCountText").textContent =
          data.ruleCount.toLocaleString() + " active rules loaded (EasyList / EasyPrivacy / Baseline).";
      }
      const hosts = data.disabledHosts || [];
      document.getElementById("allowlistText").textContent = hosts.length
        ? "Shields OFF for: " + hosts.join(", ")
        : "No sites allowlisted.";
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
