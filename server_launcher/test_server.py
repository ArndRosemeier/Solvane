"""Run with python3 -B server_launcher/test_server.py. No window and no game: a stand-in plays the server."""
import json
import os
import sys
import tempfile
import time
import unittest
from pathlib import Path

import server
from server import Server, Trouble

STAND_IN = """
import sys
def say(line): print(line, flush=True)
say("Solvane server 0.867: building the world (this takes a while)...")
say('Open to players on UDP port 8492 as "Home" (up to 4 players).')
say("Listed among the open games (code ABCD).")
say("Lorenzo joined.")
say("Mili left joined.")
say("Lorenzo left.")
for line in sys.stdin:
    if line.strip() == "quit":
        say("World saved (here).")
        break
"""


def until(run, state):
    end = time.monotonic() + 10
    while run.state != state:
        if time.monotonic() > end:
            raise AssertionError(f"still {run.state}: {run.log}")
        run.poll()
        time.sleep(0.005)


class ServerTests(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.root = Path(self.dir.name)

    def start(self, code):
        run = Server([sys.executable, "-c", code])
        self.addCleanup(run.process.stdout.close)
        self.addCleanup(run.process.stdin.close)
        return run

    def game(self, *folders):
        path = self.root.joinpath(*folders, server.GAME)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(b"")
        return path

    def test_it_opens_counts_players_and_stops(self):
        run = self.start(STAND_IN)
        until(run, "open")
        while not run.log[-1].endswith("Lorenzo left."):
            run.poll()
        self.assertEqual((run.version, run.port, run.listed, run.players), ("0.867", 8492, True, ["Mili left"]))
        run.stop()
        until(run, "stopped")
        self.assertEqual(run.log[-1], "World saved (here).")

    def test_a_server_that_dies_says_why(self):
        run = self.start("import sys; sys.exit('Error: the port is gone')")
        until(run, "failed")
        self.assertEqual(run.why_failed(), "Error: the port is gone")
        run = self.start("import sys; print('Unknown argument `--difficulty`'); sys.exit(1)")
        until(run, "failed")
        self.assertIn("older than the launcher", run.why_failed())

    def test_it_can_be_stopped_while_the_world_is_built(self):
        run = self.start("import time; time.sleep(60)")
        run.stop()
        until(run, "stopped")

    def test_problems_of_an_open_server_are_kept(self):
        run = self.start("print('Problem: Only players on your own network can join: x')")
        until(run, "stopped")
        self.assertEqual(run.problems, ["Only players on your own network can join: x"])

    def test_the_game_is_found_in_each_of_its_homes(self):
        here, env = self.root / "a" / "server_launcher", {"LOCALAPPDATA": str(self.root / "local")}
        here.mkdir(parents=True)
        with self.assertRaisesRegex(Trouble, "Open Play-Solvane once"):
            server.find_game(here, env)
        installed = self.game("local", "SolvaneAlpha", "Player", "abc")
        (installed.parents[1] / "current").write_text("abc")
        self.assertEqual(server.find_game(here, env), installed)
        (self.root / "a" / "Cargo.toml").write_text("")
        with self.assertRaisesRegex(Trouble, "start.bat"):
            server.find_game(here, env)
        built = self.game("a", "target", "release")
        self.assertEqual(server.find_game(here, env), built)
        beside = self.game("a")
        self.assertEqual(server.find_game(here, env), beside)

    def test_settings_are_kept_and_damage_is_told(self):
        path = self.root / "saves" / "server-launcher.json"
        self.assertEqual(server.load_settings(path), server.default_settings())
        chosen = {**server.default_settings(), "name": "Zuhause", "--xp": "1.5", "--monsters": "high"}
        server.save_settings(path, chosen)
        self.assertEqual(server.load_settings(path), chosen)
        for bad in ("{", "[]", json.dumps({**chosen, "--xp": "9"}), json.dumps({**chosen, "port": 1})):
            path.write_text(bad)
            with self.assertRaisesRegex(Trouble, "could not be read"):
                server.load_settings(path)

    def test_the_command_has_every_setting(self):
        chosen = {**server.default_settings(), "name": " Home ", "--difficulty": "hard"}
        self.assertEqual(server.command("solvane", chosen), [
            "solvane", "--server", "--name", "Home", "--port", "8492", "--difficulty", "hard",
            "--monsters", "normal", "--xp", "1", "--quit-with-console"])
        for wrong in ({"name": " "}, {"port": "http"}, {"port": "80"}):
            with self.assertRaises(Trouble):
                server.command("solvane", {**chosen, **wrong})

    def test_only_one_window_at_a_time(self):
        path = self.root / "lock"
        first = server.lock(path)
        self.assertIsNone(server.lock(path))
        first.close()
        again = server.lock(path)
        self.assertIsNotNone(again)
        again.close()


if __name__ == "__main__":
    os.chdir(Path(__file__).resolve().parent)
    unittest.main()
