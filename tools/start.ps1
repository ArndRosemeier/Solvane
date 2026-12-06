# Starts the current Solvane game: updates this repo and PrivateAssets from GitHub's main,
# builds the game in release and runs it. start.bat (repo root) calls this; double-click that.
#
# Never throws away anything: a checkout with uncommitted changes is not updated (it says so and
# starts what is there), and local commits are left where they are.
#
# Settings (environment variables, all optional):
#   PRIVATE_ASSETS   where the PrivateAssets checkout is (default: next to this repo)
#   SOLVANE_NO_PULL  1 = do not update from GitHub, just build and start
# Anything given to start.bat is passed on to the game.

param([Parameter(ValueFromRemainingArguments = $true)] [string[]] $GameArgs)

$ErrorActionPreference = 'Continue'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$problems = New-Object System.Collections.Generic.List[string]

function Say([string] $text) { Write-Host "== $text" -ForegroundColor Cyan }
function Warn([string] $text) { Write-Host "!! $text" -ForegroundColor Yellow; $problems.Add($text) }
function Fail([string] $text) {
    Write-Host ""
    Write-Host "XX $text" -ForegroundColor Red
    Write-Host ""
    exit 1
}

function Find-Tool([string] $name, [string] $fallback) {
    $cmd = Get-Command $name -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    if ($fallback -and (Test-Path $fallback)) { return $fallback }
    return $null
}

$git = Find-Tool 'git' 'C:\Program Files\Git\cmd\git.exe'
$cargo = Find-Tool 'cargo' (Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe')
if (-not $cargo) { Fail "Rust (cargo) is not installed or not on PATH. Install it from https://rustup.rs and start again." }

# Brings one checkout up to GitHub's main. $detachIfDiverged: when the local main has commits
# GitHub does not, start GitHub's main anyway (detached) instead of the local one.
function Update-Checkout([string] $dir, [string] $label, [bool] $detachIfDiverged) {
    Say "Updating $label ($dir)"
    $dirty = & $git -C $dir status --porcelain --untracked-files=no
    if ($LASTEXITCODE -ne 0) { Warn "$label`: git status failed; using the files as they are."; return }
    if ($dirty) {
        Warn "$label has uncommitted changes, so it was not updated; using the files as they are."
        $dirty | Select-Object -First 10 | ForEach-Object { Write-Host "     $_" -ForegroundColor Yellow }
        return
    }
    & $git -C $dir fetch origin main
    if ($LASTEXITCODE -ne 0) { Warn "$label`: could not reach GitHub (offline?); using the files as they are."; return }

    $branch = (& $git -C $dir rev-parse --abbrev-ref HEAD).Trim()
    if ($branch -ne 'main') {
        & $git -C $dir show-ref --verify --quiet refs/heads/main
        if ($LASTEXITCODE -eq 0) { & $git -C $dir switch main }
        else { & $git -C $dir switch -c main --track origin/main }
        if ($LASTEXITCODE -ne 0) { Warn "$label`: could not switch to main; using the files as they are."; return }
    }
    & $git -C $dir merge --ff-only --quiet origin/main
    if ($LASTEXITCODE -eq 0) {
        $head = (& $git -C $dir log -1 --format='%h %s').Trim()
        Write-Host "   now at $head"
        return
    }
    if ($detachIfDiverged) {
        Warn "$label`: the local main has commits that are not on GitHub; they are kept, and GitHub's main is started."
        & $git -C $dir switch --detach origin/main
        if ($LASTEXITCODE -ne 0) { Warn "$label`: could not check out GitHub's main; using the files as they are." }
    } else {
        Write-Host "   the local main has its own commits; kept as it is."
    }
}

$privateAssets = if ($env:PRIVATE_ASSETS -and $env:PRIVATE_ASSETS.Trim()) { $env:PRIVATE_ASSETS.Trim() }
                 else { Join-Path (Split-Path $repo -Parent) 'PrivateAssets' }

if ($env:SOLVANE_NO_PULL -eq '1') {
    Say "SOLVANE_NO_PULL=1: not updating from GitHub"
} elseif (-not $git) {
    Warn "git is not installed or not on PATH, so nothing was updated."
} else {
    Update-Checkout $repo 'Solvane' $true
    if (Test-Path (Join-Path $privateAssets '.git')) {
        Update-Checkout $privateAssets 'PrivateAssets' $false
    } elseif (-not (Test-Path $privateAssets)) {
        Say "PrivateAssets is missing; downloading it to $privateAssets (large, this takes a while)"
        & $git clone https://github.com/ArndRosemeier/PrivateAssets $privateAssets
        if ($LASTEXITCODE -ne 0) { Warn "Could not download PrivateAssets; the game uses the stand-in character." }
    } else {
        Warn "$privateAssets exists but is not a git checkout; it was not updated."
    }
}
if (-not (Test-Path (Join-Path $privateAssets 'metahuman\solvane'))) {
    Warn "No MetaHumans in $privateAssets\metahuman\solvane; the game uses the stand-in character."
}
$env:PRIVATE_ASSETS = $privateAssets

Say "Building the game (release; the first build takes several minutes)"
Push-Location $repo
& $cargo build --release -p solvane_game --bin solvane
$built = $LASTEXITCODE
Pop-Location
if ($built -ne 0) { Fail "The build failed (see the messages above). Send a screenshot of this window to Claude." }

$exe = Join-Path $repo 'target\release\solvane.exe'
if (-not (Test-Path $exe)) { Fail "The build finished but $exe is missing." }

if ($problems.Count -gt 0) {
    Write-Host ""
    Write-Host "Started with these notes:" -ForegroundColor Yellow
    $problems | ForEach-Object { Write-Host "  - $_" -ForegroundColor Yellow }
}
Say "Starting Solvane"
Push-Location $repo
& $exe @GameArgs
$code = $LASTEXITCODE
Pop-Location
if ($code -ne 0) { Fail "The game stopped with an error (exit code $code; see the messages above). Send a screenshot of this window to Claude." }
exit 0
