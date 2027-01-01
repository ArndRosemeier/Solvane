#!/usr/bin/env python3
"""The fast tests, with Arnd's limits. A test's time has three stages (2027-01-01): up to 10 ms
is fine, up to 100 ms is flagged, and over 100 ms it has to leave the fast tests: make it lighter or
mark it #[ignore = "slow: ..."] (the slow suite, run by hand: cargo test -- --ignored). That never
fails the run, so the version still reaches Arnd; whoever sees the line moves the test next. A test
that fails, or a whole run over 2 minutes, does fail it. A really important test may stay for a good
reason (2026-12-22), written in the line right above its #[test]: `// Over budget: <reason>`. The run
prints each one with its reason.

    python tools/fast_tests.py            # part of tools/check.py, the check of main after a merge
    python tools/fast_tests.py --opt1     # at the local dev opt-levels (the check builds at 0)
    python tools/fast_tests.py --build-only
    python tools/fast_tests.py --compiles # only: does it all compile, tests too (what a merge waits for)

It builds the test binaries like `cargo test`, then runs each one from its crate's folder,
one test and one binary at a time, so a test's time is its own (in parallel, the times swing).
Per-test times come from libtest's --report-time (unstable, so RUSTC_BOOTSTRAP=1 is set for
the test binaries only: set for cargo it would rebuild every dependency). Examples and doc tests
are not built here (examples build in the slow job; the crates have no doc tests).
"""

import json
import os
import re
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from functools import cache
from itertools import chain
from pathlib import Path

CRATES = ["solvane_base", "solvane_rules", "solvane_sim", "solvane_coop", "solvane_server", "solvane_areas", "solvane_game", "solvane_song"]
# Three stages (Arnd, 2027-01-01): up to 10 ms is fine, up to 100 ms is flagged, and a test over that
# has to leave the fast tests. Its time alone never fails the check: the version still reaches Arnd.
FINE_S = 0.010
LIMIT_S = 0.100
LEAVES = "has to leave the fast tests"  # tools/builder/build.py and merge.py look for these words
# The fast build: the game's crates (rebuilt every run) and Engine with its wgpu (rebuilt whenever
# the pin moves, nearly every merge) at opt-level 0, half the compile time.
# Other dependencies keep opt-level 3 and come from the cache.
FAST_BUILD = [
    "profile.dev.opt-level=0",
    "profile.dev.package.engine.opt-level=0",
    "profile.dev.package.wgpu.opt-level=0",
    "profile.dev.package.wgpu-core.opt-level=0",
    # Every test with a fight reads all the rules' data first, most of a light test's time at 0.
    "profile.dev.package.solvane_rules.opt-level=1",
    # And many a test of the game carves a place first.
    "profile.dev.package.solvane_areas.opt-level=1",
    # A panic still names its line; the full debug information made each of the 51 test
    # binaries 1 GB, slow to link and enough to fill a cloud container's disk.
    "profile.dev.debug=\"line-tables-only\"",
]
# What base/tests/yardstick.rs takes on an agent's cloud machine. Arnd's server takes several times as
# long for the same test, so a test's stages are judged by this; the 2 minutes are real ones.
YARDSTICK = "a_piece_of_work_that_never_changes"
YARDSTICK_S = 0.010
AGAIN_S = 20.0  # no longer than this to time slow tests again: it counts into the 2 minutes
BUDGET_S = 120.0
FLAGGED = Path("target/fast_tests_flagged.txt")
LINE = re.compile(r"^test (\S+) \.\.\. (\w+)(?: <([\d.]+)s>)?")


def build(opt1: bool) -> list[tuple[str, str, str]]:
    cmd = ["cargo", "test", "--locked", "--no-run", "--lib", "--bins", "--tests", "--message-format=json-render-diagnostics"]
    if not opt1:
        for c in FAST_BUILD:
            cmd += ["--config", c]
    for c in CRATES:
        cmd += ["-p", c]
    out = subprocess.run(cmd, stdout=subprocess.PIPE, text=True, check=True).stdout
    bins = []
    for line in out.splitlines():
        if not line.startswith("{"):
            continue
        m = json.loads(line)
        if m.get("reason") == "compiler-artifact" and m.get("executable") and m["profile"]["test"]:
            name = m["target"]["name"] + " (" + m["package_id"].split("#")[-1].split("@")[0] + ")"
            bins.append((name, m["executable"], os.path.dirname(m["manifest_path"])))
    return bins


def run(name: str, exe: str, cwd: str):
    env = dict(os.environ, RUSTC_BOOTSTRAP="1", CARGO_MANIFEST_DIR=cwd)
    start = time.monotonic()
    p = subprocess.run(
        [exe, "--test-threads=1", "-Z", "unstable-options", "--report-time"],
        cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
    )
    return name, p.returncode, p.stdout, time.monotonic() - start


