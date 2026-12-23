#!/usr/bin/env bash
# Transparent installer for Kestrel x Aegis Browser (Linux & macOS).
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/gowthamsrivarma0707-commits/kestrel-browser/main/scripts/install.sh | bash
# Options:
#   KESTREL_REPO=owner/repo   Install from a fork
#   KESTREL_FROM_SOURCE=1     Clone & compile locally with Cargo
#   KESTREL_INSTALL_DIR=...   Override installation directory

set -euo pipefail

REPO="${KESTREL_REPO:-gowthamsrivarma0707-commits/kestrel-browser}"
INSTALL_DIR="${KESTREL_INSTALL_DIR:-$HOME/.local/share/kestrel}"
BIN_DIR="${HOME}/.local/bin"
FROM_SOURCE="${KESTREL_FROM_SOURCE:-0}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Linux)  OS_TAG="linux" ;;
  Darwin) OS_TAG="macos" ;;
  *)
    echo "Unsupported OS: $OS. Use scripts/install.ps1 on Windows." >&2
    exit 1
    ;;
esac

case "$ARCH" in
  x86_64|amd64)  ARCH_TAG="x64" ;;
  arm64|aarch64) ARCH_TAG="arm64" ;;
  *)
    echo "Unsupported architecture: $ARCH" >&2
    exit 1
    ;;
esac

TARGET_MATCH="${OS_TAG}-${ARCH_TAG}"
echo ""
echo "  Kestrel x Aegis Browser Installer (${OS} ${ARCH})"
echo "  Repo: https://github.com/${REPO}"
echo "  Dest: ${INSTALL_DIR}"
echo ""

sha256_check() {
  local file="$1" expected="$2" actual=""
  if command -v sha256sum >/dev/null 2>&1; then
    actual="$(sha256sum "$file" | awk '{print tolower($1)}')"
  elif command -v shasum >/dev/null 2>&1; then
    actual="$(shasum -a 256 "$file" | awk '{print tolower($1)}')"
  else
    echo "Warning: neither sha256sum nor shasum found; skipping checksum verification." >&2
    return 0
  fi
  if [ "$actual" != "$expected" ]; then
    echo "ERROR: SHA-256 mismatch! Expected ${expected}, got ${actual}" >&2
    exit 1
  fi
  echo "      SHA-256 OK: ${actual}"
}

build_from_source() {
  if ! command -v cargo >/dev/null 2>&1; then
    echo "Rust/Cargo is not installed. Install via: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh" >&2
    exit 1
  fi
  if [ "$OS_TAG" = "linux" ]; then
    echo "Note: Linux GUI builds require GTK3 + WebKitGTK 4.1 headers:"
    echo "  Ubuntu/Debian: sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev build-essential pkg-config"
  fi
  local tmp
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  echo "[1/3] Cloning https://github.com/${REPO}.git ..."
  git clone --depth 1 "https://github.com/${REPO}.git" "$tmp/src"
  echo "[2/3] Building release binaries..."
  (cd "$tmp/src" && cargo build --release -p fluxdl-browser --features gui && cargo build --release -p fluxdl-daemon --features torrent)
  mkdir -p "$INSTALL_DIR" "$BIN_DIR"
  cp "$tmp/src/target/release/fluxdl-browser" "$INSTALL_DIR/"
  cp "$tmp/src/target/release/fluxdl" "$INSTALL_DIR/"
  if [ -d "$tmp/src/extension" ]; then
    rm -rf "$INSTALL_DIR/extension"
    cp -R "$tmp/src/extension" "$INSTALL_DIR/extension"
  fi
}

if [ "$FROM_SOURCE" = "1" ]; then
  build_from_source
else
  echo "[1/4] Fetching latest release metadata from GitHub..."
  API_URL="https://api.github.com/repos/${REPO}/releases/latest"
  JSON="$(curl -fsSL -H "User-Agent: Kestrel-Installer/1.0" "$API_URL")"
  ASSET_URL="$(printf '%s' "$JSON" | grep -Eo '"browser_download_url":[[:space:]]*"[^"]*'"${TARGET_MATCH}"'\.tar\.gz"' | head -n1 | sed 's/.*"\(https:[^"]*\)".*/\1/' || true)"
  if [ -z "$ASSET_URL" ]; then
    echo "No prebuilt ${TARGET_MATCH}.tar.gz asset found on the latest release."
    echo "Re-run with KESTREL_FROM_SOURCE=1 to compile locally from source." >&2
    exit 1
  fi
  ASSET_NAME="$(basename "$ASSET_URL")"
  SHA_URL="${ASSET_URL}.sha256"

  TMP_DIR="$(mktemp -d)"
  trap 'rm -rf "$TMP_DIR"' EXIT
  echo "[2/4] Downloading ${ASSET_NAME}..."
  curl -fsSL "$ASSET_URL" -o "${TMP_DIR}/${ASSET_NAME}"

  echo "[3/4] Checking SHA-256..."
  if curl -fsSL "$SHA_URL" -o "${TMP_DIR}/${ASSET_NAME}.sha256" 2>/dev/null; then
    EXPECTED="$(awk '{print tolower($1)}' "${TMP_DIR}/${ASSET_NAME}.sha256" | head -n1)"
    sha256_check "${TMP_DIR}/${ASSET_NAME}" "$EXPECTED"
  else
    echo "      No .sha256 file published for this asset; skipping check."
  fi

  echo "[4/4] Extracting to ${INSTALL_DIR}..."
  mkdir -p "$INSTALL_DIR" "$BIN_DIR"
  tar -xzf "${TMP_DIR}/${ASSET_NAME}" -C "$INSTALL_DIR" --strip-components=0
fi

chmod +x "$INSTALL_DIR/fluxdl-browser" "$INSTALL_DIR/fluxdl"
ln -sf "$INSTALL_DIR/fluxdl-browser" "$BIN_DIR/kestrel"
ln -sf "$INSTALL_DIR/fluxdl" "$BIN_DIR/fluxdl"

if [ "$OS_TAG" = "linux" ]; then
  DESKTOP_DIR="${HOME}/.local/share/applications"
  mkdir -p "$DESKTOP_DIR"
  cat > "${DESKTOP_DIR}/kestrel.desktop" <<EOF
[Desktop Entry]
Name=Kestrel Browser
Comment=Lightweight Rust privacy browser with Shields, Tor/WireGuard routing, and FluxDL
Exec=${INSTALL_DIR}/fluxdl-browser
Terminal=false
Type=Application
Categories=Network;WebBrowser;
EOF
fi

echo ""
echo "  Kestrel installed successfully!"
echo "  Launch: kestrel  (ensure ${BIN_DIR} is on your PATH)"
if [ "$OS_TAG" = "linux" ]; then
  echo "  Optional video tools: install yt-dlp, aria2, and ffmpeg via your package manager."
elif [ "$OS_TAG" = "macos" ]; then
  echo "  Optional video tools: brew install yt-dlp aria2 ffmpeg"
fi
echo ""
