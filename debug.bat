@echo off
setlocal EnableDelayedExpansion
title SED Panel CEP v3.5 - Debug Info

echo.
echo  =====================================================
echo   SED Panel CEP  v3.5  ^|  Debug Diagnostic
echo  =====================================================
echo.

:: ── 1. Cek folder instalasi ───────────────────────────────
echo  [1] Folder Instalasi:
set "DEST=%APPDATA%\Adobe\CEP\extensions\com.heosan.sedpanel"
if exist "%DEST%" (
    echo      [OK] Folder ditemukan:
    echo           %DEST%
    echo.
    echo      Isi folder:
    dir "%DEST%" /b 2>nul
    echo.
    if exist "%DEST%\CSXS\manifest.xml" (
        echo      [OK] manifest.xml ada
        :: Cek versi di manifest
        for /f "tokens=*" %%l in ('findstr /i "BundleVersion" "%DEST%\CSXS\manifest.xml" 2^>nul') do (
            echo      Versi: %%l
        )
    ) else (
        echo      [ERROR] manifest.xml TIDAK ADA
    )
    if exist "%DEST%\index.html" (
        echo      [OK] index.html ada
    ) else (
        echo      [ERROR] index.html TIDAK ADA
    )
    for %%F in ("%DEST%\js\CSInterface.js") do (
        echo      CSInterface.js: %%~zF bytes
        if %%~zF LSS 5000 echo      [WARN] CSInterface.js terlalu kecil - mungkin masih stub
    )
) else (
    echo      [ERROR] Folder TIDAK ditemukan di:
    echo           %DEST%
    echo      Jalankan install.bat dulu!
)
echo.

:: ── 2. Cek registry Debug Mode ────────────────────────────
echo  [2] CEP Debug Mode Registry:
for %%v in (4 5 6 7 8 9 10 11 12 13) do (
    set "REG_PATH=HKEY_CURRENT_USER\SOFTWARE\Adobe\CSXS.%%v"
    reg query "!REG_PATH!" /v PlayerDebugMode >nul 2>&1
    if !errorlevel! == 0 (
        for /f "tokens=3" %%d in ('reg query "!REG_PATH!" /v PlayerDebugMode 2^>nul ^| find "PlayerDebugMode"') do (
            echo      CSXS.%%v  PlayerDebugMode = %%d
        )
    ) else (
        echo      CSXS.%%v  [tidak ada]
    )
)
echo.

:: ── 3. Cek versi AE yang terinstall ──────────────────────
echo  [3] After Effects terinstall:
set "AE_FOUND=0"
for %%y in (2026 2025 2024 2023 2022 2021 2020 2019) do (
    set "AE_PATH=C:\Program Files\Adobe\Adobe After Effects %%y\Support Files\AfterFX.exe"
    if exist "!AE_PATH!" (
        echo      [OK] AE %%y ditemukan
        set "AE_FOUND=1"
    )
)
if "!AE_FOUND!" == "0" echo      [WARN] Tidak ada AE ditemukan di path default
echo.

:: ── 4. Cek manifest.xml isi ──────────────────────────────
echo  [4] Isi manifest.xml:
if exist "%DEST%\CSXS\manifest.xml" (
    type "%DEST%\CSXS\manifest.xml"
) else (
    echo      [SKIP] manifest.xml tidak ada
)
echo.

:: ── 5. Cek semua extension yang terinstall ────────────────
echo  [5] Semua CEP Extension terinstall:
set "CEP_DIR=%APPDATA%\Adobe\CEP\extensions"
if exist "%CEP_DIR%" (
    dir "%CEP_DIR%\com.heosan.sedpanel" /b /ad 2>nul >nul 2>&1 && echo   [OK] com.heosan.sedpanel terinstall || echo   [!!] com.heosan.sedpanel TIDAK ditemukan
) else (
    echo      Folder extensions tidak ada
)
echo.

