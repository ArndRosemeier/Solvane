# One muted film run (SOLVANE_DEMO=film). Lock, time limit, own process only.
param(
  [Parameter(Mandatory)][string]$Script, [Parameter(Mandatory)][string]$Out,
  [int]$Width = 2048, [int]$Height = 1152, [string]$Dt = '0.0333333', [int]$LimitMin = 60
)
$runs = 'C:\Projekte\_runs'; $base = "$runs\webfilm"; $lock = "$runs\webfilm-test.lock"
if (-not (Test-Path $Script)) { "no script $Script"; exit 4 }
if (Test-Path $Out) { "output folder $Out exists already, pick a new name"; exit 4 }
# Raw pictures of one scene take about 2 GB: wait up to 40 minutes for room rather than break off half way.
for ($i = 0; $i -lt 240 -and (Get-PSDrive C).Free -lt 9GB; $i++) {
  if ($i % 30 -eq 0) { "only $([math]::Round((Get-PSDrive C).Free / 1GB, 1)) GB free on C, waiting" }; Start-Sleep 10 }
if ((Get-PSDrive C).Free -lt 9GB) { 'DISK: less than 9 GB free on C after 40 minutes, not started'; exit 6 }
$fresh = @(Get-ChildItem $runs -Filter *.lock | Where-Object { $_.LastWriteTime -gt (Get-Date).AddMinutes(-60) })
if (($fresh.Name -like '*-bench.lock') -or $fresh.Count -ge 2 -or ($fresh.Name -contains 'webfilm-test.lock')) {
  "WAIT: locks: $($fresh.Name -join ', ')"; exit 3 }
Get-ChildItem Env: | Where-Object Name -match '^(SOLVANE|ENGINE)_' | ForEach-Object { Remove-Item "Env:$($_.Name)" }
New-Item -ItemType Directory -Force "$base\saves", $Out | Out-Null
$env:SOLVANE_DEMO = 'film'; $env:SOLVANE_FILM = (Resolve-Path $Script).Path; $env:SOLVANE_FILM_OUT = $Out
$env:ENGINE_SHADOW_REFRESH = '1'  # every shadow in every frame, or fast bodies flicker in their own old shadow
$env:SOLVANE_MUTE = '1'; $env:SOLVANE_SAVES = "$base\saves"
$env:ENGINE_FIXED_DT = $Dt; $env:ENGINE_WIDTH = "$Width"; $env:ENGINE_HEIGHT = "$Height"
# Engine switches for one run, e.g. FILM_EXTRA='ENGINE_SHADOW_REFRESH=1 ENGINE_FAR_SHADOWS=0'
foreach ($kv in ("$env:FILM_EXTRA" -split ' ' | Where-Object { $_ })) { $k, $v = $kv -split '=', 2; Set-Item "Env:$k" $v; "switch for the game: $k=$v" }
Set-Content $lock (Get-Date -Format o)
$sw = [Diagnostics.Stopwatch]::StartNew(); $code = 9; $low = 0
try {
  $p = Start-Process 'C:\Projekte\Solvane-film\target\release\solvane.exe' -WorkingDirectory 'C:\Projekte\Solvane-film\game' `
    -RedirectStandardOutput "$Out\stdout.txt" -RedirectStandardError "$Out\stderr.txt" -PassThru
  $null = $p.Handle
  $why = $null
  while (-not $p.WaitForExit(3000)) {
    if ($sw.Elapsed.TotalMinutes -gt $LimitMin) { $why = "TIME LIMIT of $LimitMin min" }
    elseif ((Get-PSDrive C).Free -lt 6GB) { $why = 'DISK: less than 6 GB free' }
    # Never starve the PC: stop my own game when under 0.8 GB of commit is left on three looks in a row.
    $low = if ((Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory -lt 2MB) { $low + 1 } else { 0 }
    if (-not $why -and $low -ge 2) { $why = 'MEMORY: almost none left' }
    elseif (-not $why -and (Select-String -Path "$Out\stderr.txt" -SimpleMatch 'The game stopped' -Quiet)) { $why = 'FAILED: the game stopped with an error' }
    if ($why) { "$why, stopping my own process $($p.Id)"; $p.Kill(); $p.WaitForExit(); break }
    if ($sw.Elapsed.TotalMinutes -gt 50) { (Get-Item $lock).LastWriteTime = Get-Date }
  }
  if (-not $why) { $code = $p.ExitCode; "exit code $code" }
} finally { Remove-Item $lock -ErrorAction SilentlyContinue }
"wall time $([math]::Round($sw.Elapsed.TotalMinutes,1)) min; pictures: $(@(Get-ChildItem $Out -Recurse -Filter *.png).Count); locked: $([bool](Get-Process LogonUI -ErrorAction SilentlyContinue))"
"--- not loaded in time / errors"
Select-String -Path "$Out\std*.txt" -Pattern 'never came in|panic|error|refused|lost' | Select-Object -First 40 | ForEach-Object Line
"--- end of stderr"; Get-Content "$Out\stderr.txt" -Tail 8
exit $code
