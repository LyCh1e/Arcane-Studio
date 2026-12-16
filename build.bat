@echo off
rem Builds Agent Studio. Double-click this file, or run "build.bat run" to start the app afterwards.
setlocal
cd /d "%~dp0"
title Building Agent Studio

rem ---- find cargo, which comes with Rust ----
where cargo >nul 2>nul
if not errorlevel 1 goto have_cargo
if exist "%USERPROFILE%\.cargo\bin\cargo.exe" goto add_path

echo.
echo Rust is not installed. It is needed once, to build the app.
choice /c YN /m "Install Rust now with winget"
if errorlevel 2 goto no_rust
winget install --id Rustlang.Rustup -e --accept-source-agreements --accept-package-agreements
if errorlevel 1 goto install_failed

:add_path
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo >nul 2>nul
if errorlevel 1 goto install_failed

:have_cargo
rem a fresh rustup install may have no toolchain picked yet
rustup show active-toolchain >nul 2>nul
if errorlevel 1 call rustup default stable

echo.
echo Building Agent Studio. The first build downloads its parts and takes a few minutes.
echo.
cargo build --release
if errorlevel 1 goto build_failed

set "EXE=%~dp0target\release\agent-studio.exe"
echo.
echo Done. The app is here:
echo   %EXE%
echo.
if /i "%~1"=="run" goto run
choice /c YN /m "Start Agent Studio now"
if errorlevel 2 goto end

:run
start "" "%EXE%"
goto end

:no_rust
echo.
echo Install Rust from https://rustup.rs, then run this file again.
goto fail

:install_failed
echo.
echo Rust could not be installed or found automatically.
echo Install it from https://rustup.rs, open a new window, then run this file again.
goto fail

:build_failed
echo.
echo The build failed. Common causes:
echo  - "link.exe not found": install "Build Tools for Visual Studio" with
echo    "Desktop development with C++" ticked, then run this file again.
echo  - A network error: check your connection and run this file again.
goto fail

:fail
echo.
pause
exit /b 1

:end
endlocal
