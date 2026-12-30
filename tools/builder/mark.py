"""Tells GitHub what build.py found, and moves `passed` to a main that passed (README.md).

The one program here that knows the token. It runs nothing from the repos: it reads a commit's
name and a verdict from /results and believes the name only when that commit is on main.
"""

import json
import os
import re
import time
import urllib.error
import urllib.request
from pathlib import Path

API = os.environ.get("GITHUB_API", "https://api.github.com") + "/repos/ArndRosemeier/"
REPOS = ["Engine", "Solvane"]
RESULTS = Path(os.environ.get("RESULTS", "/results"))
STATES = ("pending", "success", "failure")


def ask(token: str, method: str, path: str, **fields: object) -> dict:
    request = urllib.request.Request(API + path, method=method, data=json.dumps(fields).encode() if fields else None, headers={
        "Authorization": f"Bearer {token}", "Accept": "application/vnd.github+json", "User-Agent": "main-builder"})
    with urllib.request.urlopen(request, timeout=30) as answer:
        return json.load(answer)


def tell(token: str, repo: str, found: dict) -> None:
    sha, state = found["sha"], found["state"]
    if not re.fullmatch(r"[0-9a-f]{40}", sha) or state not in STATES:
        raise ValueError(f"no verdict: {sha!r} {state!r}")
    if ask(token, "GET", f"{repo}/compare/main...{sha}")["status"] not in ("identical", "behind"):
        raise ValueError(f"{sha} is not on main")
    said = {"state": state, "description": str(found["text"])[:140]}
    there = [t for t in ask(token, "GET", f"{repo}/commits/{sha}/status")["statuses"] if t["context"] == "builder"]
    if not there or any(there[0][k] != said[k] for k in said):  # not told yet, in a life before this one
        if state == "failure":  # before the status, so that whoever waits for that finds it
            ask(token, "POST", f"{repo}/commits/{sha}/comments", body=f"The check of main failed: {found['text']}\n\n````\n{found['log']}\n````")
        ask(token, "POST", f"{repo}/statuses/{sha}", context="builder", **said)
    if state == "success":
        try:  # never forced: GitHub refuses to move it back
            ask(token, "PATCH", f"{repo}/git/refs/heads/passed", sha=sha, force=False)
        except urllib.error.HTTPError:  # is it there already, or past it?
            if ask(token, "GET", f"{repo}/compare/passed...{sha}")["status"] not in ("behind", "identical"):
                raise
    print(f"{repo} {sha[:8]}: told GitHub {state}", flush=True)


def main() -> None:
    told: dict[str, tuple] = {}
    said = ""
    while True:
        # Read anew each time: the token may come, or be replaced, while this runs.
        try:
            token = Path(os.environ["GITHUB_TOKEN_FILE"]).read_text().strip()
            why = "" if token else "no token yet: README.md says where it goes"
        except OSError as fault:
            token, why = "", f"the token cannot be read, so GitHub hears nothing (chmod 644 github_token, see README.md): {fault}"
        if why and why != said:
            print(why, flush=True)
        said = why
        for file in RESULTS.glob("*.json") if token else []:
            try:
                found = json.loads(file.read_text())
                now = (found["state"], found["text"])
                if found["repo"] in REPOS and told.get(file.name) != now:
                    tell(token, found["repo"], found)
                    told[file.name] = now
            except (OSError, ValueError, KeyError) as why:  # said, and tried again
                print(f"{file.name}: {why}", flush=True)
                time.sleep(30)
        time.sleep(5)


if __name__ == "__main__":
    main()
