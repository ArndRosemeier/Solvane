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
    ask(token, "POST", f"{repo}/statuses/{sha}", state=state, context="builder", description=str(found["text"])[:140])
    if state == "success":
        try:  # never forced: GitHub refuses to move it back
            ask(token, "PATCH", f"{repo}/git/refs/heads/passed", sha=sha, force=False)
        except urllib.error.HTTPError as why:
            if why.code != 422 or ask(token, "GET", f"{repo}/compare/passed...{sha}")["status"] != "behind":
                raise
    print(f"{repo} {sha[:8]}: told GitHub {state}", flush=True)


def main() -> None:
    token = Path(os.environ["GITHUB_TOKEN_FILE"]).read_text().strip()
    told: dict[str, tuple] = {}
    while True:
        for repo in REPOS:
            try:
                found = json.loads((RESULTS / f"{repo}.json").read_text())
                if told.get(repo) != (found["sha"], found["state"]):
                    tell(token, repo, found)
                    told[repo] = (found["sha"], found["state"])
            except FileNotFoundError:
                pass
            except (OSError, ValueError, KeyError) as why:  # said, and tried again
                print(f"{repo}: {why}", flush=True)
                time.sleep(30)
        time.sleep(5)


if __name__ == "__main__":
    main()
