# Hulpscript voor de Windows-ondertekening met SignPath (zie CODE_SIGNING_POLICY.md).
#
# Tauri roept dit script aan voor elk bestand dat het wil ondertekenen (bundle.windows.signCommand,
# alleen in de release-workflow). Het script ondertekent zelf niets. SignPath doet dat, in twee
# aanvragen per release: eerst observer.exe en uninstall.exe, daarna de installer.
#
# De uninstaller is het lastige stuk: NSIS maakt hem pas tijdens het bouwen van de installer en
# geeft hem via !uninstfinalize aan dit script. Daarom bouwt de workflow de installer twee keer:
#   OBSERVER_SIGN_MODE=capture  eerste keer: bewaar de uninstaller, zodat SignPath hem kan ondertekenen
#   OBSERVER_SIGN_MODE=inject   tweede keer: zet de ondertekende uninstaller in de plaats
# OBSERVER_SIGN_DIR is de map voor de bewaarde en de ondertekende bestanden.
param([Parameter(Mandatory = $true)][string]$Path)

$ErrorActionPreference = 'Stop'
$mode = $env:OBSERVER_SIGN_MODE
$dir = $env:OBSERVER_SIGN_DIR
if ($mode -notin @('capture', 'inject') -or -not $dir) {
  throw 'sign-hook: OBSERVER_SIGN_MODE (capture of inject) en OBSERVER_SIGN_DIR moeten ingesteld zijn.'
}

$name = [IO.Path]::GetFileName($Path)
$ext = [IO.Path]::GetExtension($Path).ToLowerInvariant()

# De installer zelf gaat daarna als tweede aanvraag naar SignPath.
if ($name -like '*-setup.exe') {
  Write-Host "sign-hook: $name overgeslagen, de installer wordt daarna apart ondertekend"
  exit 0
}

# NSIS-plugins (System.dll, nsDialogs.dll, nsis_tauri_utils.dll, ...) zijn niet van Observer.
if ($ext -eq '.dll') {
  Write-Host "sign-hook: $name overgeslagen (plugin van NSIS of Tauri)"
  exit 0
}

# De app zelf. Bij de tweede bouw moet die al ondertekend zijn.
if ($name -ieq 'observer.exe') {
  if ($mode -eq 'inject') {
    $sig = Get-AuthenticodeSignature -LiteralPath $Path
    if ($sig.Status -ne 'Valid') { throw "sign-hook: $name is niet ondertekend ($($sig.Status))" }
  }
  Write-Host "sign-hook: $name in orde"
  exit 0
}

# Geen programma (begint niet met "MZ")? Dan valt er niets te ondertekenen.
$head = [byte[]]::new(2)
$stream = [IO.File]::OpenRead($Path)
try { $null = $stream.Read($head, 0, 2) } finally { $stream.Dispose() }
if ($head[0] -ne 0x4D -or $head[1] -ne 0x5A) {
  Write-Host "sign-hook: $name is geen programma, overgeslagen"
  exit 0
}

# Wat overblijft, is de uninstaller die NSIS net gemaakt heeft.
$kept = Join-Path $dir 'uninstall.exe'
$hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash

if ($mode -eq 'capture') {
  if (Test-Path -LiteralPath $kept) { throw "sign-hook: onverwacht tweede bestand om te ondertekenen: $Path" }
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  Copy-Item -LiteralPath $Path -Destination $kept
  Set-Content -LiteralPath "$kept.sha256" -Value $hash -NoNewline
  Write-Host "sign-hook: uninstaller bewaard ($Path, SHA-256 $hash)"
  exit 0
}

$signed = Join-Path $dir 'signed\uninstall.exe'
if (-not (Test-Path -LiteralPath $signed)) { throw "sign-hook: geen ondertekende uninstaller gevonden in $signed" }
$sig = Get-AuthenticodeSignature -LiteralPath $signed
if ($sig.Status -ne 'Valid') { throw "sign-hook: de ondertekende uninstaller heeft geen geldige handtekening ($($sig.Status))" }

$expected = (Get-Content -LiteralPath "$kept.sha256" -Raw).Trim()
if ($hash -ne $expected) {
  # Zelfde script, zelfde versie: hij doet hetzelfde. Wel melden, zodat het opvalt.
  Write-Host "::warning::De uninstaller van de tweede bouw verschilt van de eerste (SHA-256 $hash, eerst $expected). De ondertekende versie van de eerste bouw wordt gebruikt."
}
Copy-Item -LiteralPath $signed -Destination $Path -Force
Write-Host "sign-hook: ondertekende uninstaller ingezet ($Path)"
exit 0
