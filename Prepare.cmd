@echo off
cd /d "%~dp0"
python web\prepare.py %*
if errorlevel 1 pause
