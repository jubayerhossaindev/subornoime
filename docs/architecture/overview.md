# Architecture and Build Boundaries

## Current status

The repository contains a portable C++20 engine, a generic InputLayout and
InputSession contract, Suborno and initial classic phonetic profiles, Probhat and
National layout implementations, versioned settings persistence, SQLite
dictionary/candidate integration, a standalone Windows keyboard-hook host, and
a separate legacy COM/TSF adapter.
The production installer uses the standalone host: WH_KEYBOARD_LL input capture,
the shared engine, and SendInput Unicode injection. It does not install or
register the TSF adapter, change Windows input languages, or require the Bengali
language pack or Win+Space. The TSF adapter remains in the source tree for
development/contract testing and is not the default production input path.
The generic session contract separates phonetic parsing from stateless layout
sessions; stateful compositional layouts can provide their own session.
Interactive desktop typing and clean-machine installation still require manual
Windows verification.

## Platform boundaries

- `suborno_core` is a portable C++20 static library.
- `suborno_layout_api` defines generic input layouts, key events, candidates,
  and host-neutral input sessions. The phonetic parser remains a specialized
  implementation of that contract.
- `suborno_layout_sessions` provides the stateless layout session factory and
  shared dictionary-backed candidate plumbing.
- `suborno_unicode` carries ICU link requirements; `suborno_persistence`
  carries SQLite requirements. `suborno_layout_api` and
  `suborno_dictionary` mark intended module boundaries but implement no
  product feature.
- `src/platform/windows/` is excluded from non-Windows configurations.
  `suborno_standalone` is the production typing host. It captures physical
  keyboard input with `WH_KEYBOARD_LL`, feeds the portable input engine, and
  commits Unicode text with `SendInput`.
- `suborno_windows_tsf` is a separate legacy COM in-process server and TSF
  text service. It advises keyboard/thread-manager sinks, manages per-context
  composition, and uses TSF edit sessions. CI may build and contract-test it,
  but the production installer does not ship or register it.
- WIL is only found and linked for the Windows target. Ubuntu portable targets
  cannot include Windows SDK, COM, TSF, or WIL headers.
- Windows production configurations fail unless CMake selects MSVC toolset
  v143. No MinGW, GCC, clang-cl, or Zig fallback is permitted.

Future platform adapters should be separate targets that depend on the
platform-neutral API, not on Windows implementation details. Linux, macOS, and
Android adapters are outside the current target.

## Build and dependency graph

```text
suborno_core
  ├── suborno_unicode ── ICU4C
  ├── suborno_layout_api
  ├── suborno_dictionary
  └── suborno_persistence ── SQLite

suborno_standalone (Windows only, production executable)
  └── suborno_core

suborno_windows_tsf (Windows only, legacy shared library; not installed)
  ├── suborno_core
  └── WIL

suborno_unit_tests / suborno_integration_tests
  └── GoogleTest (development feature)

suborno_benchmarks (optional)
  └── Google Benchmark (development feature)
```

`BUILD_TESTING` controls GoogleTest targets. `SUBORNO_BUILD_BENCHMARKS` is off
by default. CMake target-scoped options enforce C++20 and warning policies.
Ubuntu presets use Ninja and export `compile_commands.json`; Visual Studio
generators use their supported configuration mechanism and do not rely on that
database.

## Verification boundaries

Ubuntu CI exercises the portable core and tests with Clang and GCC. Windows CI
builds the x64 DLL and tests using MSVC v143 and the Windows SDK. Hosted Windows checks build the DLL and installer and run non-interactive
COM/TSF contract tests. Actual desktop typing and application compatibility
need a separate interactive Windows test environment.
