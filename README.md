<div align="center">
  <img src="assets/suborno-logo.png" alt="Suborno logo" width="96" />

  <br />

  <img src="assets/suborno-readme-banner.svg" alt="Suborno — Native Bangla Input Method" width="100%" />

  <br />

  <a href="https://github.com/jubayerhossaingalaxy/SUBORNOIME">
    <img src="https://img.shields.io/github/stars/jubayerhossaingalaxy/SUBORNOIME?style=for-the-badge&logo=github&label=STARS&color=24292f" alt="GitHub stars" />
  </a>
  <a href="https://github.com/jubayerhossaingalaxy/SUBORNOIME/commits/main">
    <img src="https://img.shields.io/github/last-commit/jubayerhossaingalaxy/SUBORNOIME?style=for-the-badge&logo=git&label=LAST%20UPDATE&color=7c3aed" alt="Last commit" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/LICENSE-MIT-16a34a?style=for-the-badge&logo=opensourceinitiative&logoColor=white" alt="MIT License" />
  </a>
  <br />
  <img src="https://img.shields.io/badge/C%2B%2B-20-00599C?style=flat-square&logo=cplusplus&logoColor=white" alt="C++20" />
  <img src="https://img.shields.io/badge/PLATFORM-Windows%2010%20%7C%2011-0078D6?style=flat-square&logo=windows&logoColor=white" alt="Windows 10 and 11" />
  <img src="https://img.shields.io/badge/TOOLCHAIN-MSVC%20v143-5C2D91?style=flat-square&logo=visualstudio&logoColor=white" alt="MSVC v143" />
  <img src="https://img.shields.io/badge/BUILD-CMake-064F8C?style=flat-square&logo=cmake&logoColor=white" alt="CMake" />
  <img src="https://img.shields.io/badge/STATUS-Active%20Development-orange?style=flat-square" alt="Active development" />

  <br /><br />

  <img src="https://readme-typing-svg.herokuapp.com?font=JetBrains+Mono&weight=600&size=18&duration=2800&pause=900&color=35D6C2&center=true&vCenter=true&width=780&lines=Type+Bangla+naturally.;A+modern+C%2B%2B20+phonetic+engine.;Standalone+Windows+keyboard+hook+and+Unicode+injection." alt="Animated project highlights" />

  <p><strong>A native Bangla input method for Windows, built with modern C++.</strong></p>
  <p>Phonetic composition · Multiple keyboard layouts · Unicode-aware text · No Bengali language pack</p>

  <a href="docs/architecture/overview.md">📐 Architecture</a>
  &nbsp;·&nbsp;
  <a href="docs/development/windows.md">🪟 Windows guide</a>
  &nbsp;·&nbsp;
  <a href="CONTRIBUTING.md">🤝 Contributing</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/jubayerhossaingalaxy/SUBORNOIME/issues">🐛 Report an issue</a>
</div>

---

## 🌟 About Suborno

**Suborno** is a native Bangla input method project focused on a dependable Windows typing experience. Its production typing host uses a low-level keyboard hook and Unicode text injection, backed by the portable C++20 engine. The normal installer does not register a Windows TSF language profile.

The application is named **Suborno**. The repository and technical project identifier is **`subornoime`**.

> 🚧 **Development status:** Active development. The production package contains the standalone typing host (SubornoStandalone.exe) and desktop Settings application (Suborno.exe). The legacy TSF adapter remains in the source tree for development and contract testing, but is not installed or registered by the production installer. Live typing still needs manual verification on Windows.

## ✨ Features

