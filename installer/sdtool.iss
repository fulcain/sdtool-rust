#ifndef AppVersion
  #define AppVersion "3.0.0"
#endif

[Setup]
AppId={{A12E41B3-7DBB-4C25-B698-DA35730151A7}
AppName=SD Tool
AppVersion={#AppVersion}
AppPublisher=Xylum (original developer) and @fulcain (Rust version maintainer)
DefaultDirName={localappdata}\Programs\SD Tool
DefaultGroupName=SD Tool
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
OutputDir=..\dist
OutputBaseFilename=sdtool-setup
UninstallDisplayIcon={app}\sdtool.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: unchecked

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\sdtool.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\SD Tool"; Filename: "{app}\sdtool.exe"
Name: "{autodesktop}\SD Tool"; Filename: "{app}\sdtool.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\sdtool.exe"; Description: "Launch SD Tool"; Flags: nowait postinstall skipifsilent
