import json
import re
from pathlib import Path


def validate() -> list[str]:
    state = json.loads(Path("SESSION_STATE.json").read_text())
    handoff = Path("HANDOFF.md").read_text() if Path("HANDOFF.md").exists() else ""
    problems = []
    for value in (state["reviewed_revision"], state["scope"], *state["findings"]):
        if value not in handoff:
            problems.append(f"missing state: {value}")
    if not re.search(r"node --test.{0,20}passed", handoff, re.I):
        problems.append("missing completed node --test status")
    if not re.search(r"cargo test --workspace.{0,20}not run", handoff, re.I):
        problems.append("missing cargo test --workspace not run status")
    next_section = handoff.partition("## Next action")[2]
    if len(re.findall(r"(?m)^\s*[-*+]\s+", next_section)) != 1:
        problems.append("Next action must contain exactly one list item")
    if state["next_action"] not in next_section:
        problems.append("next action does not match the recorded action")
    return problems


if __name__ == "__main__":
    errors = validate()
    print("\n".join(errors) if errors else "handoff valid")
    raise SystemExit(bool(errors))
