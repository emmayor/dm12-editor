@echo off
rem Builds the program, then the installer in dist\.
setlocal
cd /d "%~dp0.."
call .\build.cmd build --release || exit /b 1
for /f "tokens=2 delims== " %%v in ('findstr /b /c:"version = " Cargo.toml') do set "VERSION=%%~v"
set "ISCC=%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe"
if not exist "%ISCC%" set "ISCC=%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe"
if not exist "%ISCC%" (echo Inno Setup 6 is missing: winget install JRSoftware.InnoSetup & exit /b 1)
"%ISCC%" /Qp /DAppVersion=%VERSION% installer\dm12-editor.iss