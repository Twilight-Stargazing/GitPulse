; =====================================================================
; GitPulse - Script Inno Setup 7 (tạo bộ cài GitPulse-Setup-<version>.exe)
; Chạy tự động bởi build.bat. Có thể chạy riêng:
;   "D:\file\Inno Setup 7\ISCC.exe" installer\setup.iss
; =====================================================================

#define MyAppName "GitPulse"
#ifndef MyAppVersion
  #define MyAppVersion "0.1.0"
#endif
#define MyAppPublisher "GitPulse"
#define MyAppExeName "gitpulse.exe"
; AppId cố định - dùng chung với hằng APP_ID trong src-tauri/src/main.rs
#define MyAppId "8F3C1A72-4B6E-4D9A-9C51-7E2B0A5D6F13"

[Setup]
; Dấu {{ là cách Inno viết GUID mở đầu bằng "{"
AppId={{8F3C1A72-4B6E-4D9A-9C51-7E2B0A5D6F13}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\GitPulse
DefaultGroupName=GitPulse
DisableProgramGroupPage=yes
; Cài cho người dùng hiện tại, KHÔNG cần quyền admin
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\dist
OutputBaseFilename=GitPulse-Setup-{#MyAppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\{#MyAppExeName}
SetupIconFile=..\src-tauri\icons\icon.ico

; ===== NGÔN NGỮ =====
; Máy này KHÔNG có Vietnamese.isl trong Inno Setup 7 nên dùng tiếng Anh.
; Nếu bạn có sẵn Vietnamese.isl, bỏ chú thích dòng dưới và thêm vào [Languages].
[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
; Name: "vietnamese"; MessagesFile: "compiler:Languages\Vietnamese.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Additional icons:"

[Files]
Source: "..\src-tauri\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName}"; Flags: nowait postinstall skipifsilent
