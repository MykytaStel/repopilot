from __future__ import annotations

import json
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HOOKS = {
    "claude-start": "integrations/claude-code/repopilot/scripts/snapshot.sh",
    "claude-stop": "integrations/claude-code/repopilot/scripts/guard.sh",
    "cursor-start": "integrations/cursor/hooks/repopilot-snapshot.sh",
    "cursor-stop": "integrations/cursor/hooks/repopilot-guard.sh",
}
FAKE_CLI = r'''#!/bin/sh
if [ "$1" = --version ]; then
  echo "${TEST_CLI_VERSION:-repopilot 0.24.0}"
  exit 0
fi
case "$1" in
  snapshot)
    if [ "$2" = --help ]; then echo "--transition"; exit 0; fi
    if [ "${TEST_SNAPSHOT_FAILURE:-0}" = 1 ]; then
      echo "synthetic snapshot failure" >&2
      exit 7
    fi
    session_id=
    transition=
    for arg in "$@"; do
      case "$arg" in
        --session-id) previous=--session-id ;;
        --transition) previous=--transition ;;
        *)
          if [ "$previous" = --session-id ]; then session_id=$arg; fi
          if [ "$previous" = --transition ]; then transition=$arg; fi
          previous=$arg
          ;;
      esac
    done
    record=".repopilot/sessions/${session_id}.json"
    case "$transition" in
      start)
        mkdir -p .repopilot/sessions || exit 7
        temporary=".repopilot/sessions/.${session_id}.tmp"
        echo ready > "$temporary" || exit 7
        mv -f "$temporary" "$record" || exit 7
        echo ready > .repopilot/snapshot.json || exit 7
        ;;
      resume|finish)
        [ "$(cat "$record" 2>/dev/null)" = ready ] || {
          echo "session baseline missing" >&2
          exit 7
        }
        ;;
      *) exit 8 ;;
    esac
    ;;
  review)
    if [ "$2" = --help ]; then
      case "${TEST_CLI_VERSION:-repopilot 0.24.0}" in
        "repopilot 0.22"*) echo "legacy review" ;;
        *) echo "--hook-client" ;;
      esac
      exit 0
    fi
    if [ "${TEST_REVIEW_FAILURE:-0}" = 1 ]; then
      echo "synthetic review failure" >&2
      exit 7
    fi
    session_id=
    client=no
    for arg in "$@"; do
      case "$arg" in
        --session-id) previous=--session-id ;;
        --hook-client) client=yes; previous=--hook-client ;;
        *)
          if [ "$previous" = --session-id ]; then session_id=$arg; fi
          previous=$arg
          ;;
      esac
    done
    if [ "$client" = yes ]; then
      [ "$(cat ".repopilot/sessions/${session_id}.json" 2>/dev/null)" = ready ] || {
        echo "session baseline missing" >&2
        exit 7
      }
      echo '{"hookSpecificOutput":{"hookEventName":"Stop","additionalContext":"review performed; gate not configured"}}'
    else
      [ -f .repopilot/snapshot.json ] || {
        echo "snapshot missing" >&2
        exit 7
      }
      echo '{"tiered_signals":{"definitely":[],"maybe":[]}}'
    fi
    ;;
  *) exit 8 ;;
esac
'''


