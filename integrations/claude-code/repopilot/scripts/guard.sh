#!/usr/bin/env sh
# Run the shared session review and emit the host's Stop response.
input=$(cat)
client=${1:-claude-code}
stop_active=no
case "$input" in
  *'"stop_hook_active":true'* | *'"stop_hook_active": true'*) stop_active=yes ;;
esac

unavailable() {
  message="RepoPilot: review not run; gate not run. $1"
  if [ "$client" = gemini-cli ]; then
    if [ "$stop_active" = yes ]; then
      printf '{"decision":"allow","systemMessage":"%s"}\n' "$message"
    else
      printf '{"decision":"deny","reason":"%s","systemMessage":"%s"}\n' "$message" "$message"
    fi
  elif [ "$client" = codex ]; then
    if [ "$stop_active" = yes ]; then
      printf '{"systemMessage":"%s"}\n' "$message"
    else
      printf '{"decision":"block","reason":"%s","systemMessage":"%s"}\n' "$message" "$message"
    fi
  elif [ "$stop_active" = yes ]; then
    printf '{"hookSpecificOutput":{"hookEventName":"Stop","additionalContext":"%s"}}\n' "$message"
  else
    printf '%s\n' "$message" >&2
    exit 2
  fi
  exit 0
}

git rev-parse --is-inside-work-tree >/dev/null 2>&1 || exit 0
root=$(git rev-parse --show-toplevel 2>/dev/null) || exit 0
session_id=$(printf '%s' "$input" | tr -d '\n' | sed -n 's/.*"session_id"[[:space:]]*:[[:space:]]*"\([^"\\]*\)".*/\1/p')
[ -n "$session_id" ] || unavailable "the host supplied no session_id. Run a manual review with repopilot review --base <target>."
command -v repopilot >/dev/null 2>&1 || unavailable "install the repopilot CLI, then run repopilot review --since-snapshot manually."
if ! repopilot review --help 2>/dev/null | grep -q -- '--hook-client'; then
  unavailable "update the repopilot CLI to a version with session hook support, then run a manual review."
fi

tmp_dir=$(mktemp -d "${TMPDIR:-/tmp}/repopilot-hook.XXXXXX") ||
  unavailable "could not prepare timeout state. Run a manual review."
output_file=$tmp_dir/stdout
error_file=$tmp_dir/stderr
timeout_file=$tmp_dir/timed-out
complete_file=$tmp_dir/completed
review_pid=
watchdog_pid=
timeout_seconds=${REPOPILOT_HOOK_TIMEOUT_SECONDS:-170}
case "$timeout_seconds" in
  ''|*[!0-9]*) timeout_seconds=170 ;;
esac
cleanup() {
  [ -z "$watchdog_pid" ] || { kill "$watchdog_pid" 2>/dev/null; wait "$watchdog_pid" 2>/dev/null; }
  [ -z "$review_pid" ] || kill -TERM "$review_pid" 2>/dev/null
  rm -rf "$tmp_dir"
}
trap cleanup EXIT HUP INT TERM

set -- review "$root" --since-snapshot --session-id "$session_id" --hook-client "$client" --no-progress
[ "$stop_active" = no ] || set -- "$@" --stop-hook-active
repopilot "$@" >"$output_file" 2>"$error_file" &
review_pid=$!
(
  timer_pid=
  stop_watchdog() {
    [ -z "$timer_pid" ] || kill "$timer_pid" 2>/dev/null
    exit 0
  }
  trap stop_watchdog TERM HUP INT
  sleep "$timeout_seconds" &
  timer_pid=$!
  wait "$timer_pid"
  if [ ! -f "$complete_file" ]; then
    : >"$timeout_file"
    kill -TERM "$review_pid" 2>/dev/null
    sleep 1
    kill -KILL "$review_pid" 2>/dev/null
  fi
) &
watchdog_pid=$!
wait "$review_pid"
status=$?
: >"$complete_file"
review_pid=
kill "$watchdog_pid" 2>/dev/null
wait "$watchdog_pid" 2>/dev/null
watchdog_pid=

if [ -f "$timeout_file" ]; then
  set -- review "$root" --since-snapshot --session-id "$session_id" --hook-client "$client" --hook-timeout --no-progress
  [ "$stop_active" = no ] || set -- "$@" --stop-hook-active
  repopilot "$@"
elif [ "$status" -eq 0 ]; then
  cat "$output_file"
else
  diagnostic=$(cat "$error_file" 2>/dev/null | tr '\n' ' ')
  [ -z "$diagnostic" ] || printf 'RepoPilot CLI error: %s\n' "$diagnostic" >&2
  unavailable "review failed: the review tool exited unsuccessfully. Run the manual session review."
fi