def slowness(bins: list[tuple[str, str, str]]) -> float:
    """How many times as long as an agent's cloud machine this one takes, now."""
    [(exe, cwd)] = [(exe, cwd) for name, exe, cwd in bins if name.startswith("yardstick (")]
    return max(1.0, min(alone_once(exe, cwd, YARDSTICK) for _ in range(5)) / YARDSTICK_S)


def alone(exe: str, cwd: str, test: str, slow: float) -> float:
    """The best of up to three runs of a test on its own: what the test costs, not what
    another program on the machine or a cold disk cache added to it. In seconds of an
    agent's cloud machine (`slowness`)."""
    best = float("inf")
    for _ in range(3):
        best = min(best, alone_once(exe, cwd, test) / slow)
        if best <= LIMIT_S:
            break
    return best


def alone_once(exe: str, cwd: str, test: str) -> float:
    """A test run again on its own, in a new process: its own time, fixtures included, without
    what the first test of a binary or a cold disk cache added to it in the full run."""
    env = dict(os.environ, RUSTC_BOOTSTRAP="1", CARGO_MANIFEST_DIR=cwd)
    out = subprocess.run(
        [exe, "--exact", test, "--test-threads=1", "-Z", "unstable-options", "--report-time"],
        cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
    ).stdout
    for line in out.splitlines():
        m = LINE.match(line)
        if m and m.group(1) == test and m.group(3):
            return float(m.group(3))
    return float("inf")


@cache
def sources(crate: str) -> list[list[str]]:
    """The lines of every source file of a crate, read once."""
    return [path.read_text(encoding="utf-8").splitlines() for path in Path(crate).rglob("*.rs")]


def reason_over_budget(test: str, crate: str) -> str | None:
    """The reason in the `// Over budget: ...` line above the test's #[test], if it has one."""
    fn = re.compile(rf"^\s*(?:pub )?fn {re.escape(test.rsplit('::', 1)[-1])}\s*\(")
    for lines in sources(crate):
        for i, line in enumerate(lines):
            if not fn.match(line):
                continue
            above = i - 1
            while above >= 0 and lines[above].strip().startswith("#["):
                above -= 1
            mark = "// Over budget:"
            if above >= 0 and lines[above].strip().startswith(mark):
                return lines[above].strip()[len(mark):].strip() or None
    return None


def what_failed(out: str) -> list[str]:
    """Each failed test of a binary with the first lines of its panic. Printed last, because the
    server's comment under a commit shows only the end of the log."""
    said = []
    for block in out.split("\n---- ")[1:]:
        test, _, rest = block.partition(" stdout ----")
        lines = [line.strip() for line in rest.splitlines() if line.strip()]
        at = next((i for i, line in enumerate(lines) if "panicked at" in line), 0)
        said.append(f"  {test}: " + " | ".join(lines[at:at + 4])[:600])
    return said


def flag(slow: list[tuple[float, str]]) -> None:
    """Names the tests of the middle stage: all in a file, the slowest here."""
    slow.sort(reverse=True)
    FLAGGED.parent.mkdir(exist_ok=True)
    FLAGGED.write_text("".join(f"{secs * 1000:4.0f} ms  {test}\n" for secs, test in slow), encoding="utf-8")
    print(f"flagged, over 10 ms: {len(slow)} tests, {sum(secs for secs, _ in slow):.1f} s together, all in {FLAGGED}")
    for secs, test in slow[:5]:
        print(f"  flagged: {test} {secs * 1000:.0f} ms")


