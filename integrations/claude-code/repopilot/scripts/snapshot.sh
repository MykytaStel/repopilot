#!/usr/bin/env sh
# Start or resume the named worktree session. The CLI owns the versioned record.
input=$(cat)
client=${1:-claude-code}
transition=start
case "$input" in
  *'"source":"resume"'* | *'"source": "resume"'* | *'"source":"compact"'* | *'"source": "compact"'*)
    transition=resume ;;
esac
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || exit 0
root=$(git rev-parse --show-toplevel 2>/dev/null) || exit 0
# --- shared: session identity and raised-signal reset ---
session_id=$(printf '%s' "$input" | tr -d '\n' | sed -n 's/.*"session_id"[[:space:]]*:[[:space:]]*"\([^"\\]*\)".*/\1/p')
if [ -n "$session_id" ]; then
  raised_hash=$(printf '%s' "$session_id" | git -C "$root" hash-object --stdin 2>/dev/null) || raised_hash=""
  raised=$(git -C "$root" rev-parse --git-path "repopilot-raised-signals-$raised_hash" 2>/dev/null) || raised=""
  case "$raised" in /* | '') ;; *) raised="$root/$raised" ;; esac
  [ -z "$raised" ] || rm -f "$raised" 2>/dev/null
fi
# --- end shared ---
if [ -z "$session_id" ]; then
  echo "RepoPilot: session review unavailable; hook input has no stable session_id." >&2
  exit 0
fi
command -v repopilot >/dev/null 2>&1 || {
  echo "RepoPilot: session review unavailable; install the repopilot CLI (0.24 or newer) on PATH." >&2
  exit 0
}
version=$(repopilot --version 2>/dev/null) || version=""
if ! printf '%s\n' "$version" | awk '
  $1 == "repopilot" { split($2, v, "."); ready = v[1] ~ /^[0-9]+$/ && v[2] ~ /^[0-9]+$/ && (v[1]+0 > 0 || v[2]+0 >= 24) }
  END { exit !ready }
'; then
  echo "RepoPilot: session review unavailable; repopilot on PATH must be 0.24 or newer." >&2
  exit 0
fi
if ! repopilot snapshot --help 2>/dev/null | grep -q -- '--transition'; then
  echo "RepoPilot: session review unavailable; update the CLI to one that supports versioned session transitions." >&2
  exit 0
fi
error=$(repopilot snapshot "$root" --transition "$transition" --client "$client" --session-id "$session_id" 2>&1 >/dev/null) || {
  echo "RepoPilot: session review unavailable; $error" >&2
  exit 0
}
exit 0
