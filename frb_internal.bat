@ECHO off
set SCRIPT_PATH=%~dp0
cd /d "%SCRIPT_PATH%\tools\frb_internal"
dart run calivene_internal %*