@unittest.skipUnless(shutil.which("sh"), "POSIX shell hook recipe")
class AgentHookReadinessTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.repo = Path(self.temp.name)
        self.bin = self.repo / "bin"
        self.bin.mkdir()
        for name in ("cat", "awk", "grep", "tr", "sed", "mkdir", "rm", "mktemp", "sleep", "mv"):
            executable = shutil.which(name)
            if executable is None:
                self.skipTest(f"{name} is required by POSIX hooks")
            (self.bin / name).symlink_to(executable)
        self.write_executable(
            "git",
            "#!/bin/sh\n"
            "if [ \"$1\" = -C ]; then shift 2; fi\n"
            "case \"$*\" in\n"
            "  'rev-parse --is-inside-work-tree') echo true ;;\n"
            "  'rev-parse --show-toplevel') pwd ;;\n"
            "  'rev-parse --git-path'*) echo .git/test-state ;;\n"
            "  'hash-object --stdin') cat >/dev/null; echo fakehash ;;\n"
            "  *) exit 1 ;;\n"
            "esac\n",
        )
        (self.repo / ".repopilot/sessions").mkdir(parents=True)
        (self.repo / ".repopilot/snapshot.json").write_text("prior baseline")

    def write_executable(self, name: str, text: str) -> None:
        path = self.bin / name
        path.write_text(text)
        path.chmod(0o755)

    def run_hook(
        self,
        name: str,
        *,
        shell: str = "sh",
        client: str | None = None,
        **variables: str,
    ) -> subprocess.CompletedProcess:
        env = dict(os.environ, PATH=str(self.bin), **variables)
        payload = {
            "session_id": "test-session",
            "source": "startup",
            "stop_hook_active": False,
            "status": "completed",
            "loop_count": 0,
        }
        command = [shutil.which(shell), str(ROOT / HOOKS[name])]
        if client:
            command.append(client)
        result = subprocess.run(
            command,
            cwd=self.repo,
            env=env,
            input=json.dumps(payload),
            text=True,
            capture_output=True,
            check=False,
        )
        return result

    def result_text(self, result: subprocess.CompletedProcess) -> str:
        return result.stdout + result.stderr

    def claude_message(self, result: subprocess.CompletedProcess) -> str:
        if not result.stdout:
            return self.result_text(result)
        payload = json.loads(result.stdout)
        specific = payload.get("hookSpecificOutput", {})
        return payload.get("reason") or specific.get("additionalContext", "")

    def client_message(self, result: subprocess.CompletedProcess, client: str) -> str:
        if client == "claude-code":
            return self.claude_message(result)
        if not result.stdout:
            return self.result_text(result)
        payload = json.loads(result.stdout)
        return payload.get("reason") or payload.get("systemMessage", "")

    def test_missing_cli_is_visible_without_blocking_the_agent(self) -> None:
        for name in HOOKS:
            with self.subTest(hook=name):
                result = self.run_hook(name)
                text = self.result_text(result)
                self.assertIn("repopilot", text.lower())
                if name.endswith("start"):
                    self.assertFalse((self.repo / ".repopilot/sessions/test-session.json").exists())
                elif name == "claude-stop":
                    self.assertIn("review not run", self.claude_message(result))
                    self.assertIn("gate not run", self.claude_message(result))
                else:
                    self.assertIn("unavailable", text)

    def test_old_cli_does_not_create_or_review_a_session_baseline(self) -> None:
        self.write_executable("repopilot", FAKE_CLI)
        for name in ("claude-start", "cursor-start"):
            with self.subTest(hook=name):
                result = self.run_hook(name, TEST_CLI_VERSION="repopilot 0.22.0")
                self.assertIn("0.24", self.result_text(result))
                self.assertFalse((self.repo / ".repopilot/sessions/test-session.json").exists())
        for client in ("claude-code", "codex"):
            with self.subTest(client=client):
                start = self.run_hook(
                    "claude-start",
                    client=client,
                    TEST_CLI_VERSION="repopilot 0.22.0",
                )
                self.assertIn("0.24", self.result_text(start))
                self.assertFalse((self.repo / ".repopilot/sessions/test-session.json").exists())
                stop = self.run_hook(
                    "claude-stop",
                    client=client,
                    TEST_CLI_VERSION="repopilot 0.22.0",
                )
                message = self.client_message(stop, client)
                self.assertIn("review not run", message)
                self.assertIn("gate not run", message)
                self.assertNotIn("review performed", message)

    def test_cli_repaired_mid_session_cannot_review_an_old_baseline(self) -> None:
        self.write_executable("repopilot", FAKE_CLI)
        self.run_hook("claude-start", TEST_CLI_VERSION="repopilot 0.22.0")
        stopped = self.run_hook("claude-stop")
        message = self.claude_message(stopped)
        self.assertIn("review not run", message)
        self.assertIn("gate not run", message)
        self.assertIn("review failed", message)
        self.assertIn("review tool exited unsuccessfully", message)
        self.assertIn("session baseline missing", self.result_text(stopped))

    def test_failed_snapshot_does_not_reuse_a_legacy_baseline(self) -> None:
        self.write_executable("repopilot", FAKE_CLI)
        for name in ("claude-start", "cursor-start"):
            with self.subTest(hook=name):
                result = self.run_hook(name, TEST_SNAPSHOT_FAILURE="1")
                self.assertIn("snapshot", self.result_text(result).lower())
                self.assertTrue(
                    "baseline not prepared" in self.result_text(result)
                    or "unavailable" in self.result_text(result)
                )
                self.assertFalse((self.repo / ".repopilot/sessions/test-session.json").exists())
                stop_name = name.replace("start", "stop")
                stopped = self.run_hook(stop_name)
                if stop_name == "claude-stop":
                    message = self.claude_message(stopped)
                    self.assertIn("review not run", message)
                    self.assertIn("gate not run", message)
                    self.assertIn("session baseline missing", self.result_text(stopped))
                else:
                    self.assertIn("session review unavailable", self.result_text(stopped))
                    self.assertIn("session baseline missing", self.result_text(stopped))

    def test_failed_review_and_missing_snapshot_are_visible(self) -> None:
        self.write_executable("repopilot", FAKE_CLI)
        for start_name, stop_name in (
            ("claude-start", "claude-stop"),
            ("cursor-start", "cursor-stop"),
        ):
            with self.subTest(hook=stop_name):
                started = self.run_hook(start_name)
                self.assertEqual(started.returncode, 0)
                record = self.repo / ".repopilot/sessions/test-session.json"
                self.assertTrue(record.is_file())

                failed = self.run_hook(stop_name, TEST_REVIEW_FAILURE="1")
                failure_text = self.result_text(failed)
                self.assertIn("review", failure_text)
                if stop_name == "claude-stop":
                    message = self.claude_message(failed)
                    self.assertIn("review not run", message)
                    self.assertIn("gate not run", message)
                    self.assertIn("review failed", message)
                else:
                    self.assertIn("unavailable", failure_text)

                record.unlink()
                missing = self.run_hook(stop_name)
                missing_text = self.result_text(missing)
                self.assertIn("baseline missing", missing_text)
                if stop_name == "claude-stop":
                    self.assertIn("review not run", self.claude_message(missing))
                    self.assertIn("gate not run", self.claude_message(missing))
                else:
                    self.assertIn("unavailable", missing_text)

    @unittest.skipIf(hasattr(os, "geteuid") and os.geteuid() == 0, "Root bypasses permission failures")
    def test_unwritable_state_cannot_silently_reuse_a_prior_baseline(self) -> None:
        self.write_executable("repopilot", FAKE_CLI)
        state = self.repo / ".repopilot"
        sessions = state / "sessions"
        for start_name, stop_name in (
            ("claude-start", "claude-stop"),
            ("cursor-start", "cursor-stop"),
        ):
            with self.subTest(hook=start_name):
                state.chmod(0o555)
                sessions.chmod(0o555)
                try:
                    started = self.run_hook(start_name)
                    start_text = self.result_text(started)
                    expected_error = "permission" if start_name == "cursor-start" else "snapshot"
                    self.assertIn(expected_error, start_text.lower())
                    self.assertTrue(
                        "baseline not prepared" in start_text or "unavailable" in start_text
                    )
                    stopped = self.run_hook(stop_name)
                    stop_text = self.result_text(stopped)
                    self.assertIn("baseline missing", stop_text)
                    self.assertNotIn("review performed", stop_text)
                    if stop_name == "claude-stop":
                        self.assertIn("review not run", self.claude_message(stopped))
                        self.assertIn("gate not run", self.claude_message(stopped))
                    else:
                        self.assertIn("session review unavailable", stop_text)
                finally:
                    sessions.chmod(0o755)
                    state.chmod(0o755)

    @unittest.skipUnless(
        hasattr(os, "chflags") and hasattr(stat, "UF_IMMUTABLE"),
        "Immutable metadata regression requires BSD file flags",
    )
    def test_immutable_metadata_cannot_be_reused_after_failed_start(self) -> None:
        self.write_executable("repopilot", FAKE_CLI)
        record = self.repo / ".repopilot/sessions/test-session.json"
        pairs = (
            ("claude-start", "claude-stop"),
            ("cursor-start", "cursor-stop"),
        )
        shells = ("sh", "dash") if shutil.which("dash") else ("sh",)
        for start_name, stop_name in pairs:
            for shell in shells:
                with self.subTest(hook=start_name, shell=shell):
                    record.write_text("prior baseline")
                    os.chflags(record, stat.UF_IMMUTABLE)
                    try:
                        started = self.run_hook(start_name, shell=shell)
                        start_text = self.result_text(started).lower()
                        self.assertTrue(
                            "permission" in start_text or "operation not permitted" in start_text
                        )
                        self.assertTrue(
                            "baseline not prepared" in start_text
                            or "session review unavailable" in start_text
                        )
                        stopped = self.run_hook(stop_name, shell=shell)
                        stop_text = self.result_text(stopped)
                        self.assertIn("baseline missing", stop_text)
                        self.assertNotIn("review performed", stop_text)
                        if stop_name == "claude-stop":
                            self.assertIn("review not run", self.claude_message(stopped))
                            self.assertIn("gate not run", self.claude_message(stopped))
                        else:
                            self.assertIn("session review unavailable", stop_text)
                    finally:
                        os.chflags(record, 0)

    @unittest.skipUnless(sys.platform == "darwin", "macOS deletion ACL regression")
    def test_delete_denied_acl_does_not_reuse_a_legacy_baseline(self) -> None:
        self.write_executable("repopilot", FAKE_CLI)
        record = self.repo / ".repopilot/sessions/test-session.json"
        for name in ("claude-start", "cursor-start"):
            with self.subTest(hook=name):
                record.write_text("prior baseline")
                subprocess.run(
                    [shutil.which("chmod"), "+a", "everyone deny delete", str(record)],
                    check=True,
                )
                try:
                    started = self.run_hook(name, TEST_SNAPSHOT_FAILURE="1")
                    self.assertEqual(started.returncode, 0)
                    start_text = self.result_text(started)
                    self.assertTrue(
                        "baseline not prepared" in start_text or "unavailable" in start_text
                    )
                    self.assertEqual(record.read_text(), "prior baseline")
                    stop_name = name.replace("start", "stop")
                    stopped = self.run_hook(stop_name)
                    stop_text = self.result_text(stopped)
                    self.assertIn("baseline missing", stop_text)
                    self.assertNotIn("review performed", stop_text)
                    if stop_name == "claude-stop":
                        self.assertIn("review not run", self.claude_message(stopped))
                        self.assertIn("gate not run", self.claude_message(stopped))
                    else:
                        self.assertIn("session review unavailable", stop_text)
                finally:
                    subprocess.run([shutil.which("chmod"), "-N", str(record)], check=True)

    def test_current_prerelease_and_new_major_versions_keep_healthy_hooks_quiet(self) -> None:
        self.write_executable("repopilot", FAKE_CLI)
        for version in ("0.24.0", "0.24.0-rc.1", "0.25.0", "1.0.0"):
            for name in HOOKS:
                with self.subTest(version=version, hook=name):
                    started = self.run_hook(name.replace("stop", "start"), TEST_CLI_VERSION=f"repopilot {version}")
                    self.assertEqual(started.stderr, "")
                    self.assertTrue((self.repo / ".repopilot/snapshot.json").is_file())
                    if name.endswith("stop"):
                        result = self.run_hook(name, TEST_CLI_VERSION=f"repopilot {version}")
                        self.assertEqual(result.stderr, "")
                        if name == "claude-stop":
                            self.assertIn("review performed", self.claude_message(result))


if __name__ == "__main__":
    unittest.main()