<table>
  <tr>
    <td width="50%">
      <h3>⌨️ Bangla phonetic engine</h3>
      <p>Roman-token parsing, composition state, and ranked alternatives for a natural typing workflow.</p>
    </td>
    <td width="50%">
      <h3>🗺️ Multiple keyboard layouts</h3>
      <p>English passthrough mode, independent phonetic profiles, an initial Khipro compositional subset, a fixed Probhat keymap, and a National prototype.</p>
    </td>
  </tr>
  <tr>
    <td>
      <h3>🔤 Unicode-aware text</h3>
      <p>UTF-8 validation, NFC/NFKC normalization, and extended grapheme-cluster handling.</p>
    </td>
    <td>
      <h3>📚 Dictionary and candidates</h3>
      <p>SQLite-backed dictionary storage with candidate generation and ranking infrastructure.</p>
    </td>
  </tr>
  <tr>
    <td>
      <h3>🪟 Native Windows integration</h3>
      <p>A standalone C++20 typing host using WH_KEYBOARD_LL and SendInput Unicode injection, plus a desktop Settings application.</p>
    </td>
    <td>
      <h3>⚙️ Settings and persistence</h3>
      <p>User settings and file-persistence support, kept separate from the text engine.</p>
    </td>
  </tr>
  <tr>
    <td>
      <h3>🖥️ Desktop shell: topbar, tray, settings, About</h3>
      <p>Floating topbar with an English↔বাংলা quick toggle, layout/font menus and an eight-item right-click context menu; tray integration; a themed settings window (Save/Cancel, staged edits); About with Check for Updates and Documentation.</p>
    </td>
    <td>
      <h3>⌨️ On-Screen Keyboard</h3>
      <p>Clickable keys that inject real keystrokes (the full engine path runs), Bangla key labels from the active layout, Shift, Space, Backspace and Enter.</p>
    </td>
  </tr>
  <tr>
    <td>
      <h3>🎯 Candidate window controls</h3>
      <p>The candidate-list window and dictionary-backed prediction remain in the legacy TSF adapter; they are not part of the standalone production typing UI. Standalone mode currently commits the primary engine result.</p>
    </td>
    <td>
      <h3>🎨 Themes, settings and learning</h3>
      <p>Suborno Dark/Light themes, persistent layout preferences, dictionary learning, per-window layout memory, and Clear-Learnt-Words. The standalone production host commits Unicode text; legacy TSF-only ANSI encoding and candidate-list options are not available in standalone mode.</p>
    </td>
  </tr>
</table>

These describe the code and components in this repository; the desktop-shell behaviors above are implemented and covered by the portable unit tests where testable, but they still need a pass on a real Windows machine before each release.

## 🧩 How it fits together

The following is a simplified view of the typing path and the supporting engine components.

```mermaid
flowchart LR
    A["⌨️ Roman input"] --> B["🔤 Phonetic parser"]
    B --> C["🧠 Composition session"]
    D["🗺️ Layout registry"] <--> C
    C <--> E["📚 Dictionary & candidates"]
    C --> F["📝 Unicode text"]
    F --> G["🪟 Standalone host: keyboard hook + Unicode injection"]
    G --> H["💻 Focused Windows application"]

    classDef input fill:#164e63,stroke:#22d3ee,color:#ecfeff,stroke-width:2px
    classDef engine fill:#312e81,stroke:#a78bfa,color:#f5f3ff,stroke-width:2px
    classDef data fill:#14532d,stroke:#4ade80,color:#f0fdf4,stroke-width:2px
    classDef platform fill:#7c2d12,stroke:#fb923c,color:#fff7ed,stroke-width:2px

    class A,B input
    class C,D,F engine
    class E data
    class G,H platform
```

## 🖥️ Platform support

| Platform | Status | Notes |
|---|---|---|
| 🪟 **Windows 10/11 x64** | <img src="https://img.shields.io/badge/PRIMARY-0078D6?style=flat-square" alt="Primary target" /> | Production target. Uses MSVC v143, Win32, a standalone keyboard hook, and Unicode injection. No Bengali language pack or Win+Space is required. |
| 🐧 **Ubuntu 24.04 x86_64** | <img src="https://img.shields.io/badge/DEV%20%26%20CI-6b7280?style=flat-square" alt="Development and CI" /> | Development and CI platform for the portable C++ engine and tests; not a supported Linux input method. |
| 🍎 **macOS** | <img src="https://img.shields.io/badge/NOT%20IMPLEMENTED-9ca3af?style=flat-square" alt="Not implemented" /> | No user-facing input method adapter yet. |
| 🤖 **Android** | <img src="https://img.shields.io/badge/NOT%20IMPLEMENTED-9ca3af?style=flat-square" alt="Not implemented" /> | No user-facing input method yet. |

