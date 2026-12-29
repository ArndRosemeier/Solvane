@echo off
rem Double-click to play the current Solvane: updates Solvane (with its assets) to the last version that passed its checks,
rem builds the game in release and starts it. The work is in tools\start.ps1; on a problem this
rem window stays open with the message.
rem Everything is on one line on purpose: the update may rewrite this file while it runs.
title Solvane & powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0tools\start.ps1" %* || pause & exit /b
