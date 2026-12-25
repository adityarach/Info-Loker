# Launcher lokal INFO LOKER (Windows)
# Menjalankan binary hasil build di apps/info_loker/target/debug/info_loker.exe
# atau mem-build otomatis jika belum ada (memerlukan WinLibs MinGW-w64 atau MSVC).

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$exe = Join-Path $root "apps\info_loker\target\debug\info_loker.exe"

if (-not (Test-Path $exe)) {
    $winlibs = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages" -Directory -Filter "BrechtSanders.WinLibs*" -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($winlibs) {
        $dlltool = Get-ChildItem $winlibs.FullName -Recurse -Filter "dlltool.exe" -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($dlltool) {
            $env:Path = "$($dlltool.DirectoryName);$env:Path"
        }
    }
    Write-Host "Building INFO LOKER..."
    Push-Location (Join-Path $root "apps\info_loker")
    cargo build --offline
    $code = $LASTEXITCODE
    Pop-Location
    if ($code -ne 0) { exit $code }
}

Write-Host "Launching INFO LOKER..."
Push-Location $root
try {
    & $exe
} finally {
    Pop-Location
}
