# Rust Migration Validation Status

Branch: `rust-minimal-foundation`

This is an evidence register, not a claim of acceptance. Update statuses only from actual build logs and runtime results.

| Gate | Status at initial branch commit | Required evidence |
|---|---|---|
| Branch created from `main` | PASS | Git ref |
| Rust-only project tree | Pending commit verification | Git tree audit |
| Rust formatting | BLOCKED locally | Windows CI log |
| Unit tests | BLOCKED locally | Windows CI test output |
| Clippy | BLOCKED locally | Windows CI log |
| x64 executable build | BLOCKED locally | Windows CI build log and artifact |
| Executable launch | BLOCKED locally | Windows CI launch check |
| Installer compilation | BLOCKED locally | ISCC output |
| Silent install | BLOCKED locally | Windows CI lifecycle check |
| Installed executable launch | BLOCKED locally | Windows CI lifecycle check |
| Uninstall cleanup | BLOCKED locally | Directory and registry checks |
| Interactive typing in Notepad | NOT VERIFIED | Manual Windows test |
| Typing in other applications | NOT VERIFIED | Application compatibility matrix |
| Full TSF integration | NOT IN THIS MILESTONE | Separate TSF implementation and validation |

## Environment limitation

The current execution environment does not have `rustc` or `cargo` installed and is not a Windows desktop. Therefore no local Windows executable or installer can be honestly reported as built or run here. The Windows GitHub Actions workflow is configured to perform automated build and installer-lifecycle checks after this branch is pushed.

## Known functional limitations

- Standalone global keyboard-hook model rather than TSF.
- Limited built-in transliteration rules; not full Avro compatibility.
- No candidate list, dictionary, prediction, learning, settings UI, tray, or startup service.
- UIPI restrictions apply to elevated target applications.
- Interactive typing still requires manual acceptance testing.
