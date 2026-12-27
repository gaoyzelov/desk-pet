#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

#define AppName "DeskPet"
#define AppVersion4 AppVersion + ".0"
#define StageDir AddBackslash(SourcePath) + "..\dist\DeskPet-v" + AppVersion + "-stage"
#define OutputDir AddBackslash(SourcePath) + "..\dist"

[Setup]
AppId={{E8D5B610-882C-41AA-BA91-5CCB1390F139}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=gaozelov
AppPublisherURL=https://github.com/gaoyzelov/desk-pet
AppSupportURL=https://github.com/gaoyzelov/desk-pet/issues
AppUpdatesURL=https://github.com/gaoyzelov/desk-pet/releases
AppCopyright=Copyright (c) 2026 gaozelov
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
DisableWelcomePage=no
DisableDirPage=no
AllowNoIcons=yes
PrivilegesRequired=lowest
OutputDir={#OutputDir}
OutputBaseFilename=DeskPet-v{#AppVersion}-setup-x64
SetupIconFile=..\assets\icon.ico
WizardImageFile=wizard-large-100.bmp,wizard-large-200.bmp
WizardSmallImageFile=wizard-small-100.bmp,wizard-small-200.bmp
UninstallDisplayIcon={app}\DeskPet.exe
UninstallDisplayName={#AppName}
LicenseFile=..\LICENSE
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19044
AppMutex=Local\desk-pet-singleton
CloseApplications=yes
RestartApplications=no
VersionInfoVersion={#AppVersion4}
VersionInfoCompany=gaozelov
VersionInfoDescription={#AppName} Setup
VersionInfoProductName={#AppName}
VersionInfoProductVersion={#AppVersion4}
VersionInfoOriginalFileName=DeskPet-v{#AppVersion}-setup-x64.exe

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "chinesesimplified"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"

[CustomMessages]
english.TasksPageTitle=Additional tasks
chinesesimplified.TasksPageTitle=附加任务
english.TasksPageDesc=Choose optional shortcuts and startup behaviour.
chinesesimplified.TasksPageDesc=选择需要的快捷方式和启动行为。
english.CreateDesktopShortcut=Create a desktop shortcut
chinesesimplified.CreateDesktopShortcut=创建桌面快捷方式
english.StartWithWindows=Start DeskPet when I sign in
chinesesimplified.StartWithWindows=登录时自动启动 DeskPet

[Files]
Source: "{#StageDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\DeskPet.exe"; WorkingDir: "{app}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\DeskPet.exe"; WorkingDir: "{app}"; Check: WantDesktopShortcut

[Run]
Filename: "{app}\DeskPet.exe"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent
; The normal installer still lets the user choose. Only an explicitly
; confirmed in-app upgrade should relaunch in silent mode.
Filename: "{app}\DeskPet.exe"; WorkingDir: "{app}"; Flags: nowait runasoriginaluser; Check: IsDeskPetUpdate

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "desk-pet"; Flags: uninsdeletevalue

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';

var
  TasksPage: TWizardPage;
  DesktopCheck: TNewCheckBox;
  AutostartCheck: TNewCheckBox;

function IsDeskPetUpdate: Boolean;
begin
  Result := WizardSilent and (ExpandConstant('{param:DESKPETUPDATE|0}') = '1');
end;

function DesktopShortcutPath: String;
begin
  Result := ExpandConstant('{autodesktop}\{#AppName}.lnk');
end;

function WantDesktopShortcut: Boolean;
begin
  Result := DesktopCheck.Checked;
end;

procedure InitializeWizard;
var
  Existing: String;
begin
  // A custom page avoids the platform checkbox glyph clipping seen in the
  // standard task list control on some DPI/theme combinations.
  TasksPage := CreateCustomPage(
    wpSelectTasks,
    ExpandConstant('{cm:TasksPageTitle}'),
    ExpandConstant('{cm:TasksPageDesc}'));

  DesktopCheck := TNewCheckBox.Create(TasksPage);
  DesktopCheck.Parent := TasksPage.Surface;
  DesktopCheck.Left := ScaleX(0);
  DesktopCheck.Top := ScaleY(4);
  DesktopCheck.Width := TasksPage.SurfaceWidth;
  DesktopCheck.Height := ScaleY(17);
  DesktopCheck.Caption := ExpandConstant('{cm:CreateDesktopShortcut}');
  DesktopCheck.Checked := FileExists(DesktopShortcutPath);

  AutostartCheck := TNewCheckBox.Create(TasksPage);
  AutostartCheck.Parent := TasksPage.Surface;
  AutostartCheck.Left := ScaleX(0);
  AutostartCheck.Top := ScaleY(32);
  AutostartCheck.Width := TasksPage.SurfaceWidth;
  AutostartCheck.Height := ScaleY(17);
  AutostartCheck.Caption := ExpandConstant('{cm:StartWithWindows}');
  AutostartCheck.Checked := RegQueryStringValue(HKCU, RunKey, 'desk-pet', Existing);
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := PageID = wpSelectTasks;
end;

function InitializeUninstall(): Boolean;
begin
  Result := True;
  if CheckForMutexes('Local\desk-pet-singleton') then
  begin
    MsgBox(FmtMessage(SetupMessage(msgUninstallAppRunningError), ['{#AppName}']), mbError, MB_OK);
    Result := False;
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    if not DesktopCheck.Checked then
      DeleteFile(DesktopShortcutPath);
    if AutostartCheck.Checked then
      RegWriteStringValue(HKCU, RunKey, 'desk-pet',
        '"' + ExpandConstant('{app}\DeskPet.exe') + '"')
    else
      RegDeleteValue(HKCU, RunKey, 'desk-pet');
  end;
end;
