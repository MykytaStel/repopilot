#!/usr/bin/env sh
# Start or resume the named worktree session. The CLI owns the versioned record.
input=$(cat)
client=${1:-claude-code}
transition=start
unavailable() {
  message="RepoPilot: baseline not prepared; review not run; gate not run. $1"
  if [ "$client" = gemini-cli ]; then
    printf '{"systemMessage":"%s"}\n' "$message"
  else
    echo "$message" >&2
  fi
  exit 0
}
case "$input" in
  *'"source":"resume"'* | *'"source": "resume"'* | *'"source":"compact"'* | *'"source": "compact"'*)
    transition=resume ;;
esac
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || exit 0
root=$(git rev-parse --show-toplevel 2>/dev/null) || exit 0
session_id=$(printf '%s' "$input" | tr -d '\n' | sed -n 's/.*"session_id"[[:space:]]*:[[:space:]]*"\([^"\\]*\)".*/\1/p')
if [ -z "$session_id" ]; then
  unavailable "the host supplied no stable session_id."
fi
command -v repopilot >/dev/null 2>&1 || unavailable "install the repopilot CLI on PATH."
version=$(repopilot --version 2>/dev/null) || version=""
if ! printf '%s\n' "$version" | awk '
  $1 == "repopilot" { split($2, v, "."); ready = v[1] ~ /^[0-9]+$/ && v[2] ~ /^[0-9]+$/ && (v[1]+0 > 0 || v[2]+0 >= 24) }
  END { exit !ready }
'; then
  unavailable "repopilot on PATH must be 0.24 or newer."
fi
if ! repopilot snapshot --help 2>/dev/null | grep -q -- '--transition'; then
  unavailable "update the CLI to one that supports versioned session transitions."
fi
error=$(repopilot snapshot "$root" --transition "$transition" --client "$client" --session-id "$session_id" 2>&1 >/dev/null) || {
  [ -z "$error" ] || printf 'RepoPilot snapshot error: %s\n' "$error" >&2
  unavailable "the snapshot command failed. Start a manual review after correcting the CLI error."
}
if [ "$client" = gemini-cli ]; then
  printf '{"systemMessage":"RepoPilot baseline recorded for this session; review will run when the agent stops."}\n'
else
  echo "RepoPilot baseline recorded for this session; review will run when the agent stops."
fi
exit 0
