#!/usr/bin/env bash
# Records demo/pet.gif with VHS (https://github.com/charmbracelet/vhs).
# Uses a throwaway Rex server and config, so your own sessions never appear in it.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build -q -p rexkit-block --example pet
TMP=$(mktemp -d /tmp/rex-demo.XXXXXX)
trap 'kill "${SERVER:-}" 2>/dev/null || true; rm -rf "$TMP"' EXIT
unset REX_BLOCK REX_SESSION
export REX_SERVER="unix://$TMP/s" DEMO_CONFIG="$TMP/config"

mkdir "$DEMO_CONFIG"
touch "$DEMO_CONFIG/init.lua"
rex server run --listen "$REX_SERVER" --state-dir "$TMP/state" --restore=false \
  --config "$DEMO_CONFIG/init.lua" >"$TMP/log" 2>&1 &
SERVER=$!
for _ in $(seq 50); do rex ls >/dev/null 2>&1 && break; sleep 0.1; done
rex new demo </dev/null >/dev/null

export PATH="$PWD/target/debug/examples:$PWD/demo/bin:$PATH"
vhs demo/pet.tape
