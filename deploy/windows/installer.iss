; Inno Setup 6 source; compile only after a successful release build and tests.
#define AppName "AI Book Translator"
#define AppVersion "0.9.5"
[Setup]
AppId=AI.Book.Translator.Desktop
AppName={#AppName}
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\AI Book Translator
DefaultGroupName={#AppName}
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
UninstallDisplayIcon={app}\translator-desktop.exe
OutputDir=..\..\dist
OutputBaseFilename=AI-Book-Translator-0.9.5-win-x64-setup
Compression=lzma2
SolidCompression=yes
CloseApplications=yes
RestartApplications=no
[Files]
Source: "..\..\dist\windows-staging\translator-desktop.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\ai-book-translator.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\installed.marker"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\DEPLOYMENT.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\SECURITY.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\third-party-notices\vendor\*"; DestDir: "{app}\third-party-notices\vendor"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\..\dist\windows-staging\third-party-notices\README.md"; DestDir: "{app}\third-party-notices"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\third-party-notices\fira-sans-4.203\README.md"; DestDir: "{app}\third-party-notices\fira-sans-4.203"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\third-party-notices\fira-sans-4.203\OFL-1.1.txt"; DestDir: "{app}\third-party-notices\fira-sans-4.203"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\third-party-notices\webpki-roots-1.0.12\CDLA-Permissive-2.0.txt"; DestDir: "{app}\third-party-notices\webpki-roots-1.0.12"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\native\pdfium.dll"; DestDir: "{app}\native"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\..\dist\windows-staging\third-party-notices\abt-ui-icons\README.md"; DestDir: "{app}\third-party-notices\abt-ui-icons"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\third-party-notices\abt-ui-icons\provenance.json"; DestDir: "{app}\third-party-notices\abt-ui-icons"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\third-party-notices\abt-ui-icons\LUCIDE-ISC.txt"; DestDir: "{app}\third-party-notices\abt-ui-icons"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\third-party-notices\abt-ui-icons\FEATHER-MIT.txt"; DestDir: "{app}\third-party-notices\abt-ui-icons"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\third-party-notices\abt-ui-icons\ICED-MIT.txt"; DestDir: "{app}\third-party-notices\abt-ui-icons"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\third-party-notices\abt-ui-icons\FEATHER-FORK-MIT-2017.txt"; DestDir: "{app}\third-party-notices\abt-ui-icons"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\third-party-notices\abt-ui-icons\FEATHERITY-ISC-2020.txt"; DestDir: "{app}\third-party-notices\abt-ui-icons"; Flags: ignoreversion
Source: "..\..\dist\windows-staging\third-party-notices\abt-ui-icons\LUCIDE-ISC-2020.txt"; DestDir: "{app}\third-party-notices\abt-ui-icons"; Flags: ignoreversion
[Icons]
Name: "{group}\AI Book Translator"; Filename: "{app}\translator-desktop.exe"; WorkingDir: "{app}"
[Run]
Filename: "{app}\translator-desktop.exe"; Description: "Launch AI Book Translator"; Flags: nowait postinstall skipifsilent
; Data is stored separately under LocalAppData/AI Book Translator/data. Never delete user data in uninstall.
