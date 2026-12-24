@echo off
setlocal
cd /d "%~dp0"
if not exist "LUMEN-GPUI.exe" (
    cargo build --locked --release
    if errorlevel 1 goto failed
    copy /y "target\release\lumen-app.exe" "LUMEN-GPUI.exe" >nul
    if errorlevel 1 goto failed
)
start "" "%~dp0LUMEN-GPUI.exe" --simulate
exit /b 0
:failed
echo No se pudo compilar LUMEN. Consulta README.md para verificar los requisitos.
pause
exit /b 1
