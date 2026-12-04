# Native Rust TSF Validation Status

Branch: `rust-tsf-ime`

Legacy identity retained:
- CLSID: `{E1CC38E7-F986-4371-BA1D-A527CA600677}`
- Bengali profile GUID: `{4B3E70D4-ED21-4C03-A909-920D404DF6EF}`
- LANGID: `0x0845`

| Gate | Initial status | Required evidence |
|---|---|---|
| New TSF branch created separately | PASS | Branch ref |
| Global keyboard hooks removed | Pending | Source audit and CI guard |
| Rust TSF COM DLL compiles | Pending | Windows CI |
| `DllGetClassObject` / `DllCanUnloadNow` exports | Pending | DLL export inspection |
| COM InprocServer32 registration | Pending | Windows registry check |
| TSF Bengali language profile enabled | Pending | `IsEnabledLanguageProfile` |
| COM class activation | Pending | CoCreateInstance self-test |
| TSF ThreadMgr Activate/Deactivate | Pending | Windows self-test |
| Text service Activate/Deactivate | Pending | Windows self-test |
| Installer compilation | Pending | ISCC output |
| Install/uninstall COM cleanup | Pending | Windows CI |
| Actual Notepad Bengali typing | NOT VERIFIED | Manual desktop test |
| Full legacy C++ parity | NOT COMPLETE | Layout/candidate/UIA/display-attribute compatibility matrix |

## Scope

This branch implements a native TSF COM service. It must not be confused with the earlier standalone hook prototype. The initial TSF implementation has a minimal phonetic converter and composition path; it does not yet include the full legacy C++ layout engine, candidate UI, display-attribute providers or all event sinks. Claiming full parity before those ports and interactive tests pass is not acceptable.
