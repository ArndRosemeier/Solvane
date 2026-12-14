# Build the one-file WinForms launcher against the Windows inbox framework.
$ErrorActionPreference = 'Stop'
$csc = "$env:WINDIR/Microsoft.NET/Framework64/v4.0.30319/csc.exe"
$libs = '/reference:System.IO.Compression.dll,System.IO.Compression.FileSystem.dll,System.Windows.Forms.dll,System.Drawing.dll'
& $csc /nologo /codepage:65001 /warnaserror /optimize+ /platform:x64 /target:winexe /out:Play-Solvane.exe "/win32icon:$PSScriptRoot/Solvane.ico" $libs "$PSScriptRoot/Install.cs" "$PSScriptRoot/Launcher.cs"
if ($LASTEXITCODE) { exit $LASTEXITCODE }
& $csc /nologo /warnaserror /codepage:65001 /out:Check.exe $libs "$PSScriptRoot/Install.cs" "$PSScriptRoot/Check.cs"
if ($LASTEXITCODE) { exit $LASTEXITCODE }
python -B "$PSScriptRoot/test_pack.py" Check.exe
exit $LASTEXITCODE