def main() -> int:
    subprocess.run([sys.executable, os.path.join(os.path.dirname(__file__), "check_abilities.py")], check=True)
    if "--compiles" in sys.argv[1:]:
        return subprocess.call(["cargo", "check", "--locked", "--lib", "--bins", "--tests", *chain.from_iterable(("-p", c) for c in CRATES)])
    opt1 = "--opt1" in sys.argv[1:]
    if "--atlas" in sys.argv[1:]:
        cmd = ["cargo", "run", "--locked", "-p", "solvane_game", "--example", "atlas"]
        for c in FAST_BUILD:
            cmd += ["--config", c]
        return subprocess.call(cmd)
    bins = build(opt1)
    if set(sys.argv[1:]) & {"--keep", "--veyn", "--isle"}:
        # Manual dispatch only. Use the same binaries and package working directories as CI.
        suites = [("solvane_game", "dungeon::keep::"), ("solvane_game", "dungeon::sluice::")]
        if "--veyn" in sys.argv[1:]:
            suites = [("solvane_game", "dungeon::veyn::"), ("solvane_game", "pyre"),
                      ("solvane_game", "every_quest_person_has_a_look_and_a_post_in_their_town"),
                      ("veyn_survey", "veyn_survey"), ("solvane_rules", "format_seven_world")]
        if "--isle" in sys.argv[1:]:
            suites = [("solvane_game", "public_keepers_clear_the_real_stations"),
                      ("solvane_game", "ember_both_processions_and_the_practice_mark_stay_open"),
                      ("solvane_game", "cinderwick_working_port_and_concord_approach"),
                      ("solvane_game", "moon_tide_harbor_reaches_open_water"),
                      ("solvane_game", "canopy_towns_keep"),
                      ("solvane_game", "cinderwick_trail_keeps_the_pins_and_return_lane_open"),
                      ("solvane_game", "the_good_aunt_keeps_one_footprint_and_each_readers_choice"),
                      ("solvane_game", "real_map_delves_survey"),
                      ("world_life", "far_shores_have_dry_roads_there_and_back"),
                      ("world_life", "far_shores_have_solo_hunts_and_safe_spire_approaches"),
                      ("world_life", "outer_isle_on_foot"),
                      ("world_life", "solkara_solo_hunts_and_safe_return"),
                      ("continent", "the_ember_stair_and_bath_walk_reach_the_same_high_market"),
                      ("solvane_game", "every_quest_person_has_a_look_and_a_post_in_their_town"),
                      ("solvane", "recruit_posts_fit_the_real_towns_and_leave_room_for_guards"),
                      ("hollows", "starter_hollows_are_accessible_on_the_live_land"),
                      ("continent", "region_recipes_load_and_paint_their_own_sets"),
                      ("solvane_game", "every_town_on_the_map_plans_with_its_gates_on_its_roads"),
                      ("solvane_game", "veridia_landmarks_have_solid_roots_and_open_approaches"),
                      ("world_life", "start_towns_have_dense_low_level_rings"),
                      ("world_life", "all_rare_hosts_survive_on_the_native_terrain"),
                      ("world_life", "patrols_never_walk_through_field_walls_or_hedgerows")]
        failed = False
        for binary, suite in suites:
            [(exe, cwd)] = [(exe, cwd) for name, exe, cwd in bins if name.startswith(binary + " (")]
            proc = subprocess.run([exe, "--include-ignored", "--nocapture", suite],
                                  cwd=cwd, stdout=subprocess.PIPE, text=True)
            print(proc.stdout, flush=True)
            failed |= proc.returncode != 0 or "running 0 tests" in proc.stdout
        return int(failed)
    if "--build-only" in sys.argv[1:]:
        print(f"built {len(bins)} test binaries")
        return 0
    slow = slowness(bins)
    start = time.monotonic()
    failed, broken, over, count, times = [], [], [], 0, []
    with ThreadPoolExecutor(1) as pool:
        for (name, exe, cwd), (_, code, out, secs) in zip(bins, pool.map(lambda b: run(*b), bins)):
            for line in out.splitlines():
                m = LINE.match(line)
                if not m or m.group(2) == "ignored":
                    continue
                count += 1
                if not m.group(3):
                    continue
                took = float(m.group(3)) / slow
                times.append((took, m.group(1)))
                if took > LIMIT_S:
                    over.append((took, m.group(1), name, exe, cwd))
            if code != 0:
                failed.append(name)
                broken += what_failed(out)
                print(f"--- {name} failed:\n{out}")
    tests_s = time.monotonic() - start
    # Over the limit in the full run: judged by a run on its own (as Engine's tools/test.py does).
    alone_s = []
    for took, test, name, exe, cwd in sorted(over, reverse=True):
        reason = reason_over_budget(test, cwd)  # one with a reason stays either way
        if not reason and time.monotonic() - start - tests_s < AGAIN_S:
            took = alone(exe, cwd, test, slow)
        alone_s.append((took, test, name, reason))
    over, allowed = [], []
    for secs, test, name, reason in alone_s:
        if secs <= LIMIT_S:
            continue
        if reason:
            allowed.append((secs, test, reason))
        else:
            over.append((secs, test, name))
    total = time.monotonic() - start
    print(f"fast tests: {count} in {len(bins)} binaries, {total:.1f} s (budget {BUDGET_S:.0f} s), {total - tests_s:.0f} s of it to time slow ones again")
    print(f"this machine takes {slow:.1f} times as long as an agent's cloud machine; the times below are that machine's")
    for secs, test in sorted(times, reverse=True)[:3]:
        print(f"  slowest: {test} {secs * 1000:.0f} ms")
    flag([(secs, test) for secs, test in times if FINE_S < secs <= LIMIT_S])
    for secs, test, reason in sorted(allowed, reverse=True):
        print(f"over 100 ms, allowed: {test} {secs * 1000:.0f} ms: {reason}")
    # The worst last: a report that keeps only the end still names what failed.
    for secs, test, name in sorted(over):
        print(f"{LEAVES}: {test} in {name}: {secs * 1000:.0f} ms (make it lighter or #[ignore = \"slow: ...\"]; "
              "a really important one may write `// Over budget: <reason>` above its #[test])")
    if failed:
        print("failed:", ", ".join(failed))
        print("\n".join(broken[:20]))
    if total > BUDGET_S:
        print(f"the fast tests took {total:.0f} s, over the {BUDGET_S:.0f} s budget")
    return 1 if failed or total > BUDGET_S else 0


if __name__ == "__main__":
    sys.exit(main())
