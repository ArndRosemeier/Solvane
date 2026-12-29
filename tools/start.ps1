# Starts the current Solvane game: updates this repo to the last version that passed its checks
# (GitHub's branch `passed`, which tools/merge.py moves along main; the licensed assets the game
# needs are in it, under assets/), builds the game in release and runs it. start.bat (repo root)
# calls this; double-click that. A version newer than the last one that passed stays as it is.
#
# Never throws away anything: a checkout with uncommitted changes is not updated (it says so and
# starts what is there), and local commits are left where they are.
#
# Settings (environment variables, all optional):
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

# Brings one checkout up to the last version that passed. $detachIfDiverged: when the local main
# has commits GitHub does not, start GitHub's version anyway (detached) instead of the local one.
function Update-Checkout([string] $dir, [string] $label, [bool] $detachIfDiverged) {
    Say "Updating $label ($dir)"
    $dirty = & $git -C $dir status --porcelain --untracked-files=no
    if ($LASTEXITCODE -ne 0) { Warn "$label`: git status failed; using the files as they are."; return }
    if ($dirty) {
        Warn "$label has uncommitted changes, so it was not updated; using the files as they are."
        $dirty | Select-Object -First 10 | ForEach-Object { Write-Host "     $_" -ForegroundColor Yellow }
        return
    }
    & $git -C $dir fetch origin '+refs/heads/passed:refs/remotes/origin/passed'
    if ($LASTEXITCODE -ne 0) { Warn "$label`: could not reach GitHub (offline?); using the files as they are."; return }

    $branch = (& $git -C $dir rev-parse --abbrev-ref HEAD).Trim()
    if ($branch -ne 'main') {
        & $git -C $dir show-ref --verify --quiet refs/heads/main
        if ($LASTEXITCODE -eq 0) { & $git -C $dir switch main }
        else { & $git -C $dir switch -c main --no-track origin/passed }
        if ($LASTEXITCODE -ne 0) { Warn "$label`: could not switch to main; using the files as they are."; return }
    }
    & $git -C $dir merge --ff-only --quiet origin/passed
    if ($LASTEXITCODE -eq 0) {
        $head = (& $git -C $dir log -1 --format='%h %s').Trim()
        Write-Host "   now at $head"
        return
    }
    if ($detachIfDiverged) {
        Warn "$label`: the local main has commits that are not on GitHub; they are kept, and GitHub's version is started."
        & $git -C $dir switch --detach origin/passed
        if ($LASTEXITCODE -ne 0) { Warn "$label`: could not check out GitHub's version; using the files as they are." }
    } else {
        Write-Host "   the local main has its own commits; kept as it is."
    }
}

# Clears away what earlier versions left behind: in the target folder (tools\tidy.ps1), and in
# cargo's own store, where every Engine version of the past lies unpacked (0.4 GB each) for a month.
# Here they go after a week without use; whoever still needs one gets it back from cargo by itself.
# $parts: what cargo said it built. A failure only costs disk space, so the game starts all the same.
function Remove-OldBuilds([string[]] $parts) {
    Say "Removing old build files (the first time this can take a few minutes)"
    try { & (Join-Path $PSScriptRoot 'tidy.ps1') -Target (Join-Path $repo 'target') -Built $parts -Bin 'solvane' }
    catch { Warn "Old build files could not be removed: $_" }

    # Cargo cleans its store at the end of a `fetch` when nobody else is using it. The age is a
    # setting that cargo still calls unstable, which RUSTC_BOOTSTRAP lets this one call use.
    $before = $env:RUSTC_BOOTSTRAP
    $env:RUSTC_BOOTSTRAP = '1'
    Push-Location $repo
    & $cargo -Zgc --config "cache.auto-clean-frequency='always'" --config "cache.global-clean.max-git-co-age='7 days'" fetch --locked --quiet
    if ($LASTEXITCODE -ne 0) { Warn "Cargo could not clear its store of old Engine versions (see above)." }
    Pop-Location
    $env:RUSTC_BOOTSTRAP = $before
}

# While this Solvane runs (the server of start-server.bat, or the game itself) Windows does not let
# it be rebuilt. The game then starts as it is, which is also the version that server lets in.
$exe = Join-Path $repo 'target\release\solvane.exe'
$running = Get-Process -Name 'solvane' -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe }

if ($running) {
    Warn "Solvane or its server is already running, so it was not updated. Close it first to get the newest version."
} elseif ($env:SOLVANE_NO_PULL -eq '1') {
    Say "SOLVANE_NO_PULL=1: not updating from GitHub"
} elseif (-not $git) {
    Warn "git is not installed or not on PATH, so nothing was updated."
} else {
    # A new set of character files is large (about 1.7 GB the first time): git shows its progress.
    Update-Checkout $repo 'Solvane' $true
}

if (-not $running) {
    Say "Building the game (release; the first build takes several minutes)"
    Push-Location $repo
    $parts = & $cargo build --release -p solvane_game --bin solvane --message-format=json-render-diagnostics
    $built = $LASTEXITCODE
    Pop-Location
    if ($built -ne 0) { Fail "The build failed (see the messages above). Send a screenshot of this window to Claude." }
    if (-not (Test-Path $exe)) { Fail "The build finished but $exe is missing." }
    Remove-OldBuilds $parts
}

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
