$ErrorActionPreference = 'Stop'

$installer = Join-Path $PWD 'packaging\windows\Output\Suborno-Setup-x64.exe'
$installDirectory = Join-Path $env:ProgramFiles 'Suborno'
$programDataDirectory = Join-Path $env:ProgramData 'Suborno'
$userDataDirectory = Join-Path $env:APPDATA 'Suborno'
$startupKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$tsfClassKey = 'Registry::HKEY_CLASSES_ROOT\CLSID\{E1CC38E7-F986-4371-BA1D-A527CA600677}'
$shell = New-Object -ComObject WScript.Shell

if (-not (Test-Path -LiteralPath $installer -PathType Leaf)) {
    throw "Installer not found: $installer"
}
if (Test-Path -LiteralPath $installDirectory) {
    throw "Expected a clean CI runner; installation directory already exists: $installDirectory"
}
if (Test-Path -LiteralPath $programDataDirectory) {
    throw "Expected a clean CI runner; ProgramData directory already exists: $programDataDirectory"
}

$signature = Get-AuthenticodeSignature -LiteralPath $installer
Write-Host "Installer signature status: $($signature.Status)"
if ($signature.Status -notin @('Valid', 'NotSigned')) {
    throw "Unexpected installer signature status: $($signature.Status)"
}

function Invoke-SubornoSetup {
    $process = Start-Process -FilePath $installer -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-', '/TASKS=desktopicon,quicklaunchicon') -Wait -PassThru
    if ($process.ExitCode -ne 0) {
        throw "Suborno installer exited with code $($process.ExitCode)."
    }
}

function Assert-Shortcut {
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [Parameter(Mandatory = $true)][string]$ExpectedTarget
    )
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "Shortcut not found: $Path"
    }
    $shortcut = $shell.CreateShortcut($Path)
    if ([IO.Path]::GetFullPath($shortcut.TargetPath) -ne [IO.Path]::GetFullPath($ExpectedTarget)) {
        throw "Shortcut target is incorrect: $Path -> $($shortcut.TargetPath)"
    }
}

function Assert-StandalonePayload {
    if (-not (Test-Path -LiteralPath $installDirectory -PathType Container)) {
        throw 'Suborno installation directory was not created.'
    }

    $expectedFiles = @('LICENSE', 'README.md', 'Suborno.exe', 'SubornoStandalone.exe', 'THIRD_PARTY_NOTICES.md') | Sort-Object
    $actualFiles = @(Get-ChildItem -LiteralPath $installDirectory -Force -File |
        Where-Object { $_.Name -notmatch '^unins\d{3}\.(dat|exe)$' } |
        Sort-Object -Property Name |
        Select-Object -ExpandProperty Name)
    if (($actualFiles -join '|') -ne ($expectedFiles -join '|')) {
        throw "Unexpected Program Files payload: $($actualFiles -join ', ')"
    }

    $uninstallerExe = @(Get-ChildItem -LiteralPath $installDirectory -Force -File | Where-Object { $_.Name -match '^unins\d{3}\.exe$' })
    $uninstallerData = @(Get-ChildItem -LiteralPath $installDirectory -Force -File | Where-Object { $_.Name -match '^unins\d{3}\.dat$' })
    if ($uninstallerExe.Count -ne 1 -or $uninstallerData.Count -ne 1) {
        throw "Expected one matching Inno Setup uninstaller pair; found $($uninstallerExe.Count) exe and $($uninstallerData.Count) dat files."
    }
    if ([IO.Path]::GetFileNameWithoutExtension($uninstallerExe[0].Name) -cne [IO.Path]::GetFileNameWithoutExtension($uninstallerData[0].Name)) {
        throw 'Inno Setup uninstaller executable and data file do not match.'
    }

    $expectedDirectories = @('data', 'fonts')
    $actualDirectories = @(Get-ChildItem -LiteralPath $installDirectory -Force -Directory | Sort-Object -Property Name | Select-Object -ExpandProperty Name)
    if (($actualDirectories -join '|') -ne ($expectedDirectories -join '|')) {
        throw "Unexpected Program Files directories: $($actualDirectories -join ', ')"
    }

    foreach ($locale in @('bn', 'en')) {
        $localeFile = Join-Path $installDirectory "data\i18n\$locale\ui.json"
        if (-not (Test-Path -LiteralPath $localeFile -PathType Leaf)) {
            throw "UI localization file is missing: $localeFile"
        }
    }

    $standalone = Join-Path $installDirectory 'SubornoStandalone.exe'
    $settingsApp = Join-Path $installDirectory 'Suborno.exe'
    foreach ($executable in @($standalone, $settingsApp)) {
        if (-not (Test-Path -LiteralPath $executable -PathType Leaf)) {
            throw "Required executable is missing: $executable"
        }
    }

    $fontDirectory = Join-Path $installDirectory 'fonts'
    $fontFiles = @(Get-ChildItem -LiteralPath $fontDirectory -Filter '*.ttf' -File)
    if ($fontFiles.Count -lt 2) {
        throw "Bundled Bangla fonts were not installed: $fontDirectory"
    }

    foreach ($resourceDirectory in @('dictionaries', 'layouts', 'assets\layout-icons\layouts')) {
        $resourcePath = Join-Path $programDataDirectory $resourceDirectory
        if (-not (Test-Path -LiteralPath $resourcePath -PathType Container)) {
            throw "Shared resource directory is missing: $resourcePath"
        }
    }

    $legacyTsfDirectory = Join-Path $programDataDirectory 'components\tsf'
    if (Test-Path -LiteralPath $legacyTsfDirectory) {
        throw "The standalone installer must not deploy a TSF service: $legacyTsfDirectory"
    }
    if (Test-Path -LiteralPath $tsfClassKey) {
        throw 'The standalone installer must not register a Windows TSF language profile.'
    }

    $desktopDirectory = [Environment]::GetFolderPath('CommonDesktopDirectory')
    $startMenuDirectory = Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'Suborno'
    $quickLaunchDirectory = Join-Path $env:APPDATA 'Microsoft\Internet Explorer\Quick Launch'
    Assert-Shortcut -Path (Join-Path $desktopDirectory 'Suborno.lnk') -ExpectedTarget $standalone
    Assert-Shortcut -Path (Join-Path $startMenuDirectory 'Suborno.lnk') -ExpectedTarget $standalone
    Assert-Shortcut -Path (Join-Path $quickLaunchDirectory 'Suborno.lnk') -ExpectedTarget $standalone
}

