@echo off
setlocal enabledelayedexpansion
cd /d "%~dp0"
set BIN=target\release\todaybridge-bot.exe
set CMD=%~1
if "%CMD%"=="" set CMD=run

if /I "%CMD%"=="build" (
  cargo build --release
  goto end
)
if /I "%CMD%"=="tunnel" (
  if not exist "%BIN%" cargo build --release
  "%BIN%" tunnel start
  goto end
)
if /I "%CMD%"=="status" (
  if not exist "%BIN%" cargo build --release
  "%BIN%" tunnel status
  goto end
)
if /I "%CMD%"=="stop" (
  if not exist "%BIN%" cargo build --release
  "%BIN%" tunnel stop
  goto end
)
if /I "%CMD%"=="kill" (
  if /I "%~2"=="tunnel" (
    if not exist "%BIN%" cargo build --release
    "%BIN%" tunnel stop
    goto end
  )
  taskkill /IM todaybridge-bot.exe /F
  goto end
)
if /I "%CMD%"=="keys" (
  if not exist "%BIN%" cargo build --release
  "%BIN%" key %2 %3 %4 %5
  goto end
)
if /I "%CMD%"=="login" (
  if not exist "%BIN%" cargo build --release
  "%BIN%" login %2
  goto end
)
if /I "%CMD%"=="probe" (
  if not exist "%BIN%" cargo build --release
  "%BIN%" probe
  goto end
)
if /I "%CMD%"=="run" (
  if not exist "%BIN%" cargo build --release
  "%BIN%" run
  goto end
)

echo usage: run.bat build or run or keys or login or probe or tunnel or status or stop or kill tunnel
echo.
echo   run           start the bridge in this window
echo   build         build the release binary
echo   tunnel        start a cloudflare tunnel for the configured port
echo   status        show whether a tunnel is live and print the link
echo   stop          stop the tunnel started from this folder
echo   kill tunnel   same as stop, kept for the unix habit
echo   keys          add a client key
echo   login         start a google login
echo   probe         check the account pool

:end
endlocal
