@echo off
setlocal
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
cd /d "%~dp0"
cargo build --release -p cube-web --target wasm32-unknown-unknown
if errorlevel 1 exit /b 1
copy /Y "target\wasm32-unknown-unknown\release\cube_web.wasm" "web\cube_web.wasm" >nul
if not exist "web\sfx" mkdir "web\sfx"
if not exist "web\music" mkdir "web\music"
copy /Y "sfx\*.wav" "web\sfx\" >nul
copy /Y "music\*.mp3" "web\music\" >nul
echo Built web\cube_web.wasm + staged sfx/ and music/! Serve the "web" folder (e.g. python -m http.server -d web 8080).
