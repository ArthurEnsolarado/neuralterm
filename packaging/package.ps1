# Builds the download of a release: dist/neuralterm-windows-x64.zip and its SHA-256.

$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)

cargo build --release --locked -p neuralterm -p ne-fetch
if ($LASTEXITCODE) { throw 'the build failed' }

$metadata = cargo metadata --format-version 1 --no-deps | ConvertFrom-Json
$version = ($metadata.packages | Where-Object { $_.name -eq 'neuralterm' }).version

if (Test-Path dist) { Remove-Item dist -Recurse -Force }
New-Item -ItemType Directory dist\files | Out-Null
Copy-Item target\release\neuralterm.exe, target\release\nfetch.exe, packaging\uninstall.ps1 dist\files
Set-Content dist\files\VERSION $version -Encoding ascii
& "$PSScriptRoot\licenses.ps1" -Out (Join-Path (Get-Location) 'dist\files\LICENSES.txt')

$name = 'neuralterm-windows-x64.zip'
Compress-Archive dist\files\* "dist\$name"
$hash = (Get-FileHash "dist\$name" -Algorithm SHA256).Hash.ToLower()
Set-Content "dist\$name.sha256" "$hash  $name" -Encoding ascii
Write-Host "dist\$name  $version  $((Get-Item "dist\$name").Length) bytes"