The core is kept separate from platform-specific integration so future adapters can be developed without coupling the engine to Windows APIs.

## 🚀 Getting started

### 🪟 Build on Windows

**Requirements**

- Windows 10/11 x64
- Visual Studio 2022 or Build Tools with the **MSVC v143** toolset
- Windows SDK
- CMake 3.25 or newer
- Git
- A vcpkg checkout at the baseline pinned in `vcpkg.json`

Open a Visual Studio Developer terminal, or a terminal with the MSVC build environment available, then run these commands from the repository root:

```powershell
# Point this to your existing vcpkg checkout.
$env:VCPKG_ROOT = "D:\path\to\vcpkg"

# Configure the Windows x64 build.
cmake --preset windows-msvc

# Build the Release targets using one job.
cmake --build --preset windows-msvc-release --parallel 1

# Run the Release test suite.
ctest --preset windows-msvc-release --output-on-failure
```

> ℹ️ The Windows production build intentionally requires **MSVC v143**. MinGW, GCC, MSYS2, and clang-cl are not supported for this target.

For installer, registration, and manual verification details, see the [Windows build and verification guide](docs/development/windows.md).

### 🐧 Build the portable engine on Ubuntu

Ubuntu 24.04 is used to develop and validate the platform-neutral C++ code. The bootstrap script prepares the required tools and pinned vcpkg checkout.

```bash
# One-time setup
scripts/bootstrap-ubuntu.sh
export PATH="$HOME/.local/bin:$PATH"
export VCPKG_ROOT="$HOME/.cache/suborno/vcpkg"

# Configure, build, and test
scripts/configure-ubuntu.sh
scripts/build-ubuntu.sh
scripts/test-ubuntu.sh

# Optional quality checks
scripts/check-format-ubuntu.sh
scripts/check-tidy-ubuntu.sh
```

Build scripts use one job by default to keep memory use modest. To choose a different job count for the build script, set `SUBORNO_JOBS` to a positive integer.

See the [Ubuntu development guide](docs/development/ubuntu.md) for setup details and optional tooling.

## 🚀 Zero Bengali Language Pack Dependency

The production installer installs and launches SubornoStandalone.exe by
default. Type Bangla without adding a Bengali Windows language, switching
through Win+Space, or enabling a language-bar profile.

SubornoStandalone.exe uses WH_KEYBOARD_LL, the same portable suborno_core
typing engine, and SendInput Unicode injection. Its default toggle is
Ctrl+Alt+B. The floating preview loads bundled Hind Siliguri fonts privately
in the process; no system-wide font installation is required.

The installer also includes Suborno.exe, the desktop Settings application.
Open the standalone tray menu and select Settings to configure layouts,
interface language, fonts, hotkeys, and preferences. The standalone host
reloads shared settings when the foreground application changes.

Standalone mode has the limitations of a low-level keyboard hook and Unicode
injection: elevated applications are subject to UIPI, some RAW INPUT games may
ignore injected text, and some UWP/terminal applications may expose limited
caret information. The Settings application's on-screen keyboard sends explicitly tagged key
events through the standalone hook, so OSK typing uses the same engine path.
The standalone preview currently commits the primary engine result and does
not provide the legacy TSF candidate-selection list.
The legacy TSF adapter remains in the source tree but is not shipped or
registered by the production installer.

For development or portable-build testing:

