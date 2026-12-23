@echo off
rem Builds the editor. ASIO needs the Visual Studio C++ environment loaded.
setlocal
rem A stray quote in PATH makes vcvars64.bat fail.
set "PATH=%PATH:"=%"
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
for /f "usebackq delims=" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VS=%%i"
call "%VS%\VC\Auxiliary\Build\vcvars64.bat" >nul
cd /d "%~dp0"
cargo %*