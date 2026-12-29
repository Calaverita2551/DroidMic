; Instalador de DroidMic. Abrir con Inno Setup 6.3 o más nuevo y presionar Compile.
; Antes hay que compilar la app:  cargo build --release
; y juntar las licencias:        powershell -ExecutionPolicy Bypass -File .\licencias.ps1

#define Nombre "DroidMic"
#define Version "0.2.0"
#define Exe "droidmic-windows.exe"

[Setup]
AppId={{8C1F4E2A-6B7D-4F0A-9C3E-2D5A7B91E4C6}
AppName={#Nombre}
AppVersion={#Version}
DefaultDirName={autopf}\{#Nombre}
DisableProgramGroupPage=yes
OutputDir=instalador
OutputBaseFilename=DroidMic-Setup-{#Version}
SetupIconFile=assets\droidmic.ico
UninstallDisplayIcon={app}\{#Exe}
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; Permisos de administrador para poder abrir el puerto en el firewall.
PrivilegesRequired=admin
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
es.VbCable=Abrir la página de VB-CABLE (necesario si no lo tienes). Es de VB-Audio y es donationware.
en.VbCable=Open the VB-CABLE page (required if you don't have it). By VB-Audio, donationware.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "target\release\{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "AVISOS.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "THIRD_PARTY_LICENSES.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#Nombre}"; Filename: "{app}\{#Exe}"
Name: "{autodesktop}\{#Nombre}"; Filename: "{app}\{#Exe}"; Tasks: desktopicon

[Run]
; Deja que el teléfono llegue a la app por la red local.
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""{#Nombre}"""; Flags: runhidden
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""{#Nombre}"" dir=in action=allow protocol=UDP localport=50005,50006 program=""{app}\{#Exe}"" profile=private,public remoteip=localsubnet"; Flags: runhidden
Filename: "https://vb-audio.com/Cable/"; Description: "{cm:VbCable}"; Flags: shellexec postinstall skipifsilent unchecked
Filename: "{app}\{#Exe}"; Description: "{cm:LaunchProgram,{#Nombre}}"; Flags: nowait postinstall skipifsilent runasoriginaluser

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/F /IM {#Exe}"; Flags: runhidden; RunOnceId: "Cerrar"
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""{#Nombre}"""; Flags: runhidden; RunOnceId: "Firewall"
