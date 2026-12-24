"""The Solvane server as the launcher's window sees it: where the game is, the
settings, and the running server with what it says. No window code in here
(`launcher.pyw`), only Python's own library."""
import json
import os
import queue
import re
import subprocess
import sys
import threading
from pathlib import Path

HERE = Path(__file__).resolve().parent
GAME = "solvane.exe" if os.name == "nt" else "solvane"
CHOICES = json.loads((HERE / "choices.json").read_text(encoding="utf-8"))
DEFAULT_PORT = 8492  # game_port in game/coop.json


class Trouble(Exception):
    """Something the player has to know, in words they can act on."""


def find_game(here=HERE, env=os.environ):
    """The game program: beside this folder (the player's build), built in this
    checkout, or the one Play-Solvane installed."""
    root = here.parent
    if (root / GAME).is_file():
        return root / GAME
    if (root / "Cargo.toml").is_file():
        built = root / "target" / "release" / GAME
        if built.is_file():
            return built
        raise Trouble("Solvane has not been built here yet. Double-click start.bat once, then open this again.")
    home = Path(env.get("LOCALAPPDATA") or root) / "SolvaneAlpha" / "Player"
    current = home / "current"
    if current.is_file():
        game = home / current.read_text(encoding="utf-8").strip() / GAME
        if game.is_file():
            return game
    raise Trouble("Solvane is not installed on this computer. Open Play-Solvane once, then open this again.")


def settings_file(env=os.environ):
    """Beside the player's saves (`default_save_root` in rules/src/save.rs)."""
    if env.get("SOLVANE_SAVES"):
        root = Path(env["SOLVANE_SAVES"])
    elif env.get("APPDATA"):
        root = Path(env["APPDATA"]) / "Solvane"
    else:
        root = Path.home() / ".local" / "share" / "solvane"
    return root / "server-launcher.json"


def default_settings():
    return {"name": "Solvane server", "port": DEFAULT_PORT, **{s["option"]: s["default"] for s in CHOICES}}


def load_settings(path):
    """What was chosen last time; the usual settings the first time."""
    out = default_settings()
    if not path.exists():
        return out
    try:
        kept = json.loads(path.read_text(encoding="utf-8"))
        name, port = kept["name"], check_port(kept["port"])
        picked = {s["option"]: kept[s["option"]] for s in CHOICES}
        for s in CHOICES:
            if picked[s["option"]] not in [c["value"] for c in s["choices"]]:
                raise ValueError(s["option"])
        return {"name": str(name), "port": port, **picked}
    except (OSError, ValueError, KeyError, TypeError, Trouble) as e:
        raise Trouble(f"Your last settings could not be read, so these are the usual ones. ({path}: {e!r})")


def save_settings(path, settings):
    path.parent.mkdir(parents=True, exist_ok=True)
    new = path.with_suffix(".new")
    new.write_text(json.dumps(settings, indent=2, ensure_ascii=False), encoding="utf-8")
    os.replace(new, path)


def check_port(text):
    try:
        port = int(str(text).strip())
    except ValueError:
        port = 0
    if not 1024 <= port <= 65535:
        raise Trouble("The port must be a number from 1024 to 65535. The usual one is 8492.")
    return port


def command(game, settings):
    if not settings["name"].strip():
        raise Trouble("Give your server a name first.")
    out = [str(game), "--server", "--name", settings["name"].strip(), "--port", str(check_port(settings["port"]))]
    for s in CHOICES:
        out += [s["option"], settings[s["option"]]]
    return out + ["--quit-with-console"]


class Server:
    """One run of the server. `poll` takes in what it said since last time."""

    def __init__(self, cmd):
        self.state = "starting"  # starting, open, stopping, stopped, failed
        self.version = None
        self.port = None
        self.listed = False
        self.players = []
        self.problems = []
        self.log = []
        self.lines = queue.Queue()
        # No console window on Windows; the lines come through here instead.
        flags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
        try:
            self.process = subprocess.Popen(
                cmd, cwd=Path(cmd[0]).parent, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT, encoding="utf-8", errors="replace", bufsize=1, creationflags=flags)
        except OSError as e:
            raise Trouble(f"The server could not be started: {e}")
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self):
        for line in self.process.stdout:
            self.lines.put(line.rstrip("\r\n"))
        self.lines.put(None)

    def poll(self):
        """Returns the new lines; the state is up to date afterwards."""
        new = []
        while True:
            try:
                line = self.lines.get_nowait()
            except queue.Empty:
                return new
            if line is None:
                code = self.process.wait()
                self.players = []
                self.state = "stopped" if self.state == "stopping" or code == 0 else "failed"
                return new
            new.append(line)
            self.log.append(line)
            self.hear(line)

    def hear(self, line):
        """What one line of the server's console means (game/src/server_mode.rs, standalone.rs)."""
        if m := re.match(r"Solvane server (\S+): building", line):
            self.version = m[1]
        elif m := re.match(r"Open to players on UDP port (\d+)", line):
            self.port = int(m[1])
            if self.state == "starting":
                self.state = "open"
        elif line.startswith("Listed among the open games"):
            self.listed = True
        elif m := re.match(r"Problem: (.*)", line):
            self.problems.append(m[1])
        elif re.match(r"Port \d+ was taken|The world could not be saved", line):
            self.problems.append(line)
        elif m := re.match(r"(.+) joined\.$", line):
            self.players.append(m[1])
        elif (m := re.match(r"(.+) left\.$", line)) and m[1] in self.players:
            self.players.remove(m[1])

    @property
    def running(self):
        return self.state in ("starting", "open", "stopping")

    def why_failed(self):
        text = "\n".join(self.log)
        if "Unknown argument" in text:
            return "This Solvane is older than the launcher. Start the game once so that it updates, then try again."
        said = [line for line in self.log if line.strip()]
        return said[-1] if said else "The server stopped without a word."

    def stop(self):
        """Saves the world and closes. A server still building its world has nothing to save."""
        if self.state == "starting":
            self.state = "stopping"
            self.process.terminate()
        elif self.state == "open":
            self.state = "stopping"
            try:
                self.process.stdin.write("quit\n")
                self.process.stdin.flush()
            except OSError:
                pass  # It is gone already: poll finds out how it ended.

    def kill(self):
        self.process.kill()


def lock(path):
    """Keeps a second launcher from running a second server on the same world.
    Returns the open file (hold on to it), or None when another one has it."""
    path.parent.mkdir(parents=True, exist_ok=True)
    f = open(path, "a+")
    try:
        if os.name == "nt":
            import msvcrt
            f.seek(0)
            msvcrt.locking(f.fileno(), msvcrt.LK_NBLCK, 1)
        else:
            import fcntl
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        f.close()
        return None
    return f


if __name__ == "__main__":
    sys.exit("Open start-server.bat, or launcher.pyw with Python.")
