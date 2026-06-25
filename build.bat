@echo off
chcp 65001 >nul
title mini with MinGW

REM Устанавливаем пути к MinGW
set MINGW_DIR=E:\msys64\mingw64
set PATH=%MINGW_DIR%\bin;%PATH%
set CC=%MINGW_DIR%\bin\gcc.exe
set AR=%MINGW_DIR%\bin\ar.exe
set RANLIB=%MINGW_DIR%\bin\ranlib.exe

cargo clean
cargo build --release --target x86_64-pc-windows-gnu

echo.
pause