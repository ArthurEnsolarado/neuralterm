# Removes the copy of neuralterm that is in the folder of this script.

$ErrorActionPreference = 'Stop'
$app = $PSScriptRoot

# A program that is running cannot be opened for writing, whatever path started it.
foreach ($program in 'neuralterm.exe', 'nfetch.exe') {
    if (Test-Path "$app\$program") {
        try { [IO.File]::Open("$app\$program", 'Open', 'ReadWrite', 'None').Close() }
        catch {
            Write-Host 'neuralterm is open. Close its windows and try again.'
            Start-Sleep -Seconds 8
            exit 1
        }
    }
}

Remove-Item (Join-Path ([Environment]::GetFolderPath('Programs')) 'neuralterm.lnk') -ErrorAction SilentlyContinue
Remove-Item 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\neuralterm' -ErrorAction SilentlyContinue

# Only what was installed, by name: anything else in the folder is left alone.
foreach ($file in 'neuralterm.exe', 'nfetch.exe', 'VERSION', 'LICENSES.txt', 'uninstall.ps1') {
    Remove-Item (Join-Path $app $file) -ErrorAction SilentlyContinue
}
if (-not (Get-ChildItem $app -Force)) {
    Remove-Item $app
}
Write-Host 'neuralterm was removed.'
