@echo off
setlocal
set "MINGW_BIN=%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained"
set "LLD_BIN=%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin"
set "PATH=%MINGW_BIN%;%LLD_BIN%;%PATH%"
echo [ONYX] Building installer...
pushd "%~dp0"
cargo build --release
if %ERRORLEVEL% NEQ 0 (
    echo [ONYX] Installer build failed with code %ERRORLEVEL%
    popd
    exit /b %ERRORLEVEL%
)
popd
echo [ONYX] Installer ready: installer\target\release\Onyx-Setup.exe
endlocal
