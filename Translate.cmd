@echo off
setlocal
cd /d "%~dp0"
set "PY=%LOCALAPPDATA%\Programs\Python\Python315\python.exe"
if not exist "%PY%" (
  echo Python 3.15 was not found at "%PY%".
  exit /b 1
)
if /i "%~1"=="draft" (
  "%PY%" -I -B tools\port\translate.py
  exit /b
)
if /i "%~1"=="packet" (
  "%PY%" -I -B tools\port\translate.py packet "%~2"
  exit /b
)
echo Usage: Translate.cmd draft            Write the reference draft to .port\draft\mechanical
echo        Translate.cmd packet M020-021  Export the Kotlin and current Rust of one task
echo.
echo The automatic Qwen repair pass is retired. It expects the old folder layout and builds
echo offline without dependencies. The script is still in tools\port\selective.py.
exit /b 2
