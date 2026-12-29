# Junta las licencias de las librerías que van dentro del .exe.
# Uso (en esta carpeta, después de "cargo build --release"):
#   powershell -ExecutionPolicy Bypass -File .\licencias.ps1
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE ".cargo" }
$lista = cargo tree --target x86_64-pc-windows-msvc -e normal --prefix none --format "{p}|{l}"
if ($LASTEXITCODE -ne 0) { throw "cargo tree fallo" }

$texto = New-Object System.Text.StringBuilder
$faltan = @()
$revisar = @()
$vistos = @{}
foreach ($linea in $lista) {
    if ($linea -notmatch '^(\S+) v(\S+).*\|(.*)$') { continue }
    $nombre = $Matches[1]; $version = $Matches[2]
    $licencia = $Matches[3] -replace ' \(\*\)$', ''
    $clave = "$nombre-$version"
    if ($nombre -eq "droidmic-windows" -or $vistos[$clave]) { continue }
    $vistos[$clave] = $true
    if ($licencia -match 'GPL|MPL|CDDL|EPL' -or -not $licencia) { $revisar += "$clave ($licencia)" }
    [void]$texto.AppendLine(("=" * 70))
    [void]$texto.AppendLine("$nombre $version - $licencia")
    $carpeta = Get-Item (Join-Path $cargoHome "registry\src\*\$clave") -ErrorAction SilentlyContinue | Select-Object -First 1
    $archivos = @()
    if ($carpeta) {
        $archivos = @(Get-ChildItem $carpeta.FullName -Recurse -File | Where-Object {
            $_.Name -match '^(LICEN[CS]E|COPYING|COPYRIGHT|NOTICE|UNLICENSE|OFL|UFL)' -or
            ($_.Directory.Name -eq "fonts" -and $_.Extension -eq ".txt")
        })
    }
    if ($archivos.Count -eq 0) { $faltan += "$clave ($licencia)" }
    foreach ($archivo in $archivos) {
        [void]$texto.AppendLine("--- $($archivo.Name)")
        [void]$texto.AppendLine((Get-Content $archivo.FullName -Raw -Encoding UTF8))
    }
}
if ($vistos.Count -eq 0) { throw "No se encontro ninguna libreria" }
Set-Content -Path "THIRD_PARTY_LICENSES.txt" -Value $texto.ToString() -Encoding UTF8
Write-Host "Listo: THIRD_PARTY_LICENSES.txt con $($vistos.Count) librerias."
if ($faltan) { Write-Host "`nSin archivo de licencia incluido (revisar):"; $faltan | ForEach-Object { Write-Host "  $_" } }
if ($revisar) { Write-Host "`nLicencias con condiciones extra (revisar antes de publicar):"; $revisar | ForEach-Object { Write-Host "  $_" } }
