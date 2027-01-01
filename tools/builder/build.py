"""Checks the newest main of Engine, Solvane and Terrania, one after another, for ever (README.md).

It builds their `main` and nothing else: no other branch, no pull request, no fork. It has no key:
the public repos it reads from GitHub, a private one from the copy that mark.py keeps in /mirror.
Of a repo in PACKED it also makes the finished game for Windows, for mark.py to publish. What it found goes to /results/<repo>-<commit>.json, where mark.py picks
it up. A second thread keeps looking while a check runs, so that a new main is answered at once
(`tools/merge.py check` waits for that answer).
"""

import json
import os
import re
import shutil
import subprocess
import threading
import time
from pathlib import Path

OWNER = "https://github.com/ArndRosemeier/"
REPOS = ["Engine", "Solvane", "Terrania"]
PRIVATE = ["Terrania"]
PACKED = ["Terrania"]  # their tools/pack.py writes the finished game into the zip it is given
WORK = Path(os.environ.get("WORK", "/work"))
RESULTS = Path(os.environ.get("RESULTS", "/results"))
MIRROR = Path(os.environ.get("MIRROR", "/mirror"))
PAUSE_S = 20
LONGEST_S = 3600  # a check that takes longer hangs
RUST = "1.100.1"  # the one the agents' cloud machines have; a newer one brings new lints, and clippy fails on them
SEEN = "waiting its turn"
KEPT = 10  # verdicts of each repo
ZIPS = 3  # finished games of each repo
TARGET_GB = 60  # cargo never clears its folder; past this it starts anew


def git(where: Path, *args: str) -> str:
    return subprocess.run(["git", *args], cwd=where, check=True, capture_output=True, text=True, timeout=1800).stdout.strip()


def source(repo: str) -> str:
    return (MIRROR / f"{repo}.git").as_uri() if repo in PRIVATE else OWNER + repo


def heads(repo: str) -> dict[str, str]:
    lines = git(WORK, "ls-remote", source(repo), "refs/heads/main", "refs/heads/passed").splitlines()
    return {ref.rsplit("/", 1)[1]: sha for sha, ref in (line.split("\t") for line in lines)}


def checkout(repo: str, sha: str) -> Path:
    here = WORK / repo
    if not (here / ".git/config").exists():
        shutil.rmtree(here, ignore_errors=True)
        git(WORK, "clone", "-q", "--filter=blob:none", "--single-branch", "--no-checkout", source(repo), repo)
    git(here, "fetch", "-q", "origin", "+refs/heads/main:refs/remotes/origin/main")
    if "passed" in heads(repo):  # Engine asks it which platform code changed since
        git(here, "fetch", "-q", "origin", "+refs/heads/passed:refs/remotes/origin/passed")
    git(here, "checkout", "-q", "--force", "--detach", sha)
    git(here, "clean", "-fdq")
    return here


def rust() -> None:
    if not (WORK / "cargo/bin/cargo").exists():
        subprocess.run("curl -fsSL https://static.rust-lang.org/rustup/rustup-init.sh | sh -s -- -y --no-modify-path --profile minimal"
                       f" --default-toolchain {RUST} -c clippy -c rustfmt -t x86_64-pc-windows-gnu -t wasm32-unknown-unknown", shell=True, check=True)


def nightly(engine: Path) -> None:
    """The compiler Engine's check of the web page asks for; the version stands in Engine's tools/web.py."""
    get = "import subprocess, sys; sys.path.insert(0, 'tools'); import web; web.has_nightly() or subprocess.run(web.GET_NIGHTLY.split(), check=True)"
    subprocess.run(["python3", "-B", "-c", get], cwd=engine, check=True)


WRITING = threading.Lock()


def verdict(repo: str, sha: str) -> Path:
    return RESULTS / f"{repo}-{sha}.json"


def decided(repo: str, sha: str) -> bool:
    found = verdict(repo, sha)
    return found.exists() and json.loads(found.read_text())["state"] != "pending"


