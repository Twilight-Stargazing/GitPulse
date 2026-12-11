@echo off
chcp 65001 >nul
setlocal enabledelayedexpansion
title GitPulse - Build

REM =====================================================================
REM  GitPulse build.bat
REM    build.bat        -> build release + tao bo cai + SHA-256 + latest.json
REM    build.bat dev    -> chay app o che do dev (cargo run)
REM
REM  Luu y: KHONG can tauri-cli. Vi bundle.active=false, chinh
REM  `cargo build --release` tao ra file exe ma Inno Setup dong goi.
REM  (Tauri CLI chi huu ich cho hot-reload khi dev, va rat nang de cai dat.)
REM =====================================================================

REM ---- Cau hinh: noi ban upload bo cai (GitHub Releases) ----
set "BASE_URL=https://github.com/Twilight-Stargazing/GitPulse/releases/latest/download"
REM  So job bien dich. De 1 cho may it RAM (<= 8GB) de tranh het bo nho;
REM  tang len (2, 4, 8...) tren may khoe hon cho build nhanh hon.
set "SO_JOB=1"

cd /d "%~dp0"

if /i "%~1"=="dev" goto :dev

echo ============================================================
echo   GitPulse - Build bo cai
echo ============================================================
echo.

REM ===== BUOC 1: KIEM TRA CONG CU =====
echo [1/6] Kiem tra cong cu...

where cargo >nul 2>nul
if errorlevel 1 (
  echo   [LOI] Khong tim thay "cargo". Hay cai Rust: https://rustup.rs
  goto :fail
)
echo   - cargo: OK

call :find_iscc
if not defined ISCC (
  echo   [LOI] Khong tim thay ISCC.exe cua Inno Setup.
  echo         Hay cai Inno Setup 6/7, hoac dat bien moi truong ISCC_PATH.
  echo         Mac dinh dang tim: D:\file\Inno Setup 7\ISCC.exe
  goto :fail
)
echo   - Inno Setup: !ISCC!
echo.

REM ===== BUOC 2: DOC VERSION TU VERSION + DONG BO =====
echo [2/6] Doc version tu VERSION...
set "VERSION="
set /p VERSION=<VERSION
if not defined VERSION (
  echo   [LOI] Khong doc duoc version tu file VERSION.
  goto :fail
)
REM Dong bo VERSION -> tauri.conf.json + Cargo.toml (nguon version duy nhat la VERSION)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\sync-version.ps1" >nul || (
  echo   [LOI] Dong bo version that bai.
  goto :fail
)
set "NOTES=Ban phat hanh !VERSION! cua GitPulse."
echo   - Version: !VERSION!
echo.

REM ===== BUOC 3: BUILD RELEASE (chi lay exe, khong dong goi cua Tauri) =====
echo [3/6] Build ban release (cargo build --release -j !SO_JOB!)...
pushd src-tauri
cargo build --release -j !SO_JOB!
set "RC=!errorlevel!"
popd
if not "!RC!"=="0" (
  echo   [LOI] Build that bai.
  echo         Neu loi het bo nho ^(out of memory^): giam SO_JOB xuong 1 hoac tang page file.
  goto :fail
)
set "EXE=src-tauri\target\release\gitpulse.exe"
if not exist "!EXE!" (
  echo   [LOI] Khong thay file exe: !EXE!
  goto :fail
)
echo   - exe: !EXE!
echo.

REM ===== BUOC 4: TAO BO CAI BANG INNO SETUP =====
echo [4/6] Tao bo cai bang Inno Setup...
"!ISCC!" /Qp /DMyAppVersion=!VERSION! installer\setup.iss
if errorlevel 1 (
  echo   [LOI] Inno Setup bao loi.
  goto :fail
)
set "SETUP=dist\GitPulse-Setup-!VERSION!.exe"
if not exist "!SETUP!" (
  echo   [LOI] Khong thay bo cai: !SETUP!
  goto :fail
)
echo   - Bo cai: !SETUP!
echo.

REM ===== BUOC 5: TINH SHA-256 =====
echo [5/6] Tinh SHA-256...
set "SHA="
for /f "usebackq delims=" %%h in (`powershell -NoProfile -Command "(Get-FileHash -Algorithm SHA256 '!SETUP!').Hash"`) do set "SHA=%%h"
if not defined SHA (
  echo   [LOI] Khong tinh duoc SHA-256.
  goto :fail
)
for %%A in ("!SETUP!") do set "SIZE=%%~zA"
for /f "usebackq delims=" %%d in (`powershell -NoProfile -Command "(Get-Date).ToUniversalTime().ToString('o')"`) do set "RELEASED=%%d"
echo   - SHA-256: !SHA!
echo.

REM ===== BUOC 6: GHI latest.json =====
echo [6/6] Ghi latest.json...
set "FILENAME=GitPulse-Setup-!VERSION!.exe"
(
  echo {
  echo   "version": "!VERSION!",
  echo   "releasedAt": "!RELEASED!",
  echo   "notes": ["!NOTES!"],
  echo   "installer": {
  echo     "fileName": "!FILENAME!",
  echo     "url": "%BASE_URL%/!FILENAME!",
  echo     "sizeBytes": !SIZE!,
  echo     "sha256": "!SHA!"
  echo   }
  echo }
) > latest.json
echo   - Da ghi latest.json
echo.

echo ============================================================
echo   HOAN TAT!
echo ============================================================
echo   Bo cai : !SETUP!
echo   SHA-256: !SHA!
echo   Size   : !SIZE! bytes
echo.
echo   Can upload len GitHub Releases (hoac noi cung):
echo     1^) !SETUP!
echo     2^) latest.json
echo   Nho sua BASE_URL trong build.bat cho dung user/repo cua ban.
echo.
goto :eof

:dev
echo ============================================================
echo   GitPulse - Dev (cargo run)
echo ============================================================
pushd src-tauri
cargo run -j %SO_JOB%
popd
goto :eof

REM ===== Ham: tim ISCC.exe =====
:find_iscc
set "ISCC="
if defined ISCC_PATH if exist "%ISCC_PATH%" set "ISCC=%ISCC_PATH%"
if defined ISCC goto :eof
for %%P in (
  "D:\file\Inno Setup 7\ISCC.exe"
  "D:\file\Inno Setup 6\ISCC.exe"
  "%ProgramFiles%\Inno Setup 7\ISCC.exe"
  "%ProgramFiles%\Inno Setup 6\ISCC.exe"
  "%ProgramFiles(x86)%\Inno Setup 7\ISCC.exe"
  "%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe"
  "%LocalAppData%\Programs\Inno Setup 7\ISCC.exe"
  "%LocalAppData%\Programs\Inno Setup 6\ISCC.exe"
) do (
  if not defined ISCC if exist %%P set "ISCC=%%~P"
)
goto :eof

:fail
echo.
echo   [DUNG] Build gap loi. Xem thong bao o tren.
exit /b 1
