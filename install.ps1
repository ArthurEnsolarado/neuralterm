# Installs neuralterm for the current user. No administrator rights needed.
#
#   irm https://raw.githubusercontent.com/ArthurEnsolarado/neuralterm/main/install.ps1 | iex
#
# It downloads the latest release, checks it against its published SHA-256, copies it to
# %LOCALAPPDATA%\Programs\neuralterm and adds it to the Start menu and to the list of
# installed apps. Running it again updates an installed copy.

# A block of its own, so that nothing changes in the session that runs it.
& {
    $ErrorActionPreference = 'Stop'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $from = 'https://github.com/ArthurEnsolarado/neuralterm/releases/latest/download'
    $name = 'neuralterm-windows-x64.zip'
    $app = Join-Path $env:LOCALAPPDATA 'Programs\neuralterm'

    if (-not [Environment]::Is64BitOperatingSystem -or [Environment]::OSVersion.Version.Build -lt 17763) {
        throw 'neuralterm needs 64-bit Windows 10 (version 1809) or newer.'
    }

    # A program that is running cannot be opened for writing, whatever path started it.
    foreach ($program in 'neuralterm.exe', 'nfetch.exe') {
        if (Test-Path "$app\$program") {
            try { [IO.File]::Open("$app\$program", 'Open', 'ReadWrite', 'None').Close() }
            catch { throw 'neuralterm is open. Close its windows and run this again.' }
        }
    }

    $work = Join-Path ([IO.Path]::GetTempPath()) ('neuralterm-' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory $work | Out-Null
    try {
        Write-Host 'Downloading neuralterm...'
        $web = New-Object Net.WebClient
        $web.DownloadFile("$from/$name", "$work\$name")
        $web.DownloadFile("$from/$name.sha256", "$work\$name.sha256")

        $expected = (Get-Content "$work\$name.sha256" -Raw).Trim().Split()[0]
        if ((Get-FileHash "$work\$name" -Algorithm SHA256).Hash -ne $expected) {
            throw 'The download does not match its checksum. Nothing was installed.'
        }

        Expand-Archive "$work\$name" "$work\files"
        New-Item -ItemType Directory -Force $app | Out-Null
        Copy-Item "$work\files\*" $app -Force
    }
    finally {
        Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
    }

    $menu = Join-Path ([Environment]::GetFolderPath('Programs')) 'neuralterm.lnk'
    $link = (New-Object -ComObject WScript.Shell).CreateShortcut($menu)
    $link.TargetPath = "$app\neuralterm.exe"
    $link.WorkingDirectory = $env:USERPROFILE
    $link.Save()

    # Lets Windows Settings list it and remove it.
    $key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\neuralterm'
    $version = (Get-Content "$app\VERSION" -Raw).Trim()
    New-Item $key -Force | Out-Null
    $text = @{
        DisplayName     = 'neuralterm'
        DisplayVersion  = $version
        DisplayIcon     = "$app\neuralterm.exe"
        InstallLocation = $app
        UninstallString = "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$app\uninstall.ps1`""
    }
    foreach ($entry in $text.GetEnumerator()) {
        New-ItemProperty $key -Name $entry.Key -Value $entry.Value | Out-Null
    }
    foreach ($flag in 'NoModify', 'NoRepair') {
        New-ItemProperty $key -Name $flag -Value 1 -PropertyType DWord | Out-Null
    }

    Write-Host "neuralterm $version is installed. Find it in the Start menu."
}
