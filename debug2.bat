@echo off
setlocal EnableDelayedExpansion
title SED Panel CEP v3.5 - Deep Debug

echo.
echo  =====================================================
echo   SED Panel CEP v3.5 - Deep Debug
echo  =====================================================
echo.

set "LOG=%~dp0debug2_log.txt"

(
echo ==========================================
echo SED Panel CEP v3.5 Deep Debug Log
echo Waktu: %date% %time%
echo ==========================================
echo.

echo === VERSI WINDOWS ===
ver
echo.

echo === AFTER EFFECTS - SEMUA LOKASI ===
echo Mencari AfterFX.exe di semua drive...
for %%d in (C D E F) do (
    if exist "%%d:\" (
        echo [Cari di %%d:\Program Files\Adobe\]
        dir "%%d:\Program Files\Adobe\" /b /ad 2>nul | findstr /i "after"
        dir "%%d:\Program Files (x86)\Adobe\" /b /ad 2>nul | findstr /i "after"
    )
)
echo.

echo === REGISTRY - AE APP PATH ===
reg query "HKEY_LOCAL_MACHINE\SOFTWARE\Adobe\After Effects" 2>nul
reg query "HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Adobe\After Effects" 2>nul
reg query "HKEY_CURRENT_USER\SOFTWARE\Adobe\After Effects" 2>nul
echo.

echo === REGISTRY - SEMUA CSXS HKLM ===
reg query "HKEY_LOCAL_MACHINE\SOFTWARE\Adobe" /k 2>nul | findstr /i "csxs"
reg query "HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Adobe" /k 2>nul | findstr /i "csxs"
echo.

echo === REGISTRY - SEMUA CSXS HKCU ===
reg query "HKEY_CURRENT_USER\SOFTWARE\Adobe" /k 2>nul | findstr /i "csxs"
echo.

echo === REGISTRY - SED PANEL SETTINGS ===
reg query "HKEY_CURRENT_USER\SOFTWARE\Adobe\CSXS.12" 2>nul | findstr /i "sed\|player"
echo.

echo === CEP LOG AE ===
set "CEPLOG=%APPDATA%\Adobe\CEP"
echo CEP folder: %CEPLOG%
if exist "%CEPLOG%" (
    dir "%CEPLOG%" /b /s 2>nul | findstr /i "\.log"
    echo.
    for %%f in ("%CEPLOG%\*.log") do (
        echo --- %%f ---
        type "%%f" 2>nul
        echo.
    )
) else (
    echo CEP folder tidak ada
)
echo.

echo === SED PANEL TEMP THUMBNAIL ===
set "TMP1=%APPDATA%\Adobe\CEP\extensions\com.heosan.sedpanel\jsx\Temp_thumbnail"
set "TMP2=%TEMP%\sed_panel_tmp"
if exist "%TMP1%" (
    echo Temp 1 ditemukan: %TMP1%
    dir "%TMP1%" /b 2>nul
) else (
    echo Temp 1 tidak ada: %TMP1%
)
if exist "%TMP2%" (
    echo Temp 2 ditemukan: %TMP2%
    dir "%TMP2%" /b 2>nul
) else (
    echo Temp 2 tidak ada: %TMP2%
)
echo.

echo === ADOBE APP MANAGER ===
reg query "HKEY_LOCAL_MACHINE\SOFTWARE\Adobe\Adobe Creative Cloud" 2>nul
reg query "HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Adobe\Adobe Creative Cloud" 2>nul
echo.

) > "%LOG%" 2>&1

echo  Log disimpan ke: %LOG%
echo.
type "%LOG%"
echo.
pause
