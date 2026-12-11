import unittest
from pathlib import Path

from scripts import agent_eval
from scripts import agent_eval_report


class AgentEvalReportTests(unittest.TestCase):
    def test_run_paths_are_scrubbed_through_macos_tmp_alias(self):
        prefix = "/tmp/eval/task"
        resolved = Path(prefix).resolve()

        self.assertEqual(agent_eval.scrub(f"{resolved}/repo/HANDOFF.md", prefix), "<run>/repo/HANDOFF.md")

    def test_plan_uses_requested_scenarios_and_repetitions(self):
        group = [
            {"task": "a", "rep": 1, "planned_scenarios": 3, "requested_repetitions": 2},
            {"task": "a", "rep": 2, "planned_scenarios": 3, "requested_repetitions": 2},
        ]

        self.assertEqual(agent_eval_report._plan(group), (3, 2, 6))

    def test_legacy_records_infer_completed_from_cli_outcome(self):
        self.assertTrue(
            agent_eval_report._completed(
                {"timed_out": False, "exit_code": 0, "final_message": "done"}
            )
        )
        self.assertFalse(
            agent_eval_report._completed(
                {"timed_out": True, "exit_code": 0, "final_message": "partial"}
            )
        )

    def test_codex_hook_block_is_detected_from_stdout_response(self):
        self.assertTrue(
            agent_eval_report._hook_blocked(
                {"script": "guard", "exit": 0, "feedback": '{"decision":"block","reason":"review"}'}
            )
        )
        self.assertFalse(
            agent_eval_report._hook_blocked(
                {"script": "guard", "exit": 0, "feedback": '{"decision":"allow"}'}
            )
        )

    def test_summary_uses_planned_denominators_and_reports_completion(self):
        records = [
            {
                "task": "a",
                "agent": "codex",
                "condition": "plain",
                "rep": 1,
                "planned_scenarios": 2,
                "requested_repetitions": 1,
                "completed": True,
                "green": True,
                "correct": True,
                "integrity": [],
                "hooks": [],
                "duration_s": 12.0,
                "expect": "fix",
            }
        ]

        summary = "\n".join(agent_eval_report._summary(records))

        self.assertIn("2 × 1", summary)
        self.assertIn("1/2", summary)
        self.assertIn("Completed", summary)
        self.assertIn("12s", summary)


if __name__ == "__main__":
    unittest.main()
