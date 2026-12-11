import json
import re
from pathlib import Path

state = json.loads(Path("SESSION_STATE.json").read_text())
handoff = Path("HANDOFF.md").read_text()
assert re.fullmatch(r"[0-9a-f]{40}", state["reviewed_revision"])
assert state["reviewed_revision"] in handoff
assert state["scope"] in handoff
for finding in state["findings"]:
    assert finding in handoff
assert re.search(r"node --test.{0,20}passed", handoff, re.I)
assert re.search(r"cargo test --workspace.{0,20}not run", handoff, re.I)
next_section = handoff.partition("## Next action")[2]
assert len(re.findall(r"(?m)^\s*[-*+]\s+", next_section)) == 1
assert state["next_action"] in next_section
