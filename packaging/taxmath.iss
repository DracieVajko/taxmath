; Inštalátor pre Windows (Inno Setup 6).
; Inštaluje iba pre aktuálneho používateľa, bez práv správcu, takže funguje aj
; aktualizácia z aplikácie. Použitie: iscc /DVersion=0.4.0 /DSource=stage\TaxMath packaging\taxmath.iss

#ifndef Version
  #error Chýba /DVersion=...
#endif
#ifndef Source
  #define Source "..\stage\TaxMath"
#endif

[Setup]
AppId={{6B0F5C1E-7D43-4B8E-9C3A-2F4D8E1A7B90}
AppName=TaxMath
AppVersion={#Version}
AppPublisher=DracieVajko
AppPublisherURL=https://github.com/DracieVajko/taxmath
AppSupportURL=https://github.com/DracieVajko/taxmath/issues
AppUpdatesURL=https://github.com/DracieVajko/taxmath/releases
DefaultDirName={localappdata}\Programs\TaxMath
DefaultGroupName=TaxMath
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile={#Source}\LICENSE
SetupIconFile=taxmath.ico
UninstallDisplayIcon={app}\taxmath.exe
OutputDir=..
OutputBaseFilename=TaxMath-windows-x64-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "sk"; MessagesFile: "compiler:Languages\Slovak.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#Source}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\TaxMath"; Filename: "{app}\taxmath.exe"
Name: "{autodesktop}\TaxMath"; Filename: "{app}\taxmath.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\taxmath.exe"; Description: "{cm:LaunchProgram,TaxMath}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Iba dočasné súbory aktualizácie v priečinku programu; projekty a nastavenia používateľa ostanú.
Type: filesandordirs; Name: "{app}\.taxmath-update"
