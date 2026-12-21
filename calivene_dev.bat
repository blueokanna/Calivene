@echo off
setlocal
pushd "%~dp0tools\dev" || exit /b 1
call dart run calivene_internal:calivene_dev %*
set "CALIVENE_DEV_EXIT=%ERRORLEVEL%"
popd
exit /b %CALIVENE_DEV_EXIT%