function Assert-StandaloneStartupRegistration {
    $registered = (Get-ItemProperty -Path $startupKey -Name 'Suborno' -ErrorAction Stop).Suborno
    $expected = '"' + (Join-Path $installDirectory 'SubornoStandalone.exe') + '"'
    if ($registered -cne $expected) {
        throw "Start with Windows was not migrated to the standalone host. Actual: $registered; expected: $expected"
    }
    if (Get-ItemProperty -Path $startupKey -Name 'SubornoStandalone' -ErrorAction SilentlyContinue) {
        throw 'The legacy SubornoStandalone auto-start entry was not removed.'
    }
}

function Invoke-StartupSmokeTest {
    param([Parameter(Mandatory = $true)][string]$Executable)
    $process = Start-Process -FilePath $Executable -ArgumentList '--smoke-test' -Wait -PassThru
    if ($process.ExitCode -ne 0) {
        throw "Startup smoke test failed for '$Executable' with exit code $($process.ExitCode)."
    }
}

# Simulate an existing TSF-era installation that had Start with Windows
# enabled. The standalone installer must preserve the preference but retarget
# it from Suborno.exe to SubornoStandalone.exe.
New-Item -Path $startupKey -Force | Out-Null
$legacyStartupCommand = '"' + (Join-Path $installDirectory 'Suborno.exe') + '" --startup'
Set-ItemProperty -Path $startupKey -Name 'Suborno' -Value $legacyStartupCommand

Invoke-SubornoSetup
Assert-StandalonePayload
Assert-StandaloneStartupRegistration

$standalone = Join-Path $installDirectory 'SubornoStandalone.exe'
$settingsApp = Join-Path $installDirectory 'Suborno.exe'
Invoke-StartupSmokeTest -Executable $settingsApp
Invoke-StartupSmokeTest -Executable $standalone

# Reinstall from the legacy standalone helper's per-user Run value. It
# must migrate that entry too and must not leave two hosts launching at sign-in.
Remove-ItemProperty -Path $startupKey -Name 'Suborno' -ErrorAction Stop
$legacyHelperCommand = '"' + (Join-Path $env:LOCALAPPDATA 'Suborno\bin\SubornoStandalone.exe') + '"'
Set-ItemProperty -Path $startupKey -Name 'SubornoStandalone' -Value $legacyHelperCommand
Invoke-SubornoSetup
Assert-StandalonePayload
Assert-StandaloneStartupRegistration

$uninstaller = @(Get-ChildItem -LiteralPath $installDirectory -Force -File | Where-Object { $_.Name -match '^unins\d{3}\.exe$' })
if ($uninstaller.Count -ne 1) {
    throw "Expected one Suborno uninstaller; found $($uninstaller.Count)."
}
$uninstallLog = Join-Path $PWD 'verify-evidence\uninstall-standalone.log'
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $uninstallLog) | Out-Null
$uninstall = Start-Process -FilePath $uninstaller[0].FullName -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=$uninstallLog") -Wait -PassThru
if ($uninstall.ExitCode -ne 0) {
    $tail = if (Test-Path -LiteralPath $uninstallLog) {
        (Get-Content -LiteralPath $uninstallLog -Tail 40) -join [Environment]::NewLine
    } else {
        'Inno Setup did not create the uninstall log.'
    }
    throw "Suborno uninstall failed with exit code $($uninstall.ExitCode). $tail"
}

if (Test-Path -LiteralPath $installDirectory) {
    throw 'Suborno Program Files directory remains after uninstall.'
}
if (Test-Path -LiteralPath $programDataDirectory) {
    $remaining = @(Get-ChildItem -LiteralPath $programDataDirectory -Force -Recurse)
    if ($remaining.Count -gt 0) {
        throw "Suborno shared files remain after uninstall: $($remaining.FullName -join ', ')"
    }
    Remove-Item -LiteralPath $programDataDirectory -Force
}
if (Get-ItemProperty -Path $startupKey -Name 'Suborno' -ErrorAction SilentlyContinue) {
    throw 'Suborno sign-in startup entry remains after uninstall.'
}
if (Test-Path -LiteralPath $tsfClassKey) {
    throw 'A Suborno TSF COM registration remains after standalone uninstall.'
}
if (-not (Test-Path -LiteralPath (Join-Path $userDataDirectory 'layouts') -PathType Container)) {
    throw 'Per-user settings and dictionary data were not preserved after uninstall.'
}

Write-Host 'PASS: standalone-only install, settings shell, bundled fonts, startup, upgrade, and uninstall.'
Write-Host 'PASS: production installer deploys no TSF DLL or TSF language-profile registration.'
