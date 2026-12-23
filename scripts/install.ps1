<#
.SYNOPSIS
  Transparent installer for Kestrel x Aegis Browser (Windows x64).
.DESCRIPTION
  Downloads the latest Windows release archive from GitHub Releases,
  verifies its SHA-256 checksum, extracts to %LOCALAPPDATA%\Programs\Kestrel,
  and creates Desktop + Start Menu shortcuts.
  Pass -Portable to enable portable mode (stores data in ./data beside the exe).
  Pass -Repo "owner/repo" to install from a fork.
.EXAMPLE
  irm https://raw.githubusercontent.com/gowthamsrivarma0707-commits/kestrel-browser/main/scripts/install.ps1 | iex
#>
param(
  [string]$Repo = $(if ($env:KESTREL_REPO) { $env:KESTREL_REPO } else { "gowthamsrivarma0707-commits/kestrel-browser" }),
  [string]$InstallDir = $(if ($env:KESTREL_INSTALL_DIR) { $env:KESTREL_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "Programs\Kestrel" }),
  [switch]$Portable,
  [switch]$NoShortcut,
  [switch]$FromSource
)

$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

Write-Host ""
Write-Host "  Kestrel x Aegis Browser Installer (Windows)" -ForegroundColor Cyan
Write-Host "  Repo: https://github.com/$Repo" -ForegroundColor DarkGray
Write-Host "  Dest: $InstallDir" -ForegroundColor DarkGray
Write-Host ""

if ($FromSource) {
  if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "Rust/Cargo is not installed. Install from https://rustup.rs first."
  }
  $tmpSrc = Join-Path $env:TEMP ("kestrel-src-" + [guid]::NewGuid().ToString("N"))
  Write-Host "[1/3] Cloning https://github.com/$Repo.git ..."
  git clone --depth 1 "https://github.com/$Repo.git" $tmpSrc
  Write-Host "[2/3] Building release binaries (this may take a few minutes)..."
  Push-Location $tmpSrc
  cargo build --release -p fluxdl-browser --features gui
  if ($LASTEXITCODE -ne 0) { Pop-Location; throw "Browser build failed." }
  cargo build --release -p fluxdl-daemon --features torrent
  if ($LASTEXITCODE -ne 0) { Pop-Location; throw "Daemon build failed." }
  Pop-Location

  New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
  Copy-Item (Join-Path $tmpSrc "target\release\fluxdl-browser.exe") $InstallDir -Force
  Copy-Item (Join-Path $tmpSrc "target\release\fluxdl.exe") $InstallDir -Force
  $dll = Join-Path $tmpSrc "target\release\WebView2Loader.dll"
  if (Test-Path $dll) { Copy-Item $dll $InstallDir -Force }
  if (Test-Path (Join-Path $tmpSrc "extension")) {
    Copy-Item -Recurse -Force (Join-Path $tmpSrc "extension") (Join-Path $InstallDir "extension")
  }
  Remove-Item -Recurse -Force $tmpSrc -ErrorAction SilentlyContinue
} else {
  $apiUrl = "https://api.github.com/repos/$Repo/releases/latest"
  Write-Host "[1/4] Fetching latest release metadata from GitHub..."
  $release = Invoke-RestMethod -Uri $apiUrl -Headers @{ "User-Agent" = "Kestrel-Installer/1.0" }
  $asset = $release.assets | Where-Object { $_.name -match "windows-x64\.zip$" } | Select-Object -First 1
  if (-not $asset) {
    throw "No windows-x64.zip asset found on release $($release.tag_name). You can build from source with -FromSource."
  }
  $shaAsset = $release.assets | Where-Object { $_.name -eq ($asset.name + ".sha256") } | Select-Object -First 1

  $tmpDir = Join-Path $env:TEMP ("kestrel-dl-" + [guid]::NewGuid().ToString("N"))
  New-Item -ItemType Directory -Force -Path $tmpDir | Out-Null
  $zipPath = Join-Path $tmpDir $asset.name

  Write-Host "[2/4] Downloading $($asset.name) ($($release.tag_name))..."
  Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $zipPath -UseBasicParsing

  if ($shaAsset) {
    Write-Host "[3/4] Verifying SHA-256 checksum..."
    $shaPath = Join-Path $tmpDir $shaAsset.name
    Invoke-WebRequest -Uri $shaAsset.browser_download_url -OutFile $shaPath -UseBasicParsing
    $expected = ((Get-Content $shaPath -Raw).Trim() -split '\s+')[0].ToLower()
    $actual = (Get-FileHash -Path $zipPath -Algorithm SHA256).Hash.ToLower()
    if ($expected -ne $actual) {
      Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
      throw "SHA-256 mismatch! Expected $expected, got $actual"
    }
    Write-Host "      SHA-256 OK: $actual" -ForegroundColor Green
  } else {
    Write-Host "[3/4] No .sha256 file found on release (skipping checksum verification)." -ForegroundColor Yellow
  }

  Write-Host "[4/4] Extracting to $InstallDir ..."
  Get-Process fluxdl-browser, fluxdl -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
  New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
  Expand-Archive -Path $zipPath -DestinationPath $InstallDir -Force
  Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
}

