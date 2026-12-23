<#
.SYNOPSIS
  Authenticode-sign Kestrel Windows binaries with SHA-256 and RFC3161 timestamping.
.DESCRIPTION
  Signs fluxdl-browser.exe and fluxdl.exe using a code-signing PFX certificate,
  then verifies the signatures with signtool /pa.
  - A Microsoft-trusted OV/EV code-signing certificate is required for Windows
    Smart App Control to trust the binaries; -SelfSigned is for local testing only
    and does NOT satisfy Smart App Control.
  - Use -PfxBase64 / -PfxPassword in CI from GitHub Actions secrets.
.EXAMPLE
  .\scripts\sign-windows.ps1 -PfxPath .\cert.pfx -PfxPassword "secret"
.EXAMPLE
  .\scripts\sign-windows.ps1 -SelfSigned
.EXAMPLE
  .\scripts\sign-windows.ps1 -PfxBase64 $env:WINDOWS_PFX_BASE64 -PfxPassword $env:WINDOWS_PFX_PASSWORD
#>
param(
  [string]$ExeDir = (Join-Path (Split-Path -Parent $PSScriptRoot) "target\release"),
  [string]$PfxPath = "",
  [string]$PfxPassword = "",
  [string]$PfxBase64 = "",
  [switch]$SelfSigned,
  [string]$TimestampUrl = "http://timestamp.digicert.com",
  [switch]$NoTimestamp,
  [string[]]$Targets = @("fluxdl-browser.exe", "fluxdl.exe")
)

$ErrorActionPreference = "Stop"

function Find-SignTool {
  $cmd = Get-Command signtool.exe -ErrorAction SilentlyContinue
  if ($cmd) { return $cmd.Source }
  $roots = @(
    "C:\Program Files (x86)\Windows Kits\10\bin",
    "C:\Program Files (x86)\Windows Kits\11\bin"
  )
  foreach ($root in $roots) {
    if (-not (Test-Path $root)) { continue }
    $candidates = Get-ChildItem -Path $root -Recurse -Filter "signtool.exe" -ErrorAction SilentlyContinue |
      Where-Object { $_.FullName -match "\\x64\\signtool\.exe$" } |
      Sort-Object FullName -Descending
    if ($candidates) { return $candidates[0].FullName }
  }
  throw "signtool.exe not found. Install the Windows SDK (https://developer.microsoft.com/en-us/windows/downloads/windows-sdk/)."
}

$tempPfx = ""
try {
  if ($SelfSigned) {
    if ($PfxPath -or $PfxBase64) {
      throw "Use either -SelfSigned or -PfxPath/-PfxBase64, not both."
    }
    $PfxPassword = "kestrel-local-dev-signing"
    $tempPfx = Join-Path $env:TEMP ("kestrel-selfsigned-" + [guid]::NewGuid().ToString("N") + ".pfx")
    $cert = New-SelfSignedCertificate `
      -Type CodeSigningCert `
      -Subject "CN=Kestrel Local Development" `
      -CertStoreLocation "Cert:\CurrentUser\My" `
      -NotAfter (Get-Date).AddYears(1)
    $secPass = ConvertTo-SecureString -String $PfxPassword -Force -AsPlainText
    Export-PfxCertificate -Cert $cert -FilePath $tempPfx -Password $secPass | Out-Null
    $PfxPath = $tempPfx
    Write-Host "  Created temporary self-signed dev certificate (NOT trusted by Smart App Control)." -ForegroundColor Yellow
  } elseif ($PfxBase64) {
    if ($PfxPath) { throw "Use either -PfxPath or -PfxBase64, not both." }
    $tempPfx = Join-Path $env:TEMP ("kestrel-sign-" + [guid]::NewGuid().ToString("N") + ".pfx")
    [IO.File]::WriteAllBytes($tempPfx, [Convert]::FromBase64String($PfxBase64))
    $PfxPath = $tempPfx
  }

  if (-not $PfxPath -or -not (Test-Path $PfxPath)) {
    throw "No code-signing certificate provided. Pass -PfxPath, -PfxBase64, or -SelfSigned."
  }
  if (-not $PfxPassword) {
    throw "Certificate password is required (-PfxPassword or `$env:WINDOWS_PFX_PASSWORD)."
  }

  $signtool = Find-SignTool
  Write-Host "  Using signtool: $signtool" -ForegroundColor DarkGray

  foreach ($name in $Targets) {
    $file = Join-Path $ExeDir $name
    if (-not (Test-Path $file)) {
      Write-Host "  Skipping missing $name" -ForegroundColor DarkGray
      continue
    }
    $args = @("sign", "/f", $PfxPath, "/p", $PfxPassword, "/fd", "SHA256")
    if (-not $NoTimestamp) {
      $args += @("/tr", $TimestampUrl, "/td", "SHA256")
    }
    $args += $file
    & $signtool @args
    if ($LASTEXITCODE -ne 0) { throw "Signing failed for $name (signtool exit $LASTEXITCODE)." }

    & $signtool verify /pa $file
    if ($LASTEXITCODE -ne 0) { throw "Signature verification failed for $name." }

    $sig = Get-AuthenticodeSignature -FilePath $file
    Write-Host "  Signed: $name -> $($sig.Status) ($($sig.SignerCertificate.Subject))" -ForegroundColor Green
  }

  Write-Host "  Done. Note: Smart App Control requires a Microsoft-trusted CA certificate plus publisher reputation." -ForegroundColor Cyan
} finally {
  if ($tempPfx -and (Test-Path $tempPfx)) {
    Remove-Item -Force $tempPfx -ErrorAction SilentlyContinue
  }
}
