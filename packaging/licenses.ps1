# Collects the licenses of the libraries inside the programs, which must travel with them.
param([Parameter(Mandatory)][string]$Out)

$ErrorActionPreference = 'Stop'
$target = 'x86_64-pc-windows-msvc'

$used = cargo tree -p neuralterm -p ne-fetch -p ne-tools -p ne-bench -e normal --target $target --prefix none --format '{p}' |
    Where-Object { $_ } |
    ForEach-Object { $part = $_.Split(' '); "$($part[0]) $($part[1].TrimStart('v'))" } |
    Sort-Object -Unique
if ($LASTEXITCODE) { throw 'cargo tree failed' }

$packages = (cargo metadata --format-version 1 --filter-platform $target | ConvertFrom-Json).packages
if ($LASTEXITCODE) { throw 'cargo metadata failed' }

$utf8 = New-Object Text.UTF8Encoding($false)
$text = New-Object Text.StringBuilder
[void]$text.AppendLine('Libraries inside neuralterm and its commands, with their licenses.')
[void]$text.AppendLine('The Rust standard library is also included (MIT or Apache-2.0, https://github.com/rust-lang/rust).')

foreach ($package in $packages | Sort-Object name, version) {
    # The project's own parts have no source address.
    if (-not $package.source -or $used -notcontains "$($package.name) $($package.version)") {
        continue
    }
    [void]$text.AppendLine()
    [void]$text.AppendLine('=' * 78)
    [void]$text.AppendLine("$($package.name) $($package.version) - $($package.license)")
    if ($package.repository) { [void]$text.AppendLine($package.repository) }
    $folder = Split-Path $package.manifest_path
    $files = Get-ChildItem $folder -File | Where-Object { $_.Name -match '^(LICEN[CS]E|COPYING|NOTICE|UNLICENSE|COPYRIGHT)' }
    foreach ($file in $files | Sort-Object Name) {
        [void]$text.AppendLine()
        [void]$text.AppendLine("--- $($file.Name)")
        [void]$text.AppendLine([IO.File]::ReadAllText($file.FullName, $utf8))
    }
    # The Boost license asks for no notice with compiled programs.
    if (-not $files -and $package.license -ne 'BSL-1.0') {
        Write-Warning "no license file in $($package.name) $($package.version) ($($package.license))"
    }
}
[IO.File]::WriteAllText($Out, $text.ToString(), $utf8)
