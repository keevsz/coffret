# Instala, abre, actualiza y desinstala el programa, y comprueba que la bóveda
# sigue igual. Solo para los equipos de GitHub: usa las carpetas de verdad.
param([Parameter(Mandatory)] [string] $Setup)
$ErrorActionPreference = "Stop"
if (-not $env:GITHUB_ACTIONS) { throw "Solo en GitHub: en tu equipo tocaría la instalación de verdad" }

$exe = "$env:LOCALAPPDATA\Coffret\Coffret.exe"
$menu = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Coffret.lnk"
$run = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$installed = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Coffret"
$vault = "$env:USERPROFILE\Vault\personal.vault"

function Check([bool] $passed, [string] $what) {
    if (-not $passed) { throw "FALLO: $what" }
    Write-Host "bien  $what"
}
function Invoke-Setup([string] $file) {
    $process = Start-Process $file -ArgumentList "/S" -PassThru
    if (-not $process.WaitForExit(120000)) { throw "$file no termina" }
    Check ($process.ExitCode -eq 0) "$(Split-Path $file -Leaf) termina bien"
}

New-Item -ItemType Directory -Force (Split-Path $vault) | Out-Null
Set-Content $vault "no es una bóveda, pero nadie debe tocarla"
$before = (Get-FileHash $vault).Hash

Invoke-Setup $Setup
Check (Test-Path $exe) "el programa está en su carpeta"
Check (Test-Path $menu) "y en el menú Inicio"
Check ((Get-ItemProperty $installed).Publisher -eq "keevsz") "Windows lo tiene en su lista"

$app = Start-Process $exe -PassThru
Start-Sleep 8
Check (-not $app.HasExited) "se abre"
Stop-Process -Id $app.Id
$app.WaitForExit()

Set-ItemProperty $run Coffret "`"$exe`" --background"
Invoke-Setup $Setup
Check ((Get-ItemProperty $run).Coffret -like "*Coffret.exe*") "actualizar conserva el arranque con Windows"

Invoke-Setup "$env:LOCALAPPDATA\Coffret\uninstall.exe"
# El desinstalador sigue desde una copia temporal cuando el primero ya ha terminado.
for ($i = 0; $i -lt 60 -and (Test-Path $installed); $i++) { Start-Sleep -Milliseconds 500 }
Start-Sleep 2
Check (-not (Test-Path $exe)) "desinstalar quita el programa"
Check (-not (Test-Path $menu)) "y el menú Inicio"
Check (-not (Get-ItemProperty $run).Coffret) "y el arranque con Windows"
Check ((Get-FileHash $vault).Hash -eq $before) "pero no toca la bóveda"
