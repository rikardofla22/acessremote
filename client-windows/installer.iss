; Script Inno Setup para gerar o instalador do Access Remote Client
; Requer Inno Setup 6+ (https://jrsoftware.org/isinfo.php)

[Setup]
AppName=Access Remote
AppVersion=0.1.0
AppPublisher=Access Remote Team
DefaultDirName={localappdata}\AccessRemote
DefaultGroupName=Access Remote
OutputDir=target\installer
OutputBaseFilename=AccessRemoteSetup
Compression=lzma2
SolidCompression=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "target\release\access-remote-client.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Access Remote"; Filename: "{app}\access-remote-client.exe"
Name: "{autodesktop}\Access Remote"; Filename: "{app}\access-remote-client.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\access-remote-client.exe"; Description: "{cm:LaunchProgram,Access Remote}"; Flags: nowait postinstall skipifsilent
