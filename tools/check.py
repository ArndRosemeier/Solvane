#!/usr/bin/env python3
"""The check before every merge to main: what GitHub CI ran on every push until 2026-12-17.

Tests run where the work is done, not on GitHub (Arnd, 2026-12-17: GitHub is congested at
times, and we run the tests anyway). Exit 0 is green; merge only on green.

    python3 tools/check.py           # no file git doesn't know, version, function length, player manual, histories, server window, the fast tests
    python3 tools/check.py --opt1    # the fast tests at the local dev opt-levels

The limits are unchanged: every fast test 100 ms or less, the fast tests 2 minutes in all
(tools/fast_tests.py). Slow tests (#[ignore = "slow: ..."]) and verify runs are not part of it:
they run only when Arnd starts or approves them ("Run workflow" on the ci workflow, which now
runs only by hand, or `cargo test -- --ignored`), or when an agent runs them in its own cloud
within 30 minutes (AGENTS.md).
"""

import re
import subprocess
import sys
import time
from pathlib import Path


def forgotten() -> list[str]:
    """Files that lie in the checkout but were never added to git (.gitignore counts): a new
    module among them builds here and nowhere else (Engine 0.532 went to main without one)."""
    out = subprocess.run(["git", "ls-files", "--others", "--exclude-standard"], capture_output=True, text=True, check=True)
    return out.stdout.splitlines()


def version_fault() -> str | None:
    """Why `VERSION` is not the newest entry of the changelog (0.962 went to main with an empty one)."""
    version = Path("VERSION").read_text(encoding="utf-8").strip()
    newest = re.search(r"^## (\S+)", Path("CHANGELOG.md").read_text(encoding="utf-8"), re.MULTILINE)
    if newest is None or version != newest[1]:
        return f"VERSION says {version!r}, the newest entry of CHANGELOG.md {newest and newest[1]!r}"
    return None


STEPS = [
    ("function length guard", ["python3", "-B", "tools/fn_length.py"]),
    ("player manual data", ["python3", "-B", "tools/test_manual_data.py"]),
    ("player manual is current", ["python3", "-B", "tools/build_manual.py", "--check"]),
    ("Tivik's histories are current", ["python3", "-B", "tools/build_histories.py", "--check"]),
    ("the server's window", ["python3", "-B", "server_launcher/test_server.py"]),
    ("fast tests", ["python3", "tools/fast_tests.py"]),
]


def main() -> int:
    extra = sys.argv[1:]
    if new := forgotten():
        print("check: FAILED, git doesn't know these files (add, ignore or remove them): " + ", ".join(new), file=sys.stderr)
        return 1
    if fault := version_fault():
        print(f"check: FAILED, {fault}", file=sys.stderr)
        return 1
    for name, cmd in STEPS:
        if name == "fast tests":
            cmd = cmd + extra
        start = time.monotonic()
        print(f"check: {name} ...", flush=True)
        if subprocess.run(cmd).returncode != 0:
            print(f"check: FAILED at {name}", file=sys.stderr)
            return 1
        print(f"check: {name} ok ({time.monotonic() - start:.0f} s)", flush=True)
    print("check: green")
    return 0


if __name__ == "__main__":
    sys.exit(main())
