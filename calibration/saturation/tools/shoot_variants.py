"""Shoot the continent scene with several air (light.json) variants.

Run from the Solvane worktree root:  python shoot_variants.py <engine dir> <out dir> [variant ...]
Edits data/looks/light.json per variant and always restores it.
"""
import json, os, shutil, subprocess, sys, time, copy

ENGINE, OUT = sys.argv[1], sys.argv[2]
ONLY = sys.argv[3:]
LIGHT = os.path.join("data", "looks", "light.json")
ORIG = open(LIGHT, encoding="utf-8").read()

def airs(d):
    yield d["regions"]["suncoast_downs"]["atmosphere"]
    for a in d["air"].values():
        yield a

def clear(haze, height, dist_mul):
    def f(d):
        for a in airs(d):
            a["haze"] = haze
            a["haze_height_m"] = height
            a["distance_scale"] = round(a["distance_scale"] * dist_mul, 2)
    return f

VARIANTS = {
    "v0": (lambda d: None, {}),
    "v1": (clear(4.0, 1200, 2.0), {}),
    "v2": (clear(8.0, 1200, 1.5), {}),
}

COMMON = {"SOLVANE_MUTE": "1", "ENGINE_NO_DIALOGS": "1"}
SHOTS = [
    # name, env, frames, shots (frame -> file name)
    ("place", {"CONT_VIEW": "place", "CONT_HOUR": "15.5", "CONT_EYE": "-1277,-317,2.5", "CONT_LOOK": "-957,-293,1.0"}, 110, {None: "suncoast_p1"}),
    ("place", {"CONT_VIEW": "place", "CONT_HOUR": "15.5", "CONT_EYE": "865,-1218,2.5", "CONT_LOOK": "1145,-1074,1.0"}, 110, {None: "brambleford_p1"}),
    ("place", {"CONT_VIEW": "place", "CONT_HOUR": "15.5", "CONT_EYE": "1008,-1788,2.5", "CONT_LOOK": "1288,-1636,1.0"}, 110, {None: "brambleford_p2"}),
    ("tour", {"CONT_VIEW": "tour", "CONT_FROM": "bloodsteppe_way_spire", "CONT_TO": "grom_vash", "CONT_STOPS": "5",
              "CONT_STOP_FRAMES": "30", "CONT_HEIGHT": "2.5", "CONT_HOUR": "16.5"}, 150,
     {29: "bloodsteppe_tour29", 89: "bloodsteppe_tour89", 119: "crags_road1", None: "crags_road2"}),
    ("tour", {"CONT_VIEW": "tour", "CONT_FROM": "oakhaven", "CONT_TO": "gnollcrag_warrens", "CONT_STOPS": "4",
              "CONT_STOP_FRAMES": "30", "CONT_HEIGHT": "2.5", "CONT_HOUR": "10"}, 120,
     {59: "pineward_tour59", 89: "pineward_tour89", None: "pineward_tour119"}),
]

target = os.environ.get("CARGO_TARGET_DIR", "target")
vdir = os.path.join(target, "verify", "continent")
log = open(os.path.join(OUT, "log.txt"), "a", encoding="utf-8")
try:
    for vname, (edit, extra) in VARIANTS.items():
        if ONLY and vname not in ONLY:
            continue
        d = json.loads(ORIG)
        edit(d)
        with open(LIGHT, "w", encoding="utf-8") as f:
            json.dump(d, f, indent=1)
        for kind, env, frames, files in SHOTS:
            e = dict(os.environ, **COMMON, **env, **extra)
            shots = ",".join(str(k) for k in files if k is not None)
            cmd = [sys.executable, os.path.join(ENGINE, "tools", "verify.py"), "continent",
                   "--manifest-path", "Cargo.toml", "--frames", str(frames), "--width", "1376", "--height", "768"]
            if shots:
                cmd += ["--shots", shots]
            t0 = time.time()
            r = subprocess.run(cmd, env=e, capture_output=True, text=True)
            log.write(f"{vname} {files} exit {r.returncode} {time.time()-t0:.0f}s\n{r.stdout[-800:]}\n{r.stderr[-800:]}\n")
            log.flush()
            for k, name in files.items():
                src = os.path.join(vdir, "screenshot.png" if k is None else f"shot-{k}.png")
                if os.path.exists(src):
                    shutil.copy(src, os.path.join(OUT, f"{name}-{vname}.png"))
finally:
    with open(LIGHT, "w", encoding="utf-8") as f:
        f.write(ORIG)
