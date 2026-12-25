; Instalador do Windows. ISCC /DVersao=1.0.0 /DPrograma=C:\...\farol-de-lata.exe /DAutor=quem /O<saída> instalador\windows.iss
; Instala só para quem está usando, por isso não pede senha de administrador.
#define Nome "Farol de Lata"
; Atalho é nome de arquivo: não aceita dois-pontos nem interrogação.
#define Atalho StringChange(StringChange(Nome, ":", ""), "?", "")
#ifndef Autor
  #define Autor Nome
#endif

[Setup]
; O número é só deste jogo e não muda de uma versão para a outra: é por ele que o Windows sabe que é o mesmo.
AppId={{57EE3EFB-0094-411D-92C4-58ED6708A101}
AppName={#Nome}
AppVersion={#Versao}
AppVerName={#Nome} {#Versao}
AppPublisher={#Autor}
VersionInfoVersion={#Versao}
DefaultDirName={autopf}\farol-de-lata
PrivilegesRequired=lowest
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=..\crates\jogo\icone.ico
UninstallDisplayIcon={app}\farol-de-lata.exe
OutputBaseFilename=farol-de-lata-{#Versao}-windows
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "atalho"; Description: "{cm:CreateDesktopIcon}"

[Files]
Source: "{#Programa}"; DestDir: "{app}"; DestName: "farol-de-lata.exe"; Flags: ignoreversion
Source: "LICENCAS.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#Atalho}"; Filename: "{app}\farol-de-lata.exe"
Name: "{autodesktop}\{#Atalho}"; Filename: "{app}\farol-de-lata.exe"; Tasks: atalho

[Run]
Filename: "{app}\farol-de-lata.exe"; Description: "{cm:LaunchProgram,{#StringChange(Nome, ',', '%2c')}}"; Flags: nowait postinstall skipifsilent

; Sai o que o jogo refaz sozinho. A partida fica, para o dia em que a pessoa instalar de novo.
[UninstallDelete]
Type: filesandordirs; Name: "{app}\dados\acervo"
Type: files; Name: "{app}\dados\tex*.bin"
Type: files; Name: "{app}\dados\.aberto"
Type: dirifempty; Name: "{app}\dados"
Type: dirifempty; Name: "{app}"