\`\`\`bat
cmake --build --preset windows-msvc-release --target suborno_standalone
verify_zero_dep.cmd
\`\`\`

See the Windows build and verification guide at
docs/development/windows.md for the production install and Ctrl+Alt+B
acceptance checks. The standalone architecture and implementation are
documented in docs/zero-dependency/ZERO_DEP_PLAN_BANGLA.md and
docs/zero-dependency/STANDALONE_MODE_GUIDE_BANGLA.md.

SubornoStandalone.exe loads the bundled preview fonts from the fonts folder
beside the executable with AddFontResourceExW(FR_PRIVATE). Those fonts are
not installed into the Windows font table.

install_standalone.cmd and uninstall_standalone.cmd remain available as
developer/manual helpers. They are not the normal production installation
route; use Suborno-Setup-x64.exe for the complete application package.

## 🧪 Tests and verification

The project uses **CMake Presets** and **CTest**.

Automated tests cover areas including:

- Phonetic parsing, composition, and candidate alternatives
- Initial Probhat fixed-key and experimental National draft mappings
- Bengali Unicode validation, normalization, and grapheme handling
- Dictionary, settings, and persistence behavior
- Portable engine and integration contracts
- Windows executable startup, standalone hook initialization, and installer lifecycle contracts; legacy TSF COM contracts remain separately tested where enabled

**What still needs hands-on verification:** live Ctrl+Alt+B typing through the standalone host in Notepad, Word, and browsers; compatibility with elevated, UWP, and RAW INPUT applications; and installation/uninstallation on clean Windows 10/11 machines. Passing a build or a non-interactive test does not prove those scenarios work.

<div align="center">
  <a href="https://github.com/jubayerhossaingalaxy/SUBORNOIME/actions">
    <img src="https://img.shields.io/badge/GitHub%20Actions-View%20workflows-2088FF?style=for-the-badge&logo=githubactions&logoColor=white" alt="View GitHub Actions workflows" />
  </a>
</div>

## 📁 Project structure

```text
subornoime/
├── include/suborno/       # Public C++ headers and API
├── src/
│   ├── core/              # Shared engine and public C API
│   ├── unicode/           # Bengali and Unicode utilities
│   ├── layouts/           # Phonetic, Probhat, and National layouts
│   ├── dictionary/        # Dictionary infrastructure
│   ├── candidates/        # Candidate generation and ranking
│   └── platform/windows/  # Windows app, COM, and TSF adapter
├── tests/                 # Unit, integration, and Windows contract tests
├── cmake/                 # CMake modules and build configuration
├── scripts/               # Build and developer scripts
└── docs/                  # Architecture, specifications, and guides
```

For a deeper explanation, start with the [architecture overview](docs/architecture/overview.md).

## 🤝 Contributing

Contributions and thoughtful bug reports are welcome! Before changing behavior, please read the relevant architecture and specification documents so changes remain consistent with the engine's platform boundaries and phonetic rules.

- [Contribution guide](CONTRIBUTING.md)
- [Architecture overview](docs/architecture/overview.md)
- [Bengali Unicode specification](docs/specifications/bengali-unicode-support.md)
- [Phonetic mapping specification](docs/specifications/phonetic-mapping-spec.md)
- [Security policy](SECURITY.md)

Please include steps to reproduce a bug and the expected versus actual behavior. For code changes, run the relevant tests and checks where your development environment supports them.

## 📦 Dependencies

| Dependency | Purpose |
|---|---|
| [ICU4C](https://icu.unicode.org/) | Unicode handling and normalization |
| [SQLite](https://www.sqlite.org/) | Dictionary storage |
| [WIL](https://github.com/microsoft/wil) | Windows integration utilities |
| [GoogleTest](https://github.com/google/googletest) | Unit and integration testing |
| [Google Benchmark](https://github.com/google/benchmark) | Optional benchmarking |

See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for dependency versions, licenses, and upstream links.

## 📄 License

Suborno is released under the [MIT License](LICENSE).

---

<div align="center">
  <h3>💛 Made for a better Bangla typing experience.</h3>
  <p>Built with care, modern C++, and a focus on Unicode correctness.</p>
  <a href="https://github.com/jubayerhossaingalaxy/SUBORNOIME">
    <img src="https://img.shields.io/badge/⭐_Star_this_project-on_GitHub-181717?style=for-the-badge&logo=github&logoColor=white" alt="Star Suborno on GitHub" />
  </a>
</div>
