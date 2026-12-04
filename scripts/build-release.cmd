@echo off
setlocal EnableExtensions
cd /d "%~dp0.."

where cargo >nul 2>nul
if errorlevel 1 (
  echo [BLOCKED] Rust Cargo was not found. Install Rust stable with rustup.
  exit /b 2
)

where ISCC.exe >nul 2>nul
if errorlevel 1 (
  echo [BLOCKED] Inno Setup compiler ISCC.exe was not found.
  echo Install Inno Setup 6 or 7 and reopen this terminal.
  exit /b 2
)

rustup target add x86_64-pc-windows-msvc
if errorlevel 1 exit /b 1

cargo fmt --all -- --check
if errorlevel 1 exit /b 1

cargo test --target x86_64-pc-windows-msvc
if errorlevel 1 exit /b 1

cargo clippy --target x86_64-pc-windows-msvc --all-targets -- -D warnings
if errorlevel 1 exit /b 1

cargo build --release --target x86_64-pc-windows-msvc
if errorlevel 1 exit /b 1

ISCC.exe packaging\windows\suborno_installer.iss
if errorlevel 1 exit /b 1

echo.
echo [PASS] Build and installer compilation completed.
echo EXE: target\x86_64-pc-windows-msvc\release\Suborno.exe
echo SETUP: packaging\windows\Output\Suborno-Setup-x64.exe
exit /b 0
