#!/bin/zsh
# Reproduces the memory numbers in the README.
# usage: scripts/measure-ram.sh [path/to/barwatch]
#   default binary: src-tauri/target/release/barwatch (cargo build --release --features custom-protocol)
set -u
BIN="${1:-src-tauri/target/release/barwatch}"
[ -x "$BIN" ] || { echo "binary not found: $BIN"; exit 1; }
fixture=$(mktemp -d /tmp/topframe-ram.XXXXXX) || exit 1
PID=""
cleanup() {
  [ -z "$PID" ] || { kill "$PID" 2>/dev/null; wait "$PID" 2>/dev/null; }
  rm -rf -- "$fixture"
}
trap cleanup EXIT INT TERM
export TOPFRAME_CONFIG_DIR="$fixture/config"
export TOPFRAME_SOCK="$fixture/monitor.sock"
export TOPFRAME_NO_WELCOME=1 TOPFRAME_ISOLATED=1
mkdir -p "$TOPFRAME_CONFIG_DIR"
printf '%s\n' '{"ping_hosts":["127.0.0.1"],"dns_probe":false,"captive_check":false,"update_check":false,"ui_keep_s":0}' > "$TOPFRAME_CONFIG_DIR/settings.json"
fp() { footprint "$1" 2>/dev/null | sed -n 2p | sed 's/.*Footprint: //'; }
webkit() { ps -axo pid=,comm= | grep -E "com.apple.WebKit\.(WebContent|Networking|GPU)" | awk '{print $1}' | sort; }

echo "== tray process alone (45 s)"
"$BIN" > /dev/null 2>&1 &
PID=$!; sleep 12
a=$(ps -o cputime= -p $PID | tr -d ' '); echo "footprint: $(fp $PID), threads: $(ps -M -p $PID | tail -n +2 | wc -l | tr -d ' ')"
sleep 33; b=$(ps -o cputime= -p $PID | tr -d ' '); echo "cpu time over 33 s: $a -> $b"
kill "$PID"; wait "$PID" 2>/dev/null; PID=""; sleep 1

echo "== with the settings window open, then closed (TOPFRAME_DEBUG closes it after 14 s)"
before=$(webkit)
TOPFRAME_DEBUG=1 "$BIN" --show > /dev/null 2>&1 &
PID=$!; sleep 9
echo "tray: $(fp $PID)"
CH=$(pgrep -f "$BIN --ui settings" | head -1); [ -n "$CH" ] && echo "UI process: $(fp $CH)"
for p in $(comm -13 <(echo "$before") <(webkit)); do echo "WebKit helper $p: $(fp $p)"; done
sleep 12
echo "after close: tray $(fp $PID), leftover WebKit helpers: $(comm -13 <(echo "$before") <(webkit) | tr '\n' ' ')"
kill "$PID"; wait "$PID" 2>/dev/null; PID=""
