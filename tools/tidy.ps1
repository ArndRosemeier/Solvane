# Removes what older builds left in Rust's target folder. Cargo never does: every new Engine and
# every new Solvane adds files under names of their own, about 0.7 GB each time, and Arnd's folder
# had grown past 250 GB (2026-12-28).
#
# start.ps1 calls it after each build. What the build it was given uses stays, whatever its age;
# anything else in the folder that cargo made goes once it is $Hours old (so an agent that builds
# something else in the same folder today is left alone). Whatever goes, cargo can make again.
# Only folders that cargo filled are touched (release, debug and the like): screenshots, reports
# and logs beside them stay.
#
#   -Target  the target folder
#   -Built   what `cargo build --message-format=json-render-diagnostics` printed
#   -Bin     the program that was built, and -Folder the one it lies in
#
# Runs in Windows PowerShell 5.1: keep this file plain ASCII.

param(
    [Parameter(Mandatory = $true)] [string] $Target,
    [Parameter(Mandatory = $true)] [AllowEmptyCollection()] [AllowEmptyString()] [string[]] $Built,
    [Parameter(Mandatory = $true)] [string] $Bin,
    [string] $Folder = 'release',
    [double] $Hours = 24
)

$ErrorActionPreference = 'Stop'
$hash = '(?<![0-9a-f])[0-9a-f]{16}(?![0-9a-f])'
$before = (Get-Date).AddHours(-$Hours)

# The size of a file or a folder with all it holds, and when any of it was last written.
function Measure-Path([IO.FileSystemInfo] $path) {
    $size = [long] 0
    $written = $path.LastWriteTime
    if ($path -is [IO.DirectoryInfo]) {
        foreach ($file in $path.EnumerateFiles('*', 'AllDirectories')) {
            $size += $file.Length
            if ($file.LastWriteTime -gt $written) { $written = $file.LastWriteTime }
        }
    } else { $size = $path.Length }
    return @{ Size = $size; Written = $written }
}

# Everything cargo made in one profile's folder, by unit: the files and folders of one compiled
# crate carry the same 16 hex digits. What has none is known by its name (solvane.exe, solvane.pdb).
# Cargo 1.97 lays a crate's files out in deps, build and .fingerprint; newer ones put them all in
# build\<crate>\<digits>. Both are read here.
function Get-Units([IO.DirectoryInfo] $dir) {
    $paths = New-Object System.Collections.Generic.List[object]
    foreach ($part in $dir.EnumerateFileSystemInfos()) {
        if ($part -is [IO.FileInfo]) {
            if (-not $part.Name.StartsWith('.')) { $paths.Add($part) }
        } elseif ($part.Name -eq 'build') {
            foreach ($crate in $part.EnumerateDirectories()) {
                if ($crate.Name -match $hash) { $paths.Add($crate) }
                else { foreach ($unit in $crate.EnumerateDirectories()) { $paths.Add($unit) } }
            }
        } elseif ('deps', 'examples', '.fingerprint', 'incremental' -contains $part.Name) {
            foreach ($item in $part.EnumerateFileSystemInfos()) { $paths.Add($item) }
        }
    }
    $units = @{}
    foreach ($path in $paths) {
        $key = if ($path.Name -match $hash) { $Matches[0] } else { $path.Name.Split('.')[0] }
        if (-not $units.ContainsKey($key)) {
            $units[$key] = @{ Paths = New-Object System.Collections.Generic.List[object]; Size = [long] 0; Written = [datetime]::MinValue }
        }
        $unit = $units[$key]
        $is = Measure-Path $path
        $unit.Paths.Add($path)
        $unit.Size += $is.Size
        if ($is.Written -gt $unit.Written) { $unit.Written = $is.Written }
    }
    return $units
}

# The unit of the program itself. Cargo's messages do not name it (on Windows the program carries
# no digits either), so it is the one that was linked last.
function Find-Program([hashtable] $units) {
    $newest = $null
    foreach ($key in $units.Keys) {
        foreach ($path in $units[$key].Paths) {
            if ($path -isnot [IO.DirectoryInfo]) { continue }
            foreach ($mark in "bin-$Bin", "fingerprint/bin-$Bin") {
                $file = New-Object IO.FileInfo (Join-Path $path.FullName $mark)
                if ($file.Exists -and ($null -eq $newest -or $file.LastWriteTime -gt $newest.Written)) {
                    $newest = @{ Key = $key; Written = $file.LastWriteTime }
                }
            }
        }
    }
    if ($newest) { return $newest.Key }
    return $null
}

# Takes cargo's own locks of a profile's folder, or says no when a build is at work in it.
function Lock-Folder([IO.DirectoryInfo] $dir, [System.Collections.Generic.List[IO.FileStream]] $held) {
    foreach ($file in $dir.GetFiles('.cargo*lock')) {
        $stream = [IO.File]::Open($file.FullName, 'Open', 'ReadWrite', 'ReadWrite, Delete')
        $held.Add($stream)
        try { $stream.Lock(0, [long]::MaxValue) } catch [IO.IOException] { return $false }
    }
    return $true
}

$used = @{}
foreach ($line in $Built) { foreach ($m in [regex]::Matches($line, $hash)) { $used[$m.Value] = $true } }
if ($used.Count -eq 0) { throw "cargo did not say what the build uses" }

$freed = [long] 0
$left = 0
# target\release, and target\<platform>\release of a build for another platform.
$folders = @(Get-Item -LiteralPath $Target | ForEach-Object { $_.GetDirectories(); $_.GetDirectories() | ForEach-Object { $_.GetDirectories() } } |
    Where-Object { $_.GetFiles('.cargo*lock').Count -gt 0 })
foreach ($dir in $folders) {
    $held = New-Object System.Collections.Generic.List[IO.FileStream]
    try {
        if (-not (Lock-Folder $dir $held)) { Write-Host "   $($dir.FullName) is in use by another build; left as it is."; continue }
        $units = Get-Units $dir
        $keep = $used.Clone()
        if ($dir.FullName -eq (Join-Path (Get-Item -LiteralPath $Target).FullName $Folder)) {
            $program = Find-Program $units
            if (-not $program) { throw "no build of $Bin found in $($dir.FullName)" }
            $keep[$program] = $true
            $keep[$Bin] = $true
        }
        foreach ($key in $units.Keys) {
            $unit = $units[$key]
            if ($keep.ContainsKey($key) -or $unit.Written -gt $before) { continue }
            foreach ($path in $unit.Paths) {
                # A program that still runs cannot be deleted; the next start tries again.
                try { if ($path -is [IO.DirectoryInfo]) { $path.Delete($true) } else { $path.Delete() } }
                catch [IO.IOException], [UnauthorizedAccessException] { $left++ }
            }
            $freed += $unit.Size
        }
    } finally { foreach ($stream in $held) { $stream.Dispose() } }
}
if ($left -gt 0) { Write-Host "   $left old files are still in use; they go next time." }
Write-Host ("   {0:N1} GB of old build files removed" -f ($freed / 1GB))
