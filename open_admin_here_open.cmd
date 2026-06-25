@echo off
set "SCRIPT_DIR=%~dp0"
set "SCRIPT_DIR=%SCRIPT_DIR:~0,-1%"

:: Запускаем Dream Terminal с правами администратора
:: Передаем директорию как первый аргумент
powershell -Command "Start-Process 'C:\Windows\System32\dream-terminal.exe' -Verb RunAs -ArgumentList '\`\"%SCRIPT_DIR%\`\"'"