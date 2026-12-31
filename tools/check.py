#!/usr/bin/env python3
"""The check of main, after a merge (Arnd, 2026-12-29: merge first, check afterwards).

Nothing runs on GitHub (Arnd, 2026-12-17). Arnd's server runs this on every new main and marks it
when it is green (tools/builder; `python tools/merge.py check` waits for that, or runs it itself);
start.bat plays the last version that passed. It runs on a branch just as well.

    python3 tools/check.py             # everything: the quick checks, the fast tests, a start of the game
    python3 tools/check.py --compiles  # what a merge waits for: the quick checks, and does it compile
    python3 tools/check.py --opt1      # the fast tests at the local dev opt-levels

The quick checks take seconds: no file git doesn't know, version, length of AGENTS.md, function length, player manual,
histories, the server's window. Every fast test finishes in 100 ms, all of them in 2 minutes
(tools/fast_tests.py; a test a little over its limit is named, not failed). Slow tests
(#[ignore = "slow: ..."]) and verify runs are not part of it: they run only when Arnd starts or
approves them ("Run workflow" on the ci workflow, which now runs only by hand, or `cargo test --
--ignored`), or when an agent runs them in its own cloud within 30 minutes (AGENTS.md).
"""

import os
import subprocess
import sys
import time

import bump_version


def forgotten() -> list[str]:
    """Files that lie in the checkout but were never added to git (.gitignore counts): a new
    module among them builds here and nowhere else (Engine 0.532 went to main without one)."""
    out = subprocess.run(["git", "ls-files", "--others", "--exclude-standard"], capture_output=True, text=True, check=True)
    return out.stdout.splitlines()


# AGENTS.md is read whole into every agent's session: it holds what matters for every change.
AGENTS_BYTES = 24 * 1024


def too_long() -> str | None:
    """AGENTS.md had grown to 127 KB, most of it rows of the canonical spine (2026-12-30)."""
    size = os.path.getsize("AGENTS.md")
    if size > AGENTS_BYTES:
        return (f"AGENTS.md has {size} bytes, more than {AGENTS_BYTES}: a row of the canonical spine goes into its "
                "section of docs/SPINE.md, detail into the doc of its subject")
    return None


STEPS = [
    ("function length guard", ["python3", "-B", "tools/fn_length.py"]),
    ("no key twice in the data", ["python3", "-B", "tools/json_twice.py"]),
    ("player manual data", ["python3", "-B", "tools/test_manual_data.py"]),
    ("player manual is current", ["python3", "-B", "tools/build_manual.py", "--check"]),
    ("Tivik's histories are current", ["python3", "-B", "tools/build_histories.py", "--check"]),
    ("the server's window", ["python3", "-B", "server_launcher/test_server.py"]),
    ("fast tests", ["python3", "tools/fast_tests.py"]),
    ("the game starts", ["python3", "-B", "tools/starts.py"]),
]


def main() -> int:
    extra = sys.argv[1:]
    if new := forgotten():
        print("check: FAILED, git doesn't know these files (add, ignore or remove them): " + ", ".join(new), file=sys.stderr)
        return 1
    if fault := bump_version.fault() or too_long():
        print(f"check: FAILED, {fault}", file=sys.stderr)
        return 1
    for name, cmd in STEPS:
        if name == "the game starts" and "--compiles" in extra:
            continue  # start.bat plays what passed, so that is where it has to start
        if name == "fast tests":
            if "--compiles" in extra:
                name, cmd = "does it compile", cmd + ["--compiles"]
            else:
                cmd = cmd + extra
        start = time.monotonic()
        print(f"check: {name} ...", flush=True)
        if subprocess.run(cmd).returncode != 0:
            print(f"check: FAILED at {name}", file=sys.stderr)
            return 1
        print(f"check: {name} ok ({time.monotonic() - start:.0f} s)", flush=True)
    print("check: it compiles" if "--compiles" in extra else "check: green")
    return 0


if __name__ == "__main__":
    sys.exit(main())
