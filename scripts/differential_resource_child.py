"""Measure a single child with getrusage when POSIX time is unavailable."""

from __future__ import annotations

import json
import os
import resource
import subprocess
import sys
from pathlib import Path


def peak_rss_kb() -> int:
    value = int(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)
    if sys.platform == "darwin":
        value = (value + 1023) // 1024
    return value


def main(arguments: list[str]) -> int:
    if len(arguments) < 3 or arguments[1] != "--":
        print("usage: differential_resource_child.py OUTPUT -- COMMAND [ARG ...]", file=sys.stderr)
        return 2

    output = Path(arguments[0])
    try:
        child = subprocess.run(arguments[2:], check=False)
    except OSError as error:
        print(error, file=sys.stderr)
        return 127

    sample = peak_rss_kb()
    if sample > 0:
        output.write_text(
            json.dumps({"peak_rss_kb": sample, "source": "posix-child-rusage-v1"}),
            encoding="utf-8",
        )
    if child.returncode < 0:
        os.kill(os.getpid(), -child.returncode)
        return 128 - child.returncode
    return child.returncode


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