:: ── 6. Cek versi CEP di registry ─────────────────────────
echo  [6] Versi CEP Adobe di registry (HKLM):
for %%v in (4 5 6 7 8 9 10 11 12 13) do (
    reg query "HKEY_LOCAL_MACHINE\SOFTWARE\Adobe\CSXS.%%v" >nul 2>&1
    if !errorlevel! == 0 echo      CSXS.%%v ditemukan di HKLM\SOFTWARE
    reg query "HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Adobe\CSXS.%%v" >nul 2>&1
    if !errorlevel! == 0 echo      CSXS.%%v ditemukan di WOW6432Node
)
echo.

:: ── 7. Cek folder Temp_thumbnail ─────────────────────────
echo  [7] Folder Temp Thumbnail:
set "TMP_PATH=%APPDATA%\Adobe\CEP\extensions\com.heosan.sedpanel\jsx\Temp_thumbnail"
if exist "%TMP_PATH%" (
    echo      [OK] Ditemukan: %TMP_PATH%
    echo      Isi folder ^(max 10^):
    dir "%TMP_PATH%" /b 2>nul | more 2>nul || dir "%TMP_PATH%" /b 2>nul
) else (
    echo      Belum ada / belum pernah generate thumbnail.
)
echo.

:: ── 8. Cek thumb_gen.exe ──────────────────────────────
echo  [8] Thumbnail Generator:
set "FF_PATH=%APPDATA%\Adobe\CEP\extensions\com.heosan.sedpanel\py\thumb_gen.exe"
if exist "%FF_PATH%" (
    for %%F in ("%FF_PATH%") do echo      [OK] thumb_gen.exe ditemukan ^(%%~zF bytes^)
) else (
    echo      [INFO] thumb_gen.exe tidak ada di folder plugin.
    echo      Panel akan pakai AE fallback untuk thumbnail.
)
where ffmpeg >nul 2>&1 && echo      [OK] ffmpeg juga tersedia di PATH sistem. || echo      [INFO] ffmpeg tidak ada di PATH sistem (opsional, tidak wajib).
echo.

:: ── Simpan log ────────────────────────────────────────────
set "LOG=%~dp0debug_log.txt"
echo  Menyimpan log ke: %LOG%
(
    echo SED Panel CEP v3.5 Debug Log
    echo Waktu: %date% %time%
    echo.
    echo === FOLDER INSTALASI ===
    if exist "%DEST%" (
        echo FOUND: %DEST%
        dir "%DEST%" /b /s 2>nul
    ) else (
        echo NOT FOUND: %DEST%
    )
    echo.
    echo === REGISTRY CEP DEBUG MODE ===
    for %%v in (4 5 6 7 8 9 10 11 12 13) do (
        reg query "HKEY_CURRENT_USER\SOFTWARE\Adobe\CSXS.%%v" /v PlayerDebugMode 2>nul
    )
    echo.
    echo === MANIFEST.XML ===
    if exist "%DEST%\CSXS\manifest.xml" type "%DEST%\CSXS\manifest.xml"
    echo.
    echo === CEP EXTENSIONS DIR ===
    dir "%CEP_DIR%\com.heosan.sedpanel" /b /ad 2>nul >nul 2>&1 && echo   [OK] com.heosan.sedpanel terinstall || echo   [!!] com.heosan.sedpanel TIDAK ditemukan
    echo.
    echo === THUMB_GEN.EXE ===
    set "FF_LOG=%APPDATA%\Adobe\CEP\extensions\com.heosan.sedpanel\py\thumb_gen.exe"
    if exist "%FF_LOG%" (
        for %%F in ("%FF_LOG%") do echo thumb_gen.exe FOUND: %%~zF bytes
    ) else (
        echo thumb_gen.exe NOT FOUND in plugin folder - AE fallback will be used
    )
    where ffmpeg 2>nul && echo ffmpeg in PATH: yes || echo ffmpeg in PATH: no
    echo.
    echo === REGISTRY HKLM CSXS ===
    for %%v in (4 5 6 7 8 9 10 11 12 13) do (
        reg query "HKEY_LOCAL_MACHINE\SOFTWARE\Adobe\CSXS.%%v" 2>nul
        reg query "HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Adobe\CSXS.%%v" 2>nul
    )
) > "%LOG%" 2>&1
echo  [OK] Log disimpan.
echo.
echo  =====================================================
echo   Kirim isi debug_log.txt untuk analisis lebih lanjut
echo  =====================================================
echo.
pause
exit /b 0
