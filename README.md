# Suborno — Minimal Rust Edition

This branch is an isolated Rust migration experiment for the first small Windows release.

## First-release scope

- Native Win32 desktop window named `Suborno`.
- Global low-level keyboard hook while the application is running.
- `Ctrl+Alt+B` toggles Bangla typing.
- Type a supported Roman word and press Space, Enter, Tab, or punctuation to replace it with Bengali.
- Backspace edits the pending Roman word.
- A global mouse hook cancels a pending word when the user clicks elsewhere.
- No database, network connection, background service, or auto-start entry.
- Inno Setup installer output: `Suborno-Setup-x64.exe`.

## Important limitations

This is a **standalone keyboard-hook typing utility, not a full Windows TSF input method**. It does not register a TSF language profile, provide TSF candidate UI, or claim full compatibility with all Windows applications. Windows UIPI prevents a standard-integrity process from injecting input into higher-integrity elevated processes. Some games, protected applications, and sandboxed environments can ignore injected input.

The phonetic converter is deliberately limited to a small built-in word list and a basic token parser. It is not complete Avro or legacy Suborno layout parity. Unsupported words remain Roman text. The x64 installer does not provide a 32-bit text-service DLL.

The application is only active while its window is running. Closing the window removes the keyboard and mouse hooks.

## Build requirements

- Windows 10 or later, x64
- Rust stable with `x86_64-pc-windows-msvc`
- Visual Studio Build Tools with MSVC and Windows SDK
- Inno Setup 6 or 7

Open an MSVC Developer Command Prompt in the repository root:

```cmd
rustup target add x86_64-pc-windows-msvc
scripts\build-release.cmd
```

Build outputs:

- `target\x86_64-pc-windows-msvc\release\Suborno.exe`
- `packaging\windows\Output\Suborno-Setup-x64.exe`

To test the installer lifecycle, open an elevated Command Prompt and run:

```cmd
scripts\verify-installer.cmd
```

## Automated validation

GitHub Actions runs formatting, unit tests, Clippy, Release compilation, executable launch, installer compilation, silent installation, installed application launch, uninstallation, and application-directory/uninstall-registry cleanup checks.

Successful build and installer checks do not prove interactive typing correctness in every application. Manually test Notepad and another desktop application before treating this first release as accepted.