def report(repo: str, sha: str, state: str, text: str, log: str = "") -> None:
    """Whole or not at all: mark.py may look at any moment."""
    here = verdict(repo, sha)
    with WRITING:
        if text == SEEN and here.exists():
            return
        new = here.with_suffix(".new")
        new.write_text(json.dumps({"repo": repo, "sha": sha, "state": state, "text": text, "log": log}))
        new.replace(here)
        for old in sorted(RESULTS.glob(f"{repo}-*.json"), key=lambda f: f.stat().st_mtime)[:-KEPT]:
            old.unlink()
    print(f"{repo} {sha[:8]}: {state}, {text}", flush=True)


def watch() -> None:
    """Says of every new main that it was seen, also while another one is being checked."""
    while True:
        for repo in REPOS:
            try:
                report(repo, heads(repo)["main"], "pending", SEEN)
            except (subprocess.SubprocessError, OSError, KeyError, ValueError):
                pass  # main() asks the same and says what is wrong
        time.sleep(PAUSE_S)


def leaving(log: str) -> str:
    """The tests that are too slow to stay among the fast ones, as many as GitHub's 140 characters
    hold, the worst first. They hold nothing back; `tools/merge.py check` shows this line."""
    names = [name.rsplit("::", 1)[-1] for name in re.findall(r"has to leave the fast tests: (\S+)", log)][::-1]
    if not names:
        return ""
    said, left = names[0][:75], len(names) - 1
    while left and len(said) + len(names[-left]) < 75:
        said += ", " + names[-left]
        left -= 1
    return f"; {len(names)} too slow for the fast tests: {said}{' and more' if left else ''}"


def pack(repo: str, sha: str, here: Path, out) -> int:
    """The finished game, whole or not at all, beside the verdicts."""
    zip_file = RESULTS / f"{repo}-{sha}.zip"
    new = zip_file.with_suffix(".part")
    print("pack: the game for Windows", file=out, flush=True)
    code = subprocess.run(["python3", "-B", "tools/pack.py", str(new)], cwd=here, stdout=out, stderr=subprocess.STDOUT, timeout=LONGEST_S).returncode
    if code:
        new.unlink(missing_ok=True)
        print("pack: FAILED", file=out, flush=True)
        return code
    new.replace(zip_file)
    for old in sorted(RESULTS.glob(f"{repo}-*.zip"), key=lambda f: f.stat().st_mtime)[:-ZIPS]:
        old.unlink()
    return 0


def check(repo: str, sha: str) -> None:
    here = checkout(repo, sha)
    target = here / "target"
    if target.exists() and int(subprocess.run(["du", "-s", "-BG", str(target)], capture_output=True, text=True).stdout.split("G")[0]) > TARGET_GB:
        shutil.rmtree(target)
    if repo == "Engine":
        nightly(here)
    report(repo, sha, "pending", "being checked")
    began = time.monotonic()
    log = WORK / f"{repo}.log"
    with log.open("w") as out:
        try:
            code = subprocess.run(["python3", "-B", "tools/check.py"], cwd=here, stdout=out, stderr=subprocess.STDOUT, timeout=LONGEST_S).returncode
            if code == 0 and repo in PACKED:
                code = pack(repo, sha, here, out)
        except subprocess.TimeoutExpired:
            code = -1
    took = f"{time.monotonic() - began:.0f} s"
    tail = log.read_text(errors="replace")[-6000:]
    if code == 0:
        report(repo, sha, "success", f"passed in {took}{leaving(log.read_text(errors='replace'))}")
    else:
        said = [line.strip() for line in tail.splitlines() if "FAILED" in line or line.startswith("error")]
        report(repo, sha, "failure", f"{said[-1] if said else 'it stopped without a word'} ({took})", tail)


def main() -> None:
    threading.Thread(target=watch, daemon=True).start()
    rust()
    while True:
        for repo in REPOS:
            try:
                sha = heads(repo)["main"]
                if not decided(repo, sha):
                    check(repo, sha)
            except (subprocess.SubprocessError, OSError, KeyError, ValueError) as why:  # GitHub away, disk full: said, and tried again
                print(f"{repo}: {why} {getattr(why, 'stderr', '') or ''}", flush=True)
        time.sleep(PAUSE_S)


if __name__ == "__main__":
    main()
