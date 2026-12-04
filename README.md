# Suborno — Native Rust TSF Edition

This branch replaces the standalone keyboard-hook prototype with a native Windows Text Services Framework (TSF) text service implemented in Rust.

## Native TSF design

- `Suborno.exe`: small native Win32 control/verification shell.
- `SubornoTsf.dll`: in-process COM TSF server built as a Rust `cdylib`.
- COM activation exports: `DllGetClassObject`, `DllCanUnloadNow`, `DllRegisterServer`, and `DllUnregisterServer`.
- Text service interfaces: `ITfTextInputProcessor` and `ITfKeyEventSink`.
- Composition interfaces: `ITfContextComposition`, `ITfCompositionSink`, and `ITfEditSession`.
- Text is updated inside the focused application's TSF edit session through `ITfRange::SetText`. It is not injected with SendInput.
- The legacy Suborno CLSID and Bengali profile GUID are preserved.
- Language profile: Bengali (Bangladesh), LANGID `0x0845`.
- Ctrl+Alt+B is registered as a TSF preserved key.
- The input core is in-memory and has no database.

## Explicitly excluded

There is no `WH_KEYBOARD_LL`, `WH_MOUSE_LL`, `SetWindowsHookEx`, or `SendInput` path. Windows TSF delivers key events to the text service for the focused text context.

## Current implementation boundary

This is a real native TSF COM text service with composition-based Bengali phonetic typing. It is **not yet feature-parity with the full legacy C++ service**: the legacy per-layout engine, full keyboard layout set, candidate list UI, display attributes, text-edit/thread-focus sinks, settings persistence, and complete Avro rule corpus still require porting. The first Rust TSF pass must pass COM activation and profile registration checks before interactive typing can be accepted.

## Build (Windows x64)

Requirements: Windows 10+, Rust stable, MSVC Build Tools + Windows SDK, Inno Setup 6 or 7.

From an MSVC Developer Command Prompt:

```cmd
rustup target add x86_64-pc-windows-msvc
cargo fmt --all -- --check
cargo test --target x86_64-pc-windows-msvc
cargo clippy --target x86_64-pc-windows-msvc --all-targets -- -D warnings
cargo build --release --target x86_64-pc-windows-msvc
ISCC.exe packaging\windows\suborno_installer.iss
```

Outputs:

- `target\x86_64-pc-windows-msvc\release\Suborno.exe`
- `target\x86_64-pc-windows-msvc\release\SubornoTsf.dll`
- `packaging\windows\Output\Suborno-Setup-x64.exe`

The Inno Setup installer registers the DLL as an in-process COM server and adds/enables the Suborno Bengali TSF profile. Uninstall invokes DLL unregister and removes the application files.

## Verification

After installation, run:

```cmd
"%ProgramFiles%\Suborno\Suborno.exe" --self-test
```

This verifies that the language profile is enabled, the TSF thread manager activates, the registered COM class can be instantiated, and the text service Activate/Deactivate cycle succeeds.

Actual keystroke-to-text behaviour still requires a human test in Notepad and another Windows text application. Do not mark full legacy C++ parity complete based only on build or COM activation.
