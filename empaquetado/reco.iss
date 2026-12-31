[Setup]
AppId={{6B1C2E0E-6F0C-4C5B-9C53-7E0D1B7A52C4}
AppName=Reco
AppVersion=0.5.4
AppPublisher=Reco (version modificada)
AppPublisherURL=https://github.com/esnuqui-commits/video-stitcher
DefaultDirName={autopf}\Reco
DefaultGroupName=Reco
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\salida
OutputBaseFilename=Reco-Windows
Compression=lzma2
SolidCompression=yes
LicenseFile=..\LICENSE
UninstallDisplayIcon={app}\reco-gui.exe

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[Files]
Source: "..\reco-windows\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{group}\Reco"; Filename: "{app}\reco-gui.exe"
Name: "{autodesktop}\Reco"; Filename: "{app}\reco-gui.exe"

[Run]
Filename: "{app}\reco-gui.exe"; Description: "Abrir Reco"; Flags: nowait postinstall skipifsilent
