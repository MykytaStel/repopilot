import subprocess
import tempfile
import unittest
from pathlib import Path

from scripts import agent_eval_agents


class HookWrapperTests(unittest.TestCase):
    def test_codex_model_is_read_before_temporary_session_log_removal(self):
        with tempfile.TemporaryDirectory() as temp:
            home = Path(temp)
            log = home / "sessions" / "thread-123.jsonl"
            log.parent.mkdir()
            log.write_text('{"payload":{"model":"gpt-6.2-sol"}}\n')

            self.assertEqual(agent_eval_agents._codex_model(home, "123"), "gpt-6.2-sol")
            self.assertFalse(log.exists())

    def test_wrapper_records_and_preserves_stdout_hook_decision(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp) / "repo"
            script = root / ".plugin" / "scripts" / "guard.sh"
            script.parent.mkdir(parents=True)
            root.mkdir(exist_ok=True)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            script.write_text(agent_eval_agents.WRAPPER.replace("NAME", "guard"))
            real = script.with_name("guard.real.sh")
            real.write_text(
                "#!/usr/bin/env sh\nprintf '%s\\n' '{\"decision\":\"block\"}'\n"
                "printf '%s\\n' 'review feedback' >&2\n"
            )
            result = subprocess.run(
                ["sh", str(script)],
                cwd=root,
                input="{}",
                capture_output=True,
                text=True,
                check=True,
            )

            self.assertIn('"decision":"block"', result.stdout)
            self.assertIn("review feedback", result.stderr)
            log = next((Path(temp) / "hooks").glob("*-guard-exit0.txt"))
            self.assertIn('"decision":"block"', log.read_text())
            self.assertIn("review feedback", log.read_text())


if __name__ == "__main__":
    unittest.main()
