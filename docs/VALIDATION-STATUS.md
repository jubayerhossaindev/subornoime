# Rust Migration Validation Status

Branch: `rust-minimal-foundation`

Validated commit: `4e3ca3e9fd144255e54d9844e8e68e4f27e0538f`

GitHub Actions run: [Rust Windows Build and Installer #7](https://github.com/jubayerhossaindev/subornoime/actions/runs/47324748266)

Runner: Windows x64 · Rust 1.100.1 · MSVC target `x86_64-pc-windows-msvc` · Inno Setup 6.7.1

## Automated verification

| Gate | Result | Evidence |
|---|---|---|
| Branch created from `main` | PASS | Branch ref and parent commit verified |
| Rust-only project tree | PASS | Branch tree contains Rust source/build files, Windows packaging and tests; legacy C++ implementation is not present on this branch |
| Rust formatting | PASS | `cargo fmt --all -- --check` |
| Unit tests | PASS | `cargo test --target x86_64-pc-windows-msvc` |
| Clippy | PASS | `cargo clippy --target x86_64-pc-windows-msvc --all-targets -- -D warnings` |
| x64 Release executable | PASS | `cargo build --release --target x86_64-pc-windows-msvc` |
| Executable process launch | PASS | Windows CI launched `Suborno.exe`, observed it alive, then closed it |
| Installer compilation | PASS | Inno Setup 6.7.1 generated `Suborno-Setup-x64.exe` |
| Silent installation | PASS | Windows CI installer lifecycle test |
| Installed executable launch | PASS | Windows CI launched installed `Suborno.exe` and observed it alive |
| Uninstallation | PASS | Inno Setup uninstaller returned success |
| Install directory cleanup | PASS | `%ProgramFiles%\\Suborno` absent after uninstall |
| Uninstall registry cleanup | PASS | HKLM uninstall registry entry absent after uninstall |

The workflow uploaded artifact `suborno-rust-windows-x64` with both release files. The artifact is retained by GitHub Actions until 2026-12-18.

## Not verified / limitations

| Gate | Result | Explanation |
|---|---|---|
| Interactive typing in Notepad | NOT VERIFIED | CI checked that the app launches; it did not send real user typing and inspect resulting editor text |
| Interactive typing in other applications | NOT VERIFIED | No real desktop compatibility matrix was executed |
| Full TSF registration / language profile | NOT IN THIS MILESTONE | This release uses a standalone keyboard-hook model, not a registered TSF COM text service |
| Full Avro and legacy layout parity | NOT VERIFIED / NOT IMPLEMENTED | The initial Rust converter contains a small common-word mapping and a limited token parser |
| Elevated, protected and sandboxed app compatibility | NOT GUARANTEED | Windows UIPI and target-application input policies can block injected input |

## Scope statement

This branch is a minimal, standalone Rust Windows typing application and installer foundation. It is not a feature-complete replacement for every capability of the previous Suborno TSF implementation. The original `main` branch remains unchanged and retains the previous implementation.

The automated build, process launch, installer, installation and uninstallation gates passed on the validated commit. Do not interpret those checks as proof of fully correct Bengali typing or universal application compatibility. A human must still test actual typing in Notepad and another target application before calling the first release fully accepted.

## Release artifact checksums

The following SHA-256 hashes identify the files uploaded by workflow run #7:

- `Suborno.exe`: `e288a89d3aa4219efb605313a5eb63fbcde6d399aba356e0cc34b3e401ef6dae`
- `Suborno-Setup-x64.exe`: `dc76a54c4199d2fcb33974726a6d4eb701c58dd2fcadbe5dc65a180c1bcd2856`
- Artifact ZIP: `358f89f954e9a22d9c46d3abb93dd4273c3a417ff33b3002078072d840154e7f`
