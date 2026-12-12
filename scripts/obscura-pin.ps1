<#
Installs the Obscura helper for Godri from a zip YOU downloaded, and records the hash of each
executable file in the pin. Godri never downloads anything.

  1. Download the zip named in app/src/obscura/pin.json ("archive") from
     https://github.com/h4ckf0r0day/obscura/releases and compare its SHA-256 with the value on the
     release page. This script checks it against "archiveSha256" in the pin and stops if it differs.
  2. Run:  scripts\obscura-pin.ps1 -Zip C:\path\to\obscura-x86_64-windows-stealth.zip
  3. The script unpacks the zip to %LOCALAPPDATA%\Godri\obscura and writes the SHA-256 of every
     .exe and .dll into the "files" list of pin.json. Commit that change and rebuild Godri:
     the pin is compiled into the app, so a later edit of the file on disk changes nothing.
#>
param(
    [Parameter(Mandatory = $true)][string]$Zip,
    [string]$Dest = (Join-Path $env:LOCALAPPDATA 'Godri\obscura'),
    [string]$PinFile = (Join-Path $PSScriptRoot '..\app\src\obscura\pin.json')
)
$ErrorActionPreference = 'Stop'

$pin = Get-Content -Raw $PinFile | ConvertFrom-Json
$zipHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $Zip).Hash.ToLowerInvariant()
if ($zipHash -ne $pin.archiveSha256) {
    throw "The zip's SHA-256 ($zipHash) is not the pinned $($pin.archiveSha256). Nothing was installed."
}

$stage = Join-Path ([IO.Path]::GetTempPath()) ("godri-obscura-install-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $stage | Out-Null
try {
    Expand-Archive -LiteralPath $Zip -DestinationPath $stage
    $exe = Get-ChildItem -LiteralPath $stage -Recurse -Filter 'obscura.exe' | Select-Object -First 1
    if (-not $exe) { throw 'obscura.exe is not in the zip.' }
    $files = [ordered]@{}
    foreach ($f in (Get-ChildItem -LiteralPath $exe.DirectoryName -File | Where-Object { $_.Extension -in '.exe', '.dll' } | Sort-Object Name)) {
        $files[$f.Name] = (Get-FileHash -Algorithm SHA256 -LiteralPath $f.FullName).Hash.ToLowerInvariant()
    }
    if (Test-Path -LiteralPath $Dest) { Remove-Item -Recurse -Force -LiteralPath $Dest }
    New-Item -ItemType Directory -Path $Dest -Force | Out-Null
    Copy-Item -Path (Join-Path $exe.DirectoryName '*') -Destination $Dest -Recurse
    $pin.files = $files
    $pin | ConvertTo-Json -Depth 4 | Set-Content -Encoding UTF8 -LiteralPath $PinFile
    Write-Host "Installed to $Dest. $($files.Count) files pinned in $PinFile. Commit it and rebuild Godri."
}
finally {
    Remove-Item -Recurse -Force -LiteralPath $stage -ErrorAction SilentlyContinue
}
