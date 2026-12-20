@echo off
cd /d "%~dp0"
python web\launch.py %*
if errorlevel 1 pause
