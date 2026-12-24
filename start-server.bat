@echo off
rem Double-click to run a Solvane server: opens a window to name it, choose how it plays and
rem start it (server_launcher\launcher.pyw). It needs Python 3.9 or newer and says so when it is missing.
setlocal
title Solvane server
set "APP=%~dp0server_launcher\launcher.pyw"
if not exist "%APP%" goto :unpacked

set "PY="
call :try py -3
call :try python
for /d %%D in ("%LOCALAPPDATA%\Programs\Python\Python3*" "%ProgramFiles%\Python3*") do call :try "%%~D\python.exe"
if not defined PY goto :nopython

%PY% "%APP%" --detach
if errorlevel 1 goto :failed
exit /b 0

rem Is this a Python that can run the launcher? The first one that can is taken.
:try
if defined PY exit /b 0
%* -c "import sys, tkinter; sys.exit(sys.version_info < (3, 9))" >nul 2>nul
if not errorlevel 1 set PY=%*
exit /b 0

:nopython
echo.
echo   The Solvane server window needs Python, a free program that is not on this computer yet.
echo.
echo   1. Press a key: the Python download page opens.
echo   2. Click the yellow Download button, open the file and click Install Now.
echo   3. Double-click start-server.bat again.
echo.
pause
start "" "https://www.python.org/downloads/"
exit /b 1

:unpacked
echo.
echo   The folder server_launcher is missing beside this file.
echo   If you opened it inside a ZIP file: right-click the ZIP, choose Extract All, and start it from there.
echo.
pause
exit /b 1

:failed
echo.
echo   The server window did not open. Send a screenshot of this window to the makers of Solvane.
echo.
pause
exit /b 1
