# Maakt een MSIX-pakket van Observer voor de Microsoft Store, of registreert het lokaal om te testen.
# Uitleg: docs/MICROSOFT-STORE.md
#
# Lokaal testen (Windows, Ontwikkelaarsmodus aan, na "npm run tauri build"):
#   powershell -ExecutionPolicy Bypass -File scripts\build-msix.ps1 -Register
# Pakket voor de Store (dat doet de release-workflow ook):
#   powershell -ExecutionPolicy Bypass -File scripts\build-msix.ps1 -IdentityName "..." -Publisher "CN=..." -PublisherDisplayName "..."
param(
  [string]$Exe = '',
  [string]$IdentityName = 'CBNO.Observer.Test',
  [string]$Publisher = 'CN=Observer Test',
  [string]$PublisherDisplayName = 'CBNO',
  [string]$DisplayName = '',
  [string]$OutDir = '',
  [switch]$Register
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
# Waar Cargo bouwt: vraag het aan Cargo zelf, want CARGO_TARGET_DIR of een config kan de map verleggen.
$targetDir = $null
try {
  $meta = cargo metadata --format-version 1 --no-deps --manifest-path (Join-Path $root 'Cargo.toml') 2>$null | ConvertFrom-Json
  $targetDir = $meta.target_directory
} catch { }
if (-not $targetDir) { $targetDir = Join-Path $root 'target' }
if (-not $Exe) { $Exe = Join-Path $targetDir 'release\observer.exe' }
if (-not $OutDir) { $OutDir = Join-Path $targetDir 'msix' }
# Het testpakket heet anders in het Startmenu, zodat je het niet verwart met de gewone installatie.
if (-not $DisplayName) { $DisplayName = if ($IdentityName -eq 'CBNO.Observer.Test') { 'Observer (test)' } else { 'Observer' } }
if (-not (Test-Path -LiteralPath $Exe)) { throw "Geen app gevonden op $Exe. Bouw eerst met: npm run tauri build" }
$built = (Get-Item -LiteralPath $Exe).LastWriteTime
Write-Host "App: $Exe (gebouwd op $built)"
$source = (Get-Item -LiteralPath (Join-Path $root 'src-tauri\src\lib.rs')).LastWriteTime
if ($built -lt $source) { throw "Deze app is ouder dan de broncode (lib.rs van $source). Bouw eerst opnieuw met: npm run tauri build" }

# Versie uit tauri.conf.json, met vier delen zoals MSIX het wil: 0.2.1 wordt 0.2.1.0.
$conf = Get-Content -Raw (Join-Path $root 'src-tauri\tauri.conf.json') | ConvertFrom-Json
$parts = $conf.version -split '[.+-]'
$version = '{0}.{1}.{2}.0' -f $parts[0], $parts[1], $parts[2]

# Inhoud van het pakket: de app, de licenties en de logo's.
$layout = Join-Path $OutDir 'layout'
if (Test-Path -LiteralPath $layout) { Remove-Item -Recurse -Force -LiteralPath $layout }
New-Item -ItemType Directory -Force -Path (Join-Path $layout 'Assets') | Out-Null
Copy-Item -LiteralPath $Exe -Destination (Join-Path $layout 'Observer.exe')
foreach ($file in @('LICENSE', 'NOTICE', 'THIRD_PARTY_LICENSES.md')) {
  Copy-Item -LiteralPath (Join-Path $root $file) -Destination $layout
}
foreach ($file in @('StoreLogo.png', 'Square44x44Logo.png', 'Square150x150Logo.png')) {
  Copy-Item -LiteralPath (Join-Path $root "src-tauri\icons\$file") -Destination (Join-Path $layout 'Assets')
}

# Manifest invullen.
$values = @{
  '{{IDENTITY_NAME}}' = $IdentityName
  '{{PUBLISHER}}' = $Publisher
  '{{PUBLISHER_DISPLAY_NAME}}' = $PublisherDisplayName
  '{{DISPLAY_NAME}}' = $DisplayName
  '{{VERSION}}' = $version
}
$xml = Get-Content -Raw (Join-Path $root 'packaging\msix\AppxManifest.xml')
foreach ($key in $values.Keys) {
  $xml = $xml.Replace($key, [System.Security.SecurityElement]::Escape($values[$key]))
}
if ($xml -match '\{\{') { throw 'Niet alle waarden in het manifest zijn ingevuld.' }
[System.IO.File]::WriteAllText((Join-Path $layout 'AppxManifest.xml'), $xml, (New-Object System.Text.UTF8Encoding $false))

if ($Register) {
  # Losse map registreren: werkt alleen met Ontwikkelaarsmodus aan, zonder handtekening.
  Add-AppxPackage -Register (Join-Path $layout 'AppxManifest.xml')
  Write-Host "Geregistreerd als testpakket $IdentityName $version. Start '$DisplayName' via het Startmenu."
  Write-Host 'Weghalen: Get-AppxPackage *Observer.Test* | Remove-AppxPackage'
  return
}

# Inpakken met makeappx uit de Windows SDK.
$kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
$makeappx = Get-ChildItem -Path $kits -Recurse -Filter makeappx.exe -ErrorAction SilentlyContinue |
  Where-Object { $_.FullName -match '\\x64\\' } |
  Sort-Object FullName -Descending |
  Select-Object -First 1
if (-not $makeappx) { throw "makeappx.exe niet gevonden in $kits. Installeer de Windows SDK." }

$msix = Join-Path $OutDir ('Observer_{0}_x64.msix' -f $version)
& $makeappx.FullName pack /d $layout /p $msix /o
if ($LASTEXITCODE -ne 0) { throw "makeappx gaf foutcode $LASTEXITCODE." }
Write-Host "Klaar: $msix"
