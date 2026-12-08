# Removes the copy of neuralterm that is in the folder of this script.

$ErrorActionPreference = 'Stop'
$app = $PSScriptRoot

# A program that is running cannot be opened for writing, whatever path started it.
$programs = 'neuralterm', 'nfetch', 'ne-fetch', 'nhelp', 'donut', 'ne-donut', 'ne-render', 'ne-vt', 'ne-pty', 'ne-bench', 'nbench' |
    ForEach-Object { Join-Path $app "$_.exe" }
foreach ($program in $programs | Where-Object { Test-Path $_ }) {
    try { [IO.File]::Open($program, 'Open', 'ReadWrite', 'None').Close() }
    catch {
        Write-Host 'neuralterm is open. Close its windows and try again.'
        Start-Sleep -Seconds 8
        exit 1
    }
}

Remove-Item (Join-Path ([Environment]::GetFolderPath('Programs')) 'neuralterm.lnk') -ErrorAction SilentlyContinue
Remove-Item 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\neuralterm' -ErrorAction SilentlyContinue

# Only what was installed, by name: anything else in the folder is left alone.
foreach ($file in $programs + @('VERSION', 'LICENSES.txt', 'uninstall.ps1' | ForEach-Object { Join-Path $app $_ })) {
    Remove-Item $file -ErrorAction SilentlyContinue
}
if (-not (Get-ChildItem $app -Force)) {
    Remove-Item $app
}
Write-Host 'neuralterm was removed.'
