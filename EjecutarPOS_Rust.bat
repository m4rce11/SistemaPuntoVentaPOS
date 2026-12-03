@echo off
cd /d "%~dp0"
if exist "target\release\navarro-pos.exe" (
    start "" "target\release\navarro-pos.exe"
) else (
    cargo +stable-x86_64-pc-windows-gnu run --release
)
