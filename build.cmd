@echo off
rem Builds the editor. ASIO needs the Visual Studio C++ environment loaded.
setlocal
rem A stray quote in PATH makes vcvars64.bat fail.
set "PATH=%PATH:"=%"
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
for /f "usebackq delims=" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VS=%%i"
call "%VS%\VC\Auxiliary\Build\vcvars64.bat" >nul
cd /d "%~dp0"
rem What ASIO support needs: LLVM for the bindings, and Steinberg's SDK. Forward slashes, as
rem bindgen reads a backslash as an escape.
set "SDK=%~dp0asio_sdk"
set "SDK=%SDK:\=/%"
if not defined LIBCLANG_PATH set "LIBCLANG_PATH=C:/Program Files/LLVM/bin"
set "CPAL_ASIO_DIR=%SDK%"
rem SDK 2.3.5 includes "host/pc/asiolist.h" from its root, which the asio-sys build does not add.
set "CXXFLAGS=-I%SDK%"
set "BINDGEN_EXTRA_CLANG_ARGS=-I%SDK%"
cargo %*