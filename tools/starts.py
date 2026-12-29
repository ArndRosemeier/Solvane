#!/usr/bin/env python3
"""Does the game start? Part of the check of main (tools/check.py): start.bat plays what passed,
and 0.829 to 0.831 passed every test and stopped while loading.

    python3 tools/starts.py

It builds the game optimised, as start.bat does, and loads the world of a new character with it, muted and
with saves of its own: `solvane --starts` makes Cinderwick, its land and its dungeons as an entry
does and dresses one guard, without a window (`--load-bench` dresses the whole town).

What it does not see: the renderer. On a machine without a graphics card the first frame of the
title takes minutes and 11 GB. For that there is `SOLVANE_DEMO=newcomer` (docs/TESTING.md),
about 25 minutes.
"""

import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LONGEST_S = 600


def run(what: str, cmd: list[str], env: dict[str, str], log: Path) -> bool:
    started = time.monotonic()
    with log.open("w") as out:
        try:
            code = subprocess.run(cmd, cwd=ROOT / "game", env=env, stdout=out, stderr=subprocess.STDOUT, timeout=LONGEST_S).returncode
        except subprocess.TimeoutExpired:
            code = f"nothing after {LONGEST_S} s"
    ok = code == 0
    print(f"starts: {what} {'ok' if ok else f'FAILED ({code})'} ({time.monotonic() - started:.0f} s)", flush=True)
    if not ok:
        print(log.read_text(errors="replace")[-3000:])
    return ok


def main() -> int:
    # Incremental: the game is one crate, and only what changed in it is optimised anew.
    began = time.monotonic()
    built = subprocess.run(["cargo", "build", "--release", "--locked", "-p", "solvane_game", "--bin", "solvane", "--message-format=json-render-diagnostics"],
                           cwd=ROOT, stdout=subprocess.PIPE, text=True, env=os.environ | {"CARGO_PROFILE_RELEASE_INCREMENTAL": "true"})
    print(f"starts: the build took {time.monotonic() - began:.0f} s", flush=True)
    if built.returncode:
        print("starts: FAILED, the game does not build", file=sys.stderr)
        return 1
    exe = next(m["executable"] for m in map(json.loads, filter(lambda l: l.startswith("{"), built.stdout.splitlines()))
               if m.get("executable") and m["target"]["name"] == "solvane")
    with tempfile.TemporaryDirectory(prefix="solvane-starts-") as scratch:
        here = Path(scratch)
        env = {k: v for k, v in os.environ.items() if not k.startswith(("SOLVANE_", "ENGINE_"))}
        env |= {"SOLVANE_MUTE": "1", "SOLVANE_SAVES": str(here / "saves"), "ENGINE_HITCH_LOG": str(here / "hitch.log")}
        ok = run("into the world", [exe, "--starts"], env, here / "world.log")
    print("starts: ok" if ok else "starts: FAILED")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
