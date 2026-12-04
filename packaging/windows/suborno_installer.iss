#define MyAppName "Suborno"
#define MyAppVersion "0.2.0"
#define MyAppPublisher "Suborno Project"
#define MyAppId "B759A4B4-5A9E-4A4B-8B54-6C0A2D9E66F1"

[Setup]
AppId={{{#MyAppId}}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\\Suborno
DefaultGroupName={#MyAppName}
UninstallDisplayName={#MyAppName}
UninstallDisplayIcon={app}\\Suborno.exe
OutputDir=Output
OutputBaseFilename=Suborno-Setup-x64
SetupIconFile=..\\..\\src\\platform\\windows\\resources\\suborno.ico
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
Uninstallable=yes
CloseApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Files]
Source: "..\\..\\target\\x86_64-pc-windows-msvc\\release\\Suborno.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\\..\\target\\x86_64-pc-windows-msvc\\release\\SubornoTsf.dll"; DestDir: "{app}"; Flags: ignoreversion 64bit uninsrestartdelete
Source: "..\\..\\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\\Suborno"; Filename: "{app}\\Suborno.exe"; WorkingDir: "{app}"
Name: "{group}\\Uninstall Suborno"; Filename: "{uninstallexe}"
Name: "{autodesktop}\\Suborno"; Filename: "{app}\\Suborno.exe"; WorkingDir: "{app}"

[Run]
Filename: "{sys}\\regsvr32.exe"; Parameters: "/s ""{app}\\SubornoTsf.dll"""; StatusMsg: "Registering Suborno Windows Text Service..."; Flags: runhidden waituntilterminated
Filename: "{app}\\Suborno.exe"; Description: "Launch Suborno"; Flags: postinstall nowait skipifsilent

[UninstallRun]
Filename: "{sys}\\regsvr32.exe"; Parameters: "/s /u ""{app}\\SubornoTsf.dll"""; StatusMsg: "Unregistering Suborno Windows Text Service..."; RunOnceId: "UnregisterSubornoTsf"; Flags: runhidden waituntilterminated

[UninstallDelete]
Type: filesandordirs; Name: "{app}"
