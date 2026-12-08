# Builds the download of a release: dist/neuralterm-windows-x64.zip and its SHA-256.

$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)

cargo build --release --locked -p neuralterm -p ne-fetch -p ne-tools -p ne-bench
if ($LASTEXITCODE) { throw 'the build failed' }

$metadata = cargo metadata --format-version 1 --no-deps | ConvertFrom-Json
$version = ($metadata.packages | Where-Object { $_.name -eq 'neuralterm' }).version

if (Test-Path dist) { Remove-Item dist -Recurse -Force }
New-Item -ItemType Directory dist\files | Out-Null
Copy-Item target\release\neuralterm.exe, packaging\uninstall.ps1 dist\files
# Each command is a program under its own name; some answer to two.
$commands = @{
    'nfetch.exe'   = 'nfetch', 'ne-fetch'
    'ne-tools.exe' = 'nhelp', 'donut', 'ne-donut', 'ne-render', 'ne-vt', 'ne-pty'
    'ne-bench.exe' = 'ne-bench', 'nbench'
}
foreach ($built in $commands.GetEnumerator()) {
    foreach ($name in $built.Value) {
        Copy-Item "target\release\$($built.Key)" "dist\files\$name.exe"
    }
}
Set-Content dist\files\VERSION $version -Encoding ascii
& "$PSScriptRoot\licenses.ps1" -Out (Join-Path (Get-Location) 'dist\files\LICENSES.txt')

$name = 'neuralterm-windows-x64.zip'
Compress-Archive dist\files\* "dist\$name"
$hash = (Get-FileHash "dist\$name" -Algorithm SHA256).Hash.ToLower()
Set-Content "dist\$name.sha256" "$hash  $name" -Encoding ascii
Write-Host "dist\$name  $version  $((Get-Item "dist\$name").Length) bytes"
