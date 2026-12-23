@echo off
setlocal
set "KESTREL_REPO=gowthamsrivarma0707-commits/kestrel-browser"
echo.
echo   Kestrel x Aegis Browser Installer (CMD)
echo   Repo: https://github.com/%KESTREL_REPO%
echo.
powershell -NoProfile -ExecutionPolicy Bypass -Command "irm https://raw.githubusercontent.com/%KESTREL_REPO%/main/scripts/install.ps1 | iex"
if %ERRORLEVEL% NEQ 0 (
  echo.
  echo   Installation failed. Check your network connection or build from source.
  exit /b %ERRORLEVEL%
)
endlocal
