@echo off
setlocal EnableExtensions DisableDelayedExpansion
title Solvane Alpha
if not defined LOCALAPPDATA goto :location
set "game=%LOCALAPPDATA%\SolvaneAlpha\game"
set "remote=https://github.com/ArndRosemeier/Solvane.git"
set "PATH=%PATH%;%ProgramFiles%\Git\cmd;%USERPROFILE%\.cargo\bin"
cd /d "%SystemRoot%\System32" || goto :location
where.exe git.exe >nul 2>nul || goto :git
where.exe cargo.exe >nul 2>nul || goto :rust
if exist "%game%" goto :check
echo Downloading Solvane from GitHub. This is several gigabytes.
git.exe clone --depth 1 --branch main --single-branch "%remote%" "%game%" || goto :download

:check
if not exist "%game%\.git\HEAD" goto :location
powershell.exe -NoProfile -Command "if ((git.exe -C $env:game remote get-url origin) -cne $env:remote) { exit 1 }" || goto :location
git.exe -C "%game%" ls-files --error-unmatch start.bat tools/start.ps1 >nul 2>nul || goto :location
if not exist "%game%\tools\start.ps1" goto :location
if not exist "%game%\start.bat" goto :location
git.exe -C "%game%" diff --quiet HEAD -- start.bat tools/start.ps1 || goto :location
cd /d "%game%" || goto :location
call start.bat
exit /b %errorlevel%

:git
echo Install Git for Windows from https://git-scm.com/download/win
goto :error
:rust
echo Install Rust from https://rustup.rs and the Visual Studio C++ build tools.
goto :error
:location
echo Cannot use the game folder. Check the location and launcher files.
echo Your existing files have been left in place.
goto :error
:download
echo Download failed. Check free disk space and your connection to GitHub.
:error
echo Game folder "%game%"
echo See README.txt for setup help.
pause
exit /b 1
