$ErrorActionPreference = 'Stop'

Get-Process -Name 'timer_gui' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

Write-Host 'Building release (cargo build --release)...'
cargo build --release

$dist = Join-Path (Get-Location) 'dist'
$app = Join-Path $dist 'timer_gui'

if (Test-Path $app) { Remove-Item -Recurse -Force $app }
New-Item -ItemType Directory -Force -Path $app | Out-Null

Write-Host 'Staging files into dist/timer_gui ...'
Copy-Item -Force 'target\release\timer_gui.exe' $app
Copy-Item -Recurse -Force 'assets' $app
Copy-Item -Force 'config.json' $app

Write-Host 'Done.'
Write-Host "Open: $app"
