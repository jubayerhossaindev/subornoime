@echo off
setlocal EnableExtensions
set "SETUP=%~dp0..\packaging\windows\Output\Suborno-Setup-x64.exe"
set "APP=%ProgramFiles%\Suborno"
set "UNINSTALL_KEY=HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{B759A4B4-5A9E-4A4B-8B54-6C0A2D9E66F1}_is1"

if not exist "%SETUP%" (
  echo [BLOCKED] Installer not found: "%SETUP%"
  echo Run scripts\build-release.cmd first.
  exit /b 2
)

echo Run this script from an elevated Command Prompt.
pause

"%SETUP%" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-
if errorlevel 1 (
  echo [FAIL] Installer returned an error.
  exit /b 1
)

if not exist "%APP%\Suborno.exe" (
  echo [FAIL] Installed executable was not found.
  exit /b 1
)

reg query "%UNINSTALL_KEY%" >nul 2>nul
if errorlevel 1 (
  echo [FAIL] Uninstall registry entry was not created.
  exit /b 1
)

echo [PASS] Application files and uninstall registry entry were installed.

"%APP%\unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-
if errorlevel 1 (
  echo [FAIL] Uninstaller returned an error.
  exit /b 1
)

if exist "%APP%" (
  echo [FAIL] Application directory remains after uninstall.
  exit /b 1
)

reg query "%UNINSTALL_KEY%" >nul 2>nul
if not errorlevel 1 (
  echo [FAIL] Uninstall registry entry remains.
  exit /b 1
)

echo [PASS] Install and uninstall lifecycle checks completed.
exit /b 0
