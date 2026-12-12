@echo off
cd /d "%~dp0"

echo === Loading MSVC build environment ===
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat" x86_amd64
if errorlevel 1 (
  echo [ERROR] vcvarsall failed. Check VS BuildTools install.
  pause
  exit /b 1
)

set "PATH=C:\Users\14767\.cargo\bin;%PATH%"
rem vcvars only added ucrt; add Windows SDK um\x64 (kernel32.lib etc.)
set "LIB=%LIB%;C:\Program Files (x86)\Windows Kits\10\Lib\10.0.22621.0\um\x64"
rem give MSVC a clean writable temp dir (avoids Permission denied on cl.exe temp files)
set "TMP=%~dp0.tmp"
set "TEMP=%~dp0.tmp"
if not exist "%TMP%" mkdir "%TMP%"
rem use a dedicated WebView2 user data folder (avoids E_UNEXPECTED init failure)
set "WEBVIEW2_USER_DATA_FOLDER=%~dp0.webview2"
if not exist "%WEBVIEW2_USER_DATA_FOLDER%" mkdir "%WEBVIEW2_USER_DATA_FOLDER%"

echo === Starting Tauri dev ===
call npm run tauri dev
pause
