"""Start the muted Engine #356 run from a separate checkout. Python 3.9+."""
import argparse
import csv
import json
import os
from pathlib import Path
import subprocess
import tempfile
import zipfile

GAME = '2ef756070f270320b3088644e96dbc266fb2d75c'
OLD = b'f293ea911d2240299f8e8ed4c6cc0f7de15e0bec'
ENGINE = b'f93a92c6e2cb05e28cf36e64d6d31aa066d7cd2c'


def prepare(source, root):
    game = root / 'game'
    subprocess.run(['git', 'clone', '--local', '--no-checkout', str(source), str(game)], check=True)
    if subprocess.run(['git', 'cat-file', '-e', GAME], cwd=game).returncode:
        subprocess.run(['git', 'fetch', 'https://github.com/ArndRosemeier/Solvane.git', GAME],
                       cwd=game, check=True)
    subprocess.run(['git', 'checkout', '--detach', GAME], cwd=game, check=True)
    for name, count in [('Cargo.toml', 3), ('Cargo.lock', 6)]:
        path = game / name
        data = path.read_bytes()
        if data.count(OLD) != count:
            raise RuntimeError(f'Unexpected Engine pin in {name}')
        path.write_bytes(data.replace(OLD, ENGINE))
    return game


def run(game, root, label):
    output = root / label
    output.mkdir()
    settings = output / 'settings.json'
    settings.write_text(json.dumps({'display': {'vsync': False}, 'graphics': {
        'quality': 'high', 'render_scale': 1.0, 'target_fps': 0}}), encoding='utf-8')
    capture = output / 'frames.csv'
    env = {k: v for k, v in os.environ.items() if not k.startswith(('SOLVANE_', 'ENGINE_'))}
    env.update(SOLVANE_MUTE='1', SOLVANE_DEMO='0', SOLVANE_START='valenport:market',
               SOLVANE_SAVES=str(output / 'saves'), SOLVANE_OPTIONS=str(settings),
               ENGINE_FRAME_CAPTURE=str(capture))
    exe = root / 'target' / 'release' / ('solvane.exe' if os.name == 'nt' else 'solvane')
    print("Follow King's Causeway east to (-1700, -350) and return to the market.")
    print("Rest five seconds each time. Complete three returns, then exit normally.", flush=True)
    subprocess.run([str(exe)], cwd=game, env=env, check=True)
    with capture.open(encoding='utf-8', newline='') as f:
        rows = csv.DictReader(f)
        scales = {row['scale_pct'] for row in rows}
    if not scales:
        raise RuntimeError(f'No samples captured. See {output}')
    print('Recorded scale percentages:', sorted(scales))
    bundle = root / (label + '.zip')
    with zipfile.ZipFile(bundle, 'x', zipfile.ZIP_DEFLATED) as z:
        for path in [settings, capture, game / 'hitch.log']:
            if path.exists():
                z.write(path, path.name)
        z.writestr('revisions.txt', f'Solvane {GAME}\nEngine {ENGINE.decode()}\n')
    print('Local results:', bundle, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source', nargs='?', default='.', type=Path, help='local Solvane checkout')
    parser.add_argument('--warm', action='store_true', help='launch a second run after the first')
    args = parser.parse_args()
    source = args.source.resolve()
    if not (source / 'game/src/main.rs').is_file() or not (source / '.git').exists():
        parser.error('Run from a Solvane checkout or give its path.')
    root = Path(tempfile.mkdtemp(prefix='Valenport356-')).resolve()
    print('Test folder:', root, flush=True)
    game = prepare(source, root)
    subprocess.run(['cargo', 'build', '--locked', '--release', '--target-dir', str(root / 'target'),
                    '-p', 'solvane_game', '--bin', 'solvane'], cwd=game, check=True)
    run(game, root, 'first')
    if args.warm:
        run(game, root, 'warm')


if __name__ == '__main__':
    main()
