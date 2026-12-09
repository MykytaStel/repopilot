#!/usr/bin/env sh
# Cursor sessionStart: create one versioned record for this worktree session.
input=$(cat)
quiet() { echo '{}'; exit 0; }
unavailable() { echo "RepoPilot: session review unavailable; $1" >&2; quiet; }
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || quiet
root=$(git rev-parse --show-toplevel 2>/dev/null) || quiet
# --- shared: session identity and raised-signal reset ---
session_id=$(printf '%s' "$input" | tr -d '\n' | sed -n 's/.*"session_id"[[:space:]]*:[[:space:]]*"\([^"\\]*\)".*/\1/p')
if [ -n "$session_id" ]; then
  raised_hash=$(printf '%s' "$session_id" | git -C "$root" hash-object --stdin 2>/dev/null) || raised_hash=""
  raised=$(git -C "$root" rev-parse --git-path "repopilot-raised-signals-$raised_hash" 2>/dev/null) || raised=""
  case "$raised" in /* | '') ;; *) raised="$root/$raised" ;; esac
  [ -z "$raised" ] || rm -f "$raised" 2>/dev/null
fi
# --- end shared ---
[ -n "$session_id" ] || unavailable "hook input has no stable session_id."
command -v repopilot >/dev/null 2>&1 || unavailable "install the repopilot CLI (0.24 or newer) on PATH."
version=$(repopilot --version 2>/dev/null) || version=""
if ! printf '%s\n' "$version" | awk '
  $1 == "repopilot" { split($2, v, "."); ready = v[1] ~ /^[0-9]+$/ && v[2] ~ /^[0-9]+$/ && (v[1]+0 > 0 || v[2]+0 >= 24) }
  END { exit !ready }
'; then
  unavailable "repopilot on PATH must be 0.24 or newer. Check repopilot --version."
fi
if ! repopilot snapshot --help 2>/dev/null | grep -q -- '--transition'; then
  unavailable "update the CLI to one that supports versioned session transitions."
fi
error=$(repopilot snapshot "$root" --transition start --client cursor --session-id "$session_id" 2>&1 >/dev/null) ||
  unavailable "$error"
quiet
