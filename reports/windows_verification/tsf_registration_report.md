# TSF Registration Report

Status: **Native TSF multi-profile implementation integrated on the validation
branch.** Automated Windows validation is running against candidate commit
`40726a86549370ba8caabf96ee8b597c4f0fafa0`; interactive Windows 10/11 profile
visibility and live typing remain **BLOCKED** until tested in an actual user
session.

## Production architecture

Suborno's production input path is a native C++20 Win32 COM Text Services
Framework (TSF) text service. The standalone keyboard-hook experiment is not
the production input path.

One COM text-service class, `CLSID_SubornoTextService`, registers six distinct
TSF language profiles under **English (United States)**:

| Profile | Engine layout ID |
|---|---|
| Suborno Phonetic | `suborno-phonetic` |
| Suborno Classic | `suborno-classic` |
| Suborno Smart | `suborno-smart` |
| Khipro | `khipro` |
| Probhat | `probhat` |
| National | `national` |

The English (US) LANGID groups the profiles in Windows. It does not change the
generated text: Suborno's engine continues to generate Bangla. A separate
Bengali Windows language pack and an OS locale switch to `bn-BD` are not
required when English (United States) is already installed.

## Registration and activation

`DllRegisterServer` resolves its own module path, registers the in-process COM
server, registers all six language profiles, enables each profile, and
registers the four required TSF categories implemented by the service:
keyboard TIP, UIElement-enabled TIP, display-attribute provider, and input-mode
compartment. The Immersive Support and System Tray Support category hints are
advisory; failure to register either hint does not invalidate the required
keyboard service.

Partial registration is rolled back by unregistering the just-registered
class before returning the original HRESULT. `DllUnregisterServer` removes the
class and all associated profiles/categories.

The service implements `ITfActiveLanguageProfileNotifySink` and advises it
through the thread manager's `ITfSource`. An activated profile GUID maps to
the matching engine layout. On initial service activation, the service also
queries the currently active TSF profile and reconciles it even when the host
has not exposed a focused document context yet. The profile notification sink
is unadvised before the thread manager is released.

The desktop Settings shell uses the same six-entry profile map for:
- reporting the service as enabled only when all six profiles are enabled;
- enabling/disabling all six profiles as a transaction, restoring previous
  states if one operation fails; and
- activating the selected profile when the user changes the layout.

The TSF process and desktop shell share the user's settings file. Before a
profile notification persists a layout change, the TSF engine checks for
external settings-file changes and reloads them, preventing a stale TSF
snapshot from overwriting newer desktop theme, shortcut, candidate, or input
settings. The engine also records the initial file-stamp before loading, so a
corrupt settings file follows the existing default-and-heal-on-save contract
instead of being mistaken for a new file change on first profile activation.

## Automated verification evidence

### Safe profile registration contract test

`WindowsTsfContractTest.RegistersSixEnglishUsProfilesWithAnIsolatedTemporaryClassId`
uses the real registration helper with a fresh temporary CLSID. It verifies
all six profile descriptions and that each profile is enabled, then removes
only that temporary CLSID. It does **not** call production
`DllUnregisterServer` and cannot unregister an already-installed Suborno
service. The test is included in the Windows test target.

### Installer lifecycle verification

The Windows installer lifecycle test:
1. seeds a legacy TSF COM registration with `regsvr32 /s`;
2. installs the x64 package and verifies the deployed TSF DLL and COM
   InprocServer path point to the expected ProgramData location;
3. repeats installation to exercise the upgrade path;
4. runs the installed GUI smoke test; and
5. uninstalls and verifies that ProgramData service files, COM class
   registration, shortcuts, and startup entry are removed while user data is
   preserved.

This validates real DLL registration/unregistration calls on the hosted
Windows runner and the COM server deployment path. It does **not** prove that
six profiles appear in an interactive user's language bar or that typing works
in Notepad, Word, Chrome, Edge, or VS Code.

### Current candidate run

- Candidate commit: `40726a86549370ba8caabf96ee8b597c4f0fafa0`
- Validation PR: [#8](https://github.com/jubayerhossaindev/subornoime/pull/8)
- Windows Verification run #181:
  [workflow evidence](https://github.com/jubayerhossaindev/subornoime/actions/runs/48548337387)
- CI run #134:
  [workflow evidence](https://github.com/jubayerhossaindev/subornoime/actions/runs/48548336948)

These checks are in progress when this report revision is prepared. Do not
interpret pending runs as PASS. The previously completed Windows Verification
#179 on commit `a0cd05ecded1801eb2a151428d5c50052d66eaf1` passed Release and
Debug CTest (all five CTest suites in each configuration), MSVC analysis,
Windows fuzz smoke, PE export checks, installer compilation, and x64
install/upgrade/uninstall. Its installer signature status was `NotSigned`.
That earlier run does not validate the later settings-stamp or UIA-harness
changes in commit `40726a86`.

## Remaining runtime acceptance

The following are **not verified** by these hosted CI/installer tests:

- profile visibility and Win+Space activation in an interactive Windows 10/11
  user session;
- real Bengali composition, commit/cancel, backspace, candidate generation
  and selection for all six layouts;
- typing in Notepad, Microsoft Word, Google Chrome, Microsoft Edge, and Visual
  Studio Code;
- focus switching, long-duration use, repeated profile switching, and
  application-specific compatibility; and
- Win10/11 DPI behavior, CPU/memory measurements, and soak testing.

No interactive runtime result is claimed by this report.
