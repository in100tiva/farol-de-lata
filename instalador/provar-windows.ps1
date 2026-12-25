# Prova o instalador num Windows descartável, sem placa de vídeo: instala, fotografa, abre a janela e desinstala.
# instalador\provar-windows.ps1 <instalador.exe> <pasta das provas>
param([Parameter(Mandatory)][string]$Instalador, [Parameter(Mandatory)][string]$Provas)
$ErrorActionPreference = 'Stop'
function Invoke-Programa($Arquivo, $Opcoes) {
    $p = Start-Process $Arquivo $Opcoes -Wait -PassThru
    if ($p.ExitCode) { throw "$Arquivo saiu com o código $($p.ExitCode)" }
}
function Save-Tela($Nome) {
    $t = [Windows.Forms.Screen]::PrimaryScreen.Bounds
    $f = [Drawing.Bitmap]::new($t.Width, $t.Height)
    [Drawing.Graphics]::FromImage($f).CopyFromScreen(0, 0, 0, 0, $f.Size)
    $f.Save("$Provas\$Nome.png")
}
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$Provas = (New-Item -ItemType Directory -Force $Provas).FullName
$app = "$env:LOCALAPPDATA\Programs\farol-de-lata"
$nome = "Farol de Lata" -replace '[:?]'
$atalhos = 'Programs', 'Desktop' | ForEach-Object { "$([Environment]::GetFolderPath($_))\$nome.lnk" }

Invoke-Programa $Instalador "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LOG=`"$Provas\instalar.txt`""
$atalhos + "$app\farol-de-lata.exe" + "$app\LICENCAS.txt" | ForEach-Object { if (-not (Test-Path $_)) { throw "faltou $_" } }
# O programa não pode depender de biblioteca que só existe em máquina de programador.
if ([IO.File]::ReadAllText("$app\farol-de-lata.exe", [Text.Encoding]::Latin1) -match 'VCRUNTIME140|libgcc_s|libstdc') { throw "o programa pede $($Matches[0])" }

$env:ACEITA_PLACA_SIMULADA = 1
Invoke-Programa "$app\farol-de-lata.exe" "--foto `"$Provas\cena.png`" --tam 960x540"
$jogo = Start-Process "$app\farol-de-lata.exe" -PassThru
Start-Sleep 90
Save-Tela titulo
if ($jogo.HasExited) { throw 'o jogo fechou sozinho' }
[void]$jogo.CloseMainWindow()
if (-not $jogo.WaitForExit(60000)) { throw 'o jogo não fechou' }
Get-ChildItem "$app\dados" -Recurse | Format-Table Length, Name | Out-String

# Uma partida guardada tem que sobreviver à desinstalação.
Set-Content "$app\dados\partida.json" '{}'
Invoke-Programa "$app\unins000.exe" '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
$atalhos + "$app\farol-de-lata.exe" + "$app\dados\acervo" | ForEach-Object { if (Test-Path $_) { throw "sobrou $_" } }
if (-not (Test-Path "$app\dados\partida.json")) { throw 'a desinstalação apagou a partida do jogador' }
