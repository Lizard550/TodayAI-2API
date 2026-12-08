#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

BIN="target/release/todaybridge-bot"

build() {
  cargo build --release 2>/dev/null
}

case "${1:-run}" in
  build)      build ;;
  run)        [[ -x "$BIN" ]] || build ; exec "$BIN" run ;;
  keys)       [[ -x "$BIN" ]] || build ; exec "$BIN" key "${@:2}" ;;
  login)      [[ -x "$BIN" ]] || build ; exec "$BIN" login "${@:2}" ;;
  login-poll) [[ -x "$BIN" ]] || build ; exec "$BIN" login-poll "${@:2}" ;;
  login-code) [[ -x "$BIN" ]] || build ; exec "$BIN" login-code --link "${2:-}" ;;
  probe)      [[ -x "$BIN" ]] || build ; exec "$BIN" probe ;;
  trace)      [[ -x "$BIN" ]] || build ; exec "$BIN" trace "${2:-hi}" ;;
  tunnel)     [[ -x "$BIN" ]] || build ; exec "$BIN" tunnel start ;;
  status)     [[ -x "$BIN" ]] || build ; exec "$BIN" tunnel status ;;
  bg)         [[ -x "$BIN" ]] || build ; nohup "$BIN" run > bridge.log 2>&1 & echo "started in background, log bridge.log" ;;
  screen)     [[ -x "$BIN" ]] || build ; command -v screen >/dev/null && screen -S todaybridge "$BIN" run || echo "screen is not installed" ;;
  stop)
              if [[ "${2:-}" == "tunnel" ]]; then
                [[ -x "$BIN" ]] || build
                exec "$BIN" tunnel stop
              fi
              pkill -f "$BIN run" && echo "bridge stopped" || echo "no bridge process was running" ;;
  kill)
              if [[ "${2:-}" == "tunnel" ]]; then
                [[ -x "$BIN" ]] || build
                exec "$BIN" tunnel stop
              fi
              pkill -f "$BIN run" && echo "bridge stopped" || echo "no bridge process was running" ;;
  *)          echo "usage: ./run.sh build|run|keys|login|login-poll|login-code|probe|trace|tunnel|status|bg|screen|stop|kill [tunnel]" ;;
esac
