# Windows Build and Verification

The production target is Windows 10/11 x64, built with Visual Studio 2022,
MSVC v143, the Windows SDK, CMake, and the repository-pinned vcpkg baseline.
MinGW, GCC, MSYS2, clang-cl, and Zig are not supported Windows production
compilers.

## Production input path: standalone, not TSF

The production installer ships two executables:

- `SubornoStandalone.exe` is the typing host. It uses `WH_KEYBOARD_LL`,
  the shared C++20 input engine, and `SendInput` with Unicode text injection.
- `Suborno.exe` is the desktop Settings and control application. The
  standalone tray menu opens it when the user chooses Settings.

The production installer does **not** ship or register
`suborno_windows_tsf.dll`. It does not register a Windows Bengali language
profile, does not change the Windows input-language list, and does not require
the Bengali language pack, the language bar, or Win+Space. The default toggle
is **Ctrl+Alt+B**.

The TSF adapter remains in the source tree as a separate legacy/development
target and may still be built and contract-tested by CI. It is not part of the
production installer and must not be presented as the default typing path.

Standalone mode has the documented limitations of a low-level keyboard hook
and Unicode injection: elevated applications are subject to Windows UIPI,
some RAW INPUT games may ignore injected text, and some UWP/terminal surfaces
may expose limited caret information. Use a compatible non-elevated desktop
application for ordinary typing verification.

## Hosted build and verification

`.github/workflows/ci.yml` uses GitHub-hosted Windows Server 2022. It
configures the `windows-msvc` preset with the Visual Studio 2022 x64 generator
and MSVC v143. The workflow builds Release and Debug, runs CTest, performs
static analysis, audits the dependencies of the production executables, builds
the Inno Setup installer, and executes the standalone installer lifecycle
test.

The workflow uploads a temporary Actions artifact named
`suborno-windows-x64-<run number>`. It contains the installer, checksum,
`Suborno.exe`, `SubornoStandalone.exe`, and third-party notices. This is a
CI artifact for testing, not a signed public release.

## Local build on Windows

From a Visual Studio 2022 Developer Command Prompt with MSVC v143 and the
Windows SDK configured:

```bat
set VCPKG_ROOT=D:\path\to\vcpkg-at-the-pinned-baseline
cmake --preset windows-msvc
cmake --build --preset windows-msvc-release --parallel 1
ctest --preset windows-msvc-release --output-on-failure
cmake --build --preset windows-msvc-debug --parallel 1
ctest --preset windows-msvc-debug --output-on-failure
```

The `SubornoStandalone.exe` target is enabled by default. Its build copies
the bundled Bangla preview fonts beside the executable under `Release\fonts`.
The Windows production compiler is required to be MSVC v143.

## Install and verify

1. Run `packaging\windows\Output\Suborno-Setup-x64.exe`. The installer
   requires elevation because this package continues to install the desktop
   executables under Program Files and shared read-only resources under
   ProgramData.
2. Launch **Suborno** from the Start Menu or desktop shortcut. These shortcuts
   launch `SubornoStandalone.exe`, not the Settings application.
3. Open Notepad and type `ami`, then press Space. The expected committed text
   is `আমি `. Verify English/Bangla switching with **Ctrl+Alt+B**.
4. Open the standalone tray menu and choose Settings to launch
   `Suborno.exe`. Change the layout, save, and verify that the standalone
   host reloads the shared settings when the foreground window changes. Open
   the on-screen keyboard and type a word; its tagged key events must follow
   the same standalone composition and commit path as physical keys.
5. Repeat live typing checks in Word, Chrome, Edge, Firefox, and VS Code.
   Exercise Backspace, Enter, punctuation, digits, mixed English/Bangla,
   layout changes, and repeated application focus changes.
6. Verify a clean install, reinstall/upgrade, and uninstall. Uninstall removes
   the installed program and shared application resources, but preserves the
   user's settings and dictionary under `%APPDATA%\Suborno`.

The installer does not add a Bengali Windows language pack. It also does not
remove any Bengali language or keyboard component that the user previously
installed in Windows; Windows language settings remain the user's choice.

## Verification boundary

CI startup smoke tests exercise initialization of the Settings application and
the standalone engine, preview, tray, and keyboard hook. Installer tests verify
that the standalone executable and fonts are installed, shortcuts target the
standalone host, no TSF DLL or COM language-profile registration is installed,
and upgrade/uninstall complete.

A passing build or smoke test is not proof of successful live typing in every
desktop application. Ctrl+Alt+B typing, application compatibility, caret
tracking, elevation boundaries, DPI changes, and clean-machine behavior still
require interactive verification on real Windows 10/11 systems.
