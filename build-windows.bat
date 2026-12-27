@echo off
cd /d "%~dp0"
echo Building BreachyAI Desktop...
cargo build --release
if errorlevel 1 (
  echo Build failed. Read the error above.
  pause
  exit /b 1
)
echo Build complete: target\release\breachyai-desktop.exe
pause