if ($Portable) {
  New-Item -ItemType File -Force -Path (Join-Path $InstallDir "portable.flag") | Out-Null
  Write-Host "      Portable mode enabled (portable.flag created)." -ForegroundColor Cyan
}

$exePath = Join-Path $InstallDir "fluxdl-browser.exe"
if (-not (Test-Path $exePath)) {
  throw "Expected binary not found at $exePath"
}

# Strip Mark-of-the-Web (Zone.Identifier) from extracted files when present.
Get-ChildItem -Path $InstallDir -Recurse -File -ErrorAction SilentlyContinue | ForEach-Object {
  try { Unblock-File -Path $_.FullName -ErrorAction Stop } catch {}
}

# Report Authenticode / Smart App Control status with actionable guidance.
$sig = Get-AuthenticodeSignature -FilePath $exePath -ErrorAction SilentlyContinue
if ($sig -and $sig.Status -eq "Valid") {
  Write-Host "      Signature: Valid ($($sig.SignerCertificate.Subject))" -ForegroundColor Green
} else {
  $policy = Get-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Control\CI\Policy" -Name VerifiedAndReputablePolicyState -ErrorAction SilentlyContinue
  $state = if ($policy) { [int]$policy.VerifiedAndReputablePolicyState } else { -1 }
  $stateName = switch ($state) { 0 { "Off" } 1 { "Enforced" } 2 { "Evaluation" } default { "Not available" } }
  if ($state -eq 1) {
    Write-Host "      Windows Smart App Control is ENFORCED and this build is unsigned." -ForegroundColor Yellow
    Write-Host "      Windows will block it until it is signed by a trusted publisher or SAC is turned off:" -ForegroundColor Yellow
    Write-Host "      Settings > Privacy & security > App & browser control > Smart App Control > Off" -ForegroundColor DarkGray
  } else {
    Write-Host "      Signature: Unsigned (Smart App Control: $stateName)" -ForegroundColor DarkGray
  }
}

if (-not $NoShortcut) {
  $wsh = New-Object -ComObject WScript.Shell
  $desktopLnk = Join-Path ([Environment]::GetFolderPath("Desktop")) "Kestrel.lnk"
  $s1 = $wsh.CreateShortcut($desktopLnk)
  $s1.TargetPath = $exePath
  $s1.WorkingDirectory = $InstallDir
  $s1.IconLocation = "$exePath,0"
  $s1.Description = "Kestrel x Aegis Privacy Browser"
  $s1.Save()

  $startMenuDir = Join-Path ([Environment]::GetFolderPath("Programs")) "Kestrel"
  New-Item -ItemType Directory -Force -Path $startMenuDir | Out-Null
  $startLnk = Join-Path $startMenuDir "Kestrel.lnk"
  $s2 = $wsh.CreateShortcut($startLnk)
  $s2.TargetPath = $exePath
  $s2.WorkingDirectory = $InstallDir
  $s2.IconLocation = "$exePath,0"
  $s2.Description = "Kestrel x Aegis Privacy Browser"
  $s2.Save()
  Write-Host "      Shortcuts created (Desktop + Start Menu)." -ForegroundColor Green
}

Write-Host ""
Write-Host "  Kestrel installed successfully!" -ForegroundColor Green
Write-Host "  Run: `"$exePath`"" -ForegroundColor White
Write-Host "  Optional fast video tools: winget install yt-dlp.yt-dlp && winget install aria2.aria2" -ForegroundColor DarkGray
Write-Host ""
