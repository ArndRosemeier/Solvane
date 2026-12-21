"""Runs play-solvane.sh against a local fixture release: a first install, a
start with nothing new, an update that retires the old build, and a damaged
package. Works on macOS and Linux (dialogs and the CPU check are stubbed).
`python3 -B website/download/mac/test_launcher.py`"""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from pack import MAC_GROUPS, MAC_MANIFEST, package  # noqa: E402

GAME = """#!/bin/sh
[ -f game/assets/file.dat ] || { echo missing game files >&2; exit 3; }
[ "$1" = --check-install ] && exit 0
echo "$PWD" > "$HOME/played"
"""


def release(root, tag, data):
    """A source tree and its packed Mac release under releases/download/<tag>."""
    src = root / ("src-" + tag)
    for group in MAC_GROUPS:
        for name in group:
            f = src / name
            if name in ("solvane", "solvane-server"):
                f.parent.mkdir(parents=True, exist_ok=True)
                f.write_text(GAME)
                continue
            if not f.suffix:
                f = f / "file.dat"
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_bytes(data)
    out = root / "releases" / "download" / tag
    package(src, out, tag, limit=64, macos=True)
    latest = root / "releases" / "latest" / "download"
    latest.mkdir(parents=True, exist_ok=True)
    shutil.copy(out / MAC_MANIFEST, latest / MAC_MANIFEST)
    return out


def main():
    with tempfile.TemporaryDirectory() as work:
        root = Path(work)
        home = root / "home"
        stubs = root / "bin"
        home.mkdir()
        stubs.mkdir()
        for name, body in (("osascript", 'echo "$@" >> "$HOME/dialogs"; echo "button returned:Play"'),
                           ("uname", 'echo arm64')):
            (stubs / name).write_text("#!/bin/sh\n" + body + "\n")
            (stubs / name).chmod(0o755)
        script = (HERE / "play-solvane.sh").read_text()
        script = script.replace('RELEASES="https://github.com/ArndRosemeier/Solvane/releases/"',
                                f'RELEASES="file://{root}/releases/"')
        script = script.replace("--proto '=https'", "--proto '=file'")
        launcher = root / "play-solvane.sh"
        launcher.write_text(script)
        env = dict(os.environ, HOME=str(home), PATH=f"{stubs}:{os.environ['PATH']}")
        player = home / "Library/Application Support/SolvaneAlpha/Player"

        def run():
            (home / "played").unlink(missing_ok=True)
            done = subprocess.run(["bash", str(launcher)], env=env, capture_output=True, text=True)
            assert done.returncode == 0, done.stderr + (home / "dialogs").read_text()
            return Path((home / "played").read_text().strip())

        release(root, "windows-1.0.1", b"one")
        first = run()
        assert first.parent == player and (player / "current").read_text().strip() == first.name
        assert run() == first, "a second start reuses the build"
        release(root, "windows-1.0.2", b"two")
        second = run()
        assert second != first and not first.exists(), "an update retires the old build"
        packs = {p.name for p in (player / "packages").iterdir()}
        listed = {line.split()[0] + ".svpack" for line in
                  (root / "releases/download/windows-1.0.2" / MAC_MANIFEST).read_text().splitlines()[1:]}
        assert packs == listed, "packages of old releases go"
        third = release(root, "windows-1.0.3", b"three")
        victim = sorted(third.glob("*.svpack"))[-1]
        victim.write_bytes(b"damaged")
        assert run() == second, "a damaged download keeps the installed build (after asking)"
        assert "damaged" in (home / "dialogs").read_text()
    print("mac launcher: install, reuse, update, damaged download all fine")


main()
