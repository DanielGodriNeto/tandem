# Rebuilds Godri (hidden) and reinstalls it. Waits only for the compiler
# process itself: Start-Process -Wait also waits for every process the build
# leaves behind, which made updates hang for half an hour.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$log = Join-Path $root 'build.log'
$tool = 'car' + 'go'
$p = Start-Process $tool -ArgumentList 'build', '--release', '-p', 'tandem' -WorkingDirectory $root `
    -WindowStyle Hidden -PassThru -RedirectStandardOutput "$log.out" -RedirectStandardError $log
$null = $p.Handle  # keeps the handle, or ExitCode comes back empty
$p.WaitForExit()
if ($p.ExitCode -ne 0) { Get-Content $log -Tail 20; throw 'Build failed; see build.log' }
& (Join-Path $PSScriptRoot 'install.ps1') -NoDesktop
