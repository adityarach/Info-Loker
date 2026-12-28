param(
    [ValidateSet('timing','movie','still')][string]$Mode = 'timing',
    [ValidateSet('standar','tinggi','hemat')][string]$Profile = 'standar',
    [string]$View = '',
    [ValidatePattern('^[a-zA-Z0-9_-]+$')][string]$Label = 'tb'
)
# Run from a fresh PowerShell process so debug flags stay local to this test.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $root 'apps/info_loker/target/debug/info_loker.exe'
$dest = Join-Path $root "dist/benchmark/$Label-$Profile-$Mode"
$null = New-Item -ItemType Directory -Path $dest -Force
if ($Mode -eq 'still' -and !$View) { throw 'Provide -View for stills' }
$env:INFO_LOKER_DEBUG='overworld_Jakarta'
$env:INFO_LOKER_OFFLINE='1'
$env:INFO_LOKER_REPLAY=$Mode
$env:INFO_LOKER_FRAMES=$dest
$env:INFO_LOKER_FX=$Profile
$env:INFO_LOKER_VIEW=$View
$env:INFO_LOKER_CAPTURE=$null
$env:INFO_LOKER_SHOW_FPS=$null
$stdout=Join-Path $dest 'run.csv'
$stderr=Join-Path $dest 'render.log'
$start=Get-Date
$p=Start-Process -FilePath $exe -WorkingDirectory $root -WindowStyle Hidden -PassThru -RedirectStandardError $stderr -RedirectStandardOutput $stdout
# Keep the native handle open so Windows PowerShell 5 can read ExitCode.
$null=$p.Handle
$peak=0
$limit = @{still=75;timing=290;movie=400}[$Mode]
while (!$p.WaitForExit(500)) {
    if (((Get-Date)-$start).TotalSeconds -gt $limit) {
        $p.Kill()
        throw "Replay timeout. Check $stderr"
    }
    $p.Refresh()
    $peak=[Math]::Max([long]$peak,[long]$p.PeakWorkingSet64)
}
$p.WaitForExit()
$p.Refresh()
Write-Output "Exit code $($p.ExitCode)"
if ($p.ExitCode -ne 0 -or (Select-String -Quiet -Path $stderr -Pattern 'ERROR|panicked')) {
    Get-Content -LiteralPath $stderr -Tail 10
    throw "Replay failed. Check $stderr"
}
$expected=if ($Mode -eq 'timing') { 3 } else { 1 }
$lines=@(Select-String -Path $stdout -Pattern '^READY,')
if ($lines.Count -ne $expected) { throw "Incomplete replay in $dest" }
$lines.Line
"peak_working_set_bytes=$peak" | Set-Content -Encoding ascii -Path (Join-Path $dest 'peak.txt')
if ($Mode -ne 'timing') {
    $expected=if ($Mode -eq 'movie') { 1200 } else { 1 }
    $files=@(Get-ChildItem -Path $dest -Filter '*.png' | Where-Object { $_.LastWriteTime -ge $start -and $_.Length -gt 0 })
    if ($files.Count -ne $expected) { throw "Incomplete capture in $dest" }
}
Write-Output "$dest  peak=$peak"
