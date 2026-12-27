#!/usr/bin/env bash
# Checks one block of blocks.json with the installed Rex: compat/check.sh NAME CLONE RESULT
# This runs other people's code. Only use it on a computer that has nothing to lose.
set -euo pipefail
NAME=$1 CLONE=$(cd "$2" && pwd) RESULT=$(realpath -m "$3")
[[ ${CI:-} == true ]] || { echo "This is for CI, because it runs other people's code." >&2; exit 1; }
BLOCK=$(jq -e --arg name "$NAME" '.[] | select(.name == $name)' "$(dirname "$0")/blocks.json")
DIR=$(jq -r '.dir // empty' <<<"$BLOCK")
LOG=$(mktemp)
if [[ -n $DIR ]]; then
  CHECK=(rexkit check)
  cd "$CLONE/$DIR"
else
  CONFIG=$(mktemp -d)
  while IFS=$'\t' read -r from to; do
    mkdir -p "$(dirname "$CONFIG/$to")"
    cp -R "$CLONE/$from" "$CONFIG/$to"
  done < <(jq -r '.copy | to_entries[] | [.key, .value] | @tsv' <<<"$BLOCK")
  rm -rf "$CONFIG"/*/.git
  jq -r .init <<<"$BLOCK" >"$CONFIG/init.lua"
  CHECK=(rexkit check --config "$CONFIG" "$(jq -r .flavor <<<"$BLOCK")")
fi
OK=true
timeout 600 "${CHECK[@]}" >"$LOG" 2>&1 || OK=false
cat "$LOG"
ERROR=$([[ $OK == true ]] || grep -m1 '^error' "$LOG" || tail -1 "$LOG")
jq -n --arg name "$NAME" --argjson ok "$OK" --arg error "$ERROR" \
  --arg rex "$(rex version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+[0-9A-Za-z.+-]*' | head -1)" \
  --arg commit "$(git -C "$CLONE" rev-parse --short=10 HEAD)" \
  '{name: $name, ok: $ok, error: $error, rex: $rex, commit: $commit}' >"$RESULT"
