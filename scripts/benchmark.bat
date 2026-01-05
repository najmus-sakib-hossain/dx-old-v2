@echo off
REM DX Benchmark Script for Windows
REM Benchmarks both DX Serializer and DX Markdown

setlocal enabledelayedexpansion

REM Default paths
set "SCRIPT_DIR=%~dp0"
set "ROOT_DIR=%SCRIPT_DIR%.."
set "CLI_PATH=%ROOT_DIR%\target\release\dx-cli.exe"
set "ESSENCE_DIR=%ROOT_DIR%\essence"
set "OUTPUT_DIR=%ROOT_DIR%\.dx\benchmarks"

REM Parse arguments
set "BUILD=false"
set "VERBOSE=false"

:parse_args
if "%~1"=="" goto :main
if /i "%~1"=="-b" set "BUILD=true" & shift & goto :parse_args
if /i "%~1"=="--build" set "BUILD=true" & shift & goto :parse_args
if /i "%~1"=="-v" set "VERBOSE=true" & shift & goto :parse_args
if /i "%~1"=="--verbose" set "VERBOSE=true" & shift & goto :parse_args
if /i "%~1"=="-h" goto :help
if /i "%~1"=="--help" goto :help
shift
goto :parse_args

:help
echo Usage: %~nx0 [OPTIONS]
echo.
echo Options:
echo   -b, --build       Build the CLI before running benchmarks
echo   -v, --verbose     Show detailed output
echo   -h, --help        Show this help message
echo.
exit /b 0

:main
echo.
echo ================================================================
echo                     DX BENCHMARK SUITE
echo ================================================================
echo.

REM Build if requested
if "%BUILD%"=="true" (
    echo [*] Building DX CLI...
    cd /d "%ROOT_DIR%"
    cargo build --release --package dx-cli
    if errorlevel 1 (
        echo [!] Build failed
        exit /b 1
    )
    echo [+] Build complete
    echo.
)

REM Check CLI exists
if not exist "%CLI_PATH%" (
    echo [!] CLI not found at %CLI_PATH%
    echo     Run with -b flag to build first
    exit /b 1
)

REM Create output directory
if not exist "%OUTPUT_DIR%" mkdir "%OUTPUT_DIR%"

REM Get timestamp
for /f "tokens=2 delims==" %%I in ('wmic os get localdatetime /value') do set "datetime=%%I"
set "TIMESTAMP=%datetime:~0,8%_%datetime:~8,6%"

echo [*] Configuration:
echo     CLI:        %CLI_PATH%
echo     Input:      %ESSENCE_DIR%
echo     Output:     %OUTPUT_DIR%
echo.

REM ============================================================================
REM DX MARKDOWN BENCHMARK
REM ============================================================================

echo ----------------------------------------------------------------
echo                    DX MARKDOWN BENCHMARK
echo ----------------------------------------------------------------
echo.

set "DXM_OUTPUT=%OUTPUT_DIR%\dxm_benchmark_%TIMESTAMP%.md"

echo [*] Running DX Markdown benchmark...
"%CLI_PATH%" dxm benchmark "%ESSENCE_DIR%" > "%DXM_OUTPUT%" 2>&1

echo [+] DX Markdown Results saved to: %DXM_OUTPUT%
echo.

if "%VERBOSE%"=="true" (
    echo --- Preview ---
    type "%DXM_OUTPUT%" | findstr /n "." | findstr /b "[1-2][0-9]:"
    echo.
)

REM ============================================================================
REM DX SERIALIZER BENCHMARK
REM ============================================================================

echo ----------------------------------------------------------------
echo                   DX SERIALIZER BENCHMARK
echo ----------------------------------------------------------------
echo.

set "DXS_OUTPUT=%OUTPUT_DIR%\dxs_benchmark_%TIMESTAMP%.md"

echo [*] Running DX Serializer benchmark...
"%CLI_PATH%" dxs benchmark "%ESSENCE_DIR%" > "%DXS_OUTPUT%" 2>&1

echo [+] DX Serializer Results saved to: %DXS_OUTPUT%
echo.

if "%VERBOSE%"=="true" (
    echo --- Preview ---
    type "%DXS_OUTPUT%" | findstr /n "." | findstr /b "[1-2][0-9]:"
    echo.
)

REM ============================================================================
REM SUMMARY
REM ============================================================================

echo ================================================================
echo                       BENCHMARK COMPLETE
echo ================================================================
echo.
echo Reports saved to:
echo   - %DXM_OUTPUT%
echo   - %DXS_OUTPUT%
echo.

endlocal
