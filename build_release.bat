@echo off
setlocal
set "MINGW_BIN=%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained"
set "LLD_BIN=%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin"
set "PATH=%MINGW_BIN%;%LLD_BIN%;%PATH%"
echo [ONYX] Building native release binary...
cargo build --release
if %ERRORLEVEL% NEQ 0 (
    echo [ONYX] Build failed with code %ERRORLEVEL%
    exit /b %ERRORLEVEL%
)
for /f "delims=" %%F in ('dir /b /s "target\release\build\WebView2Loader.dll" 2^>nul ^| findstr /i "\\x64\\WebView2Loader.dll"') do (
    copy /Y "%%F" "target\release\WebView2Loader.dll" >nul
    copy /Y "%%F" "WebView2Loader.dll" >nul
)
echo [ONYX] Applying application icon...
cargo build --release --manifest-path "tools\iconize\Cargo.toml"
if %ERRORLEVEL% EQU 0 (
    "tools\iconize\target\release\iconize.exe" "target\release\onyx.exe" "assets\logo.ico"
)
echo [ONYX] Binary ready: target\release\onyx.exe
endlocal
