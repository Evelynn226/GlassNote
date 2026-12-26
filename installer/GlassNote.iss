#define Version "0.4.0"
#define Homepage "https://github.com/Evelynn226/GlassNote"
[Setup]
AppId={{E18EA87A-FF74-4340-927D-F8CE027CFA11}
AppName=GlassNote
AppVersion={#Version}
AppPublisher=Evelynn226
AppPublisherURL={#Homepage}
AppUpdatesURL={#Homepage}/releases
VersionInfoVersion={#Version}.0
DefaultDirName={localappdata}\Programs\GlassNote
DisableDirPage=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
WizardStyle=modern
SetupIconFile=..\assets\app.ico
UninstallDisplayIcon={app}\GlassNote.exe
OutputDir=..\dist
OutputBaseFilename=GlassNote-{#Version}-Setup-x64
Compression=lzma2
SolidCompression=yes
CloseApplications=yes
RestartApplications=no
ChangesAssociations=yes

[Languages]
Name: "zhcn"; MessagesFile: "compiler:Default.isl,ChineseSimplified.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "..\target\release\GlassNote.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\GUIDE.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\GlassNote"; Filename: "{app}\GlassNote.exe"
Name: "{userdesktop}\GlassNote"; Filename: "{app}\GlassNote.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\GlassNote.exe"; Description: "{cm:LaunchProgram,GlassNote}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\GlassNote.exe"; Parameters: "--uninstall-integration"; Flags: runhidden waituntilterminated skipifdoesntexist; RunOnceId: "GlassNoteCleanup"
