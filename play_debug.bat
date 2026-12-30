@echo off
setlocal
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"

if "%~1"=="" (
    cargo run -p cube-app -- --skip-intro
) else (
    cargo run -p cube-app -- --skip-intro --room %~1
)
if errorlevel 1 pause
