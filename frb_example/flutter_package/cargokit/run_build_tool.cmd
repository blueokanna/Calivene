@echo off
setlocal
set "DART=dart"
if defined FLUTTER_ROOT set "DART=%FLUTTER_ROOT%\bin\cache\dart-sdk\bin\dart.exe"
"%DART%" "%~dp0run_build_tool.dart" %*
exit /b %ERRORLEVEL%
