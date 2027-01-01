"""Tells GitHub what build.py found, and moves `passed` to a main that passed (README.md).

The one program here that knows the token. It runs nothing from the repos: it reads a commit's
name and a verdict from /results and believes the name only when that commit is on main. It also
keeps a copy of each private repo in /mirror, for build.py, which has no key, and puts the finished
games build.py made on GitHub, in the release `windows` of their repo.
"""

import base64
import json
import os
import re
import subprocess
import time
import urllib.error
import urllib.request
from pathlib import Path

API = os.environ.get("GITHUB_API", "https://api.github.com") + "/repos/ArndRosemeier/"
REPOS = ["Engine", "Solvane", "Terrania"]
PRIVATE = ["Terrania"]
RESULTS = Path(os.environ.get("RESULTS", "/results"))
MIRROR = Path(os.environ.get("MIRROR", "/mirror"))
GIT = os.environ.get("GITHUB_GIT", "https://github.com") + "/ArndRosemeier/"
MIRROR_S = 20
RELEASE = "windows"
GAMES = 3  # finished games that stay on GitHub
STATES = ("pending", "success", "failure")


def ask(token: str, method: str, path: str, **fields: object) -> dict:
    request = urllib.request.Request(API + path, method=method, data=json.dumps(fields).encode() if fields else None, headers={
        "Authorization": f"Bearer {token}", "Accept": "application/vnd.github+json", "User-Agent": "main-builder"})
    with urllib.request.urlopen(request, timeout=30) as answer:
        return json.load(answer)


def mirror(token: str, repo: str) -> None:
    """The newest main and `passed` of a private repo, in a folder build.py can read."""
    here = MIRROR / f"{repo}.git"
    if not (here / "HEAD").exists():
        subprocess.run(["git", "init", "-q", "--bare", "-b", "main", str(here)], check=True, capture_output=True, text=True, timeout=60)
    # The key goes by the environment: a command line can be read by others, and a config file stays.
    key = base64.b64encode(f"x-access-token:{token}".encode()).decode()
    env = dict(os.environ, GIT_TERMINAL_PROMPT="0", GIT_CONFIG_COUNT="1", GIT_CONFIG_KEY_0="http.extraHeader", GIT_CONFIG_VALUE_0=f"Authorization: Basic {key}")
    refs = [f"+refs/heads/{name}:refs/heads/{name}" for name in ("main", "passed")]
    subprocess.run(["git", "fetch", "-q", "--no-tags", GIT + repo, *refs], cwd=here, env=env, check=True, capture_output=True, text=True, timeout=900)


def publish(token: str, repo: str, sha: str, file: Path) -> None:
    """Puts a finished game into the release `windows`, the newest few stay."""
    try:
        release = ask(token, "GET", f"{repo}/releases/tags/{RELEASE}")
    except urllib.error.HTTPError as fault:
        if fault.code != 404:
            raise
        release = ask(token, "POST", f"{repo}/releases", tag_name=RELEASE, target_commitish=sha, name=f"{repo} for Windows",
                      body="Built by itself from each version of main that passed its checks.")
    name = f"{repo}-{sha[:8]}.zip"
    there = {a["name"]: a for a in release["assets"]}
    if there.get(name, {}).get("state") == "uploaded":
        return
    if name in there:  # an upload that broke off
        remove(token, repo, there.pop(name))
    with file.open("rb") as body:  # read while it is sent: this container has little memory
        request = urllib.request.Request(f"{release['upload_url'].partition('{')[0]}?name={name}", method="POST", data=body, headers={
            "Authorization": f"Bearer {token}", "Content-Type": "application/zip", "Content-Length": str(file.stat().st_size), "User-Agent": "main-builder"})
        with urllib.request.urlopen(request, timeout=900) as answer:
            answer.read()
    for old in sorted(there.values(), key=lambda a: a["created_at"])[: -(GAMES - 1)]:
        remove(token, repo, old)
    print(f"{repo} {sha[:8]}: {name} is on GitHub", flush=True)


def remove(token: str, repo: str, asset: dict) -> None:
    request = urllib.request.Request(f"{API}{repo}/releases/assets/{asset['id']}", method="DELETE", headers={
        "Authorization": f"Bearer {token}", "User-Agent": "main-builder"})
    urllib.request.urlopen(request, timeout=30).close()


def tell(token: str, repo: str, found: dict) -> None:
    sha, state = found["sha"], found["state"]
    if not re.fullmatch(r"[0-9a-f]{40}", sha) or state not in STATES:
        raise ValueError(f"no verdict: {sha!r} {state!r}")
    if ask(token, "GET", f"{repo}/compare/main...{sha}")["status"] not in ("identical", "behind"):
        raise ValueError(f"{sha} is not on main")
    game = RESULTS / f"{repo}-{sha}.zip"
    if state == "success" and game.exists():  # first, so that `passed` never stands at a version without its game
        publish(token, repo, sha, game)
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
    looked = -MIRROR_S
    away: dict[str, str] = {}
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
        if token and time.monotonic() - looked >= MIRROR_S:
            for repo in PRIVATE:
                fault = ""
                try:
                    mirror(token, repo)
                except (subprocess.SubprocessError, OSError) as why:
                    fault = f"{repo} cannot be read (may the token see it? README.md): {getattr(why, 'stderr', '') or why}"
                if fault and fault != away.get(repo):
                    print(fault, flush=True)
                away[repo] = fault
            looked = time.monotonic()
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
