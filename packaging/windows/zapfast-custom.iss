; Installer for this fork's own builds, made by windows-build.yml with Inno Setup 6:
;
;   iscc /DVersion=0.22.1 /DBuild=12 /DBinary=...\zapfast.exe /DOutputDir=dist ^
;        packaging\windows\zapfast-custom.iss
;
; It has its own AppId and ships no zapfast-installer.txt, so official updates
; never replace this copy.
; Chats and settings are kept elsewhere and are left alone by the uninstaller.
#if !Defined(Version) || !Defined(Build) || !Defined(Binary) || !Defined(OutputDir)
  #error Version, Build, Binary and OutputDir must be defined on the ISCC command line
#endif

[Setup]
; Never change: this is how Windows tells an update from a new program.
AppId={{7C0B6B2E-52F4-4B0E-9C57-3E1D8A6F2C41}
AppName=ZapFast
AppVersion={#Version} custom {#Build}
AppVerName=ZapFast
AppPublisher=maxcodl
AppPublisherURL=https://github.com/maxcodl/zapfast
DefaultDirName={localappdata}\Programs\ZapFast-custom
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#OutputDir}
OutputBaseFilename=ZapFast-custom-{#Build}-setup
SetupIconFile=zapfast.ico
UninstallDisplayIcon={app}\zapfast.exe
UninstallDisplayName=ZapFast
Compression=lzma2/fast
WizardStyle=modern
CloseApplications=yes
RestartApplications=no

[Files]
Source: "{#Binary}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\THIRD-PARTY-NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion

[InstallDelete]
Type: files; Name: "{autoprograms}\ZapFast (custom).lnk"

[Icons]
Name: "{autoprograms}\ZapFast"; Filename: "{app}\zapfast.exe"; WorkingDir: "{app}"; AppUserModelID: "me.paolino.zapfast"

[Registry]
; The app writes its own start-at-login entry; take it away on uninstall.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "ZapFast"; Flags: uninsdeletevalue dontcreatekey

[Run]
Filename: "{app}\zapfast.exe"; Description: "Launch ZapFast"; Flags: nowait postinstall skipifsilent
