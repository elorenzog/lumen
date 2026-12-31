@echo off
setlocal
cd /d "%~dp0"
if not exist "Lumen.exe" (
    cargo build --locked --release
    if errorlevel 1 goto failed
    copy /y "target\release\lumen-app.exe" "Lumen.exe" >nul
    if errorlevel 1 goto failed
)
start "" "%~dp0Lumen.exe" --simulate
exit /b 0
:failed
echo No se pudo compilar LUMEN. Consulta README.md para verificar los requisitos.
pause
exit /b 1
