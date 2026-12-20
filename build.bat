@echo off
rem Rusty Settings - Windows build
setlocal
where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust not found. Install it from https://rustup.rs then run this again.
  pause
  exit /b 1
)
cargo build --release
if errorlevel 1 (
  echo Build failed.
  pause
  exit /b 1
)
echo.
echo Built:
echo   target\release\rusty-settings.exe       (GUI)
echo   target\release\rusty-settings-cli.exe   (CLI)
echo.
echo Try:  target\release\rusty-settings.exe
pause
