# Launcher lokal INFO LOKER (Windows)
# Menjalankan binary hasil build di apps/info_loker/target/debug/info_loker.exe
# Cargo memeriksa perubahan sumber sebelum menjalankan build lokal.

param([switch]$BuildOnly)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$exe = Join-Path $root "apps\info_loker\target\debug\info_loker.exe"

if ((Get-Command cargo -ErrorAction SilentlyContinue) -and (Test-Path (Join-Path $root "apps\info_loker\Cargo.toml"))) {
    $winlibs = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages" -Directory -Filter "BrechtSanders.WinLibs*" -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($winlibs) {
        $dlltool = Get-ChildItem $winlibs.FullName -Recurse -Filter "dlltool.exe" -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($dlltool) {
            $env:Path = "$($dlltool.DirectoryName);$env:Path"
        }
    }
    Write-Host "Building INFO LOKER..."
    Push-Location (Join-Path $root "apps\info_loker")
    try {
        cargo build --locked
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    } finally {
        Pop-Location
    }
} elseif ($BuildOnly -or -not (Test-Path $exe)) {
    throw "Cargo dan source game diperlukan untuk build INFO LOKER."
}

if ($BuildOnly) { return }

Write-Host "Launching INFO LOKER..."
Push-Location $root
try {
    & $exe
} finally {
    Pop-Location
}
