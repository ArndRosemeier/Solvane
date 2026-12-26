# One muted verify run of the film worktree's game. Lock, time limit, own process only.
param(
  [Parameter(Mandatory)][string]$Name,
  [int]$Width = 2560, [int]$Height = 1440, [int]$Frames = 260,
  [string]$Shots = '60,120,180,200,202,204,206,208,210,240',
  [string]$Start = 'cinderwick:market', [string]$Hour = '17.5',
  [int]$LimitMin = 14, [hashtable]$Extra = @{}
)
$runs = 'C:\Projekte\_runs'; $base = "$runs\webfilm"; $out = "$base\$Name"
$lock = "$runs\webfilm-test.lock"
$fresh = @(Get-ChildItem $runs -Filter *.lock | Where-Object { $_.LastWriteTime -gt (Get-Date).AddMinutes(-60) })
if ($fresh | Where-Object Name -like '*-bench.lock') { "WAIT: benchmark lock: $($fresh.Name -join ', ')"; exit 3 }
if ($fresh.Count -ge 2 -or ($fresh.Name -contains 'webfilm-test.lock')) { "WAIT: locks: $($fresh.Name -join ', ')"; exit 3 }
if (Test-Path $out) { "output folder $out exists already, pick a new name"; exit 4 }
Get-ChildItem Env: | Where-Object Name -match '^(SOLVANE|ENGINE)_' | ForEach-Object { Remove-Item "Env:$($_.Name)" }
New-Item -ItemType Directory -Force "$base\saves", $out | Out-Null
$vars = @{
  SOLVANE_DEMO='0'; SOLVANE_MUTE='1'; SOLVANE_SAVES="$base\saves"; SOLVANE_SHOT='landscape'
  SOLVANE_START=$Start; SOLVANE_HOUR=$Hour; SOLVANE_CLOCK='stop'; SOLVANE_WEATHER='clear'
  ENGINE_WIDTH="$Width"; ENGINE_HEIGHT="$Height"; ENGINE_VERIFY=$out
  ENGINE_VERIFY_FRAMES="$Frames"; ENGINE_VERIFY_SHOTS=$Shots
}
foreach ($k in $Extra.Keys) { $vars[$k] = $Extra[$k] }
foreach ($k in $vars.Keys) { Set-Item "Env:$k" $vars[$k] }
Set-Content $lock (Get-Date -Format o)
$sw = [Diagnostics.Stopwatch]::StartNew()
try {
  $p = Start-Process 'C:\Projekte\Solvane-film\target\release\solvane.exe' -WorkingDirectory 'C:\Projekte\Solvane-film\game' `
    -RedirectStandardOutput "$out\stdout.txt" -RedirectStandardError "$out\stderr.txt" -PassThru
  $null = $p.Handle
  if ($p.WaitForExit($LimitMin * 60000)) { "exit code $($p.ExitCode)" }
  else { "TIME LIMIT of $LimitMin min reached, stopping my own process $($p.Id)"; $p.Kill(); $p.WaitForExit() }
} finally { Remove-Item $lock -ErrorAction SilentlyContinue }
"wall time $([math]::Round($sw.Elapsed.TotalSeconds,1)) s; locked: $([bool](Get-Process LogonUI -ErrorAction SilentlyContinue))"
Get-ChildItem $out | Sort-Object LastWriteTime | ForEach-Object { "{0:HH:mm:ss.fff}  {1,10}  {2}" -f $_.LastWriteTime, $_.Length, $_.Name }
