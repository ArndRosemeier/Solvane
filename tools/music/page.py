#!/usr/bin/env python3
"""Builds the listening page for the background music: every piece of data/soundtrack.json by list,
to play, compare and mark for replacing.

    python tools/music/page.py <out dir>

Writes <out>/index.html and <out>/m/<id>.mp3 (MP3 copies of assets/music/*.ogg, made once; a page
host may not serve Ogg). Publish the folder as it is. Needs ffmpeg.
"""
import html, json, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
D = json.loads((ROOT / "data" / "soundtrack.json").read_text(encoding="utf-8"))

# The lists in the order of the page, with the words a player would use.
GROUPS = [
    ("The lands by day", [
        ("suncoast", "Suncoast Downs and the land round Valenport"),
        ("vale", "Brambleford Vale"),
        ("riverlands", "The Amber Riverlands"),
        ("pineward", "Oakhaven and the Pineward March"),
        ("crags", "Grom-Vash and the Red Crags"),
        ("steppe", "The Eastern Bloodsteppe"),
        ("fen", "Duskhollow Fen"),
        ("ashen", "The Ashen Marches"),
        ("sundered", "The Sundered Coast"),
    ]),
    ("Dawn, dusk and night", [
        ("dawn", "Dawn in the gentle lands"),
        ("dusk", "Dusk in the gentle lands"),
        ("night", "Night in the gentle lands"),
        ("night_dry", "Night in the crags and on the steppe"),
        ("night_dark", "Night in the fen, the marches and on the Sundered Coast"),
    ]),
    ("Towns", [
        ("khaz_durn_day", "Khaz-Dûrn by day"),
        ("khaz_durn_night", "Khaz-Dûrn at night"),
        ("kraghold_day", "Kraghold by day"),
        ("kraghold_night", "Kraghold at night"),
        ("morrow_day", "Nyx-Vael by day"),
        ("morrow_night", "Nyx-Vael at night"),
        ("sylvaris_day", "Sylvaris by day"),
        ("sylvaris_night", "Sylvaris at night"),
        ("vael_root_day", "Vael-Root by day"),
        ("vael_root_night", "Vael-Root at night"),
        ("town", "Human towns and villages"),
        ("town_harbor", "Valenport"),
        ("town_halfling", "Halfling towns"),
        ("town_frontier", "Oakhaven"),
        ("town_orc", "Orc strongholds and camps"),
        ("town_night", "Towns at night"),
    ]),
    ("Under the ground", [
        ("cave", "Caves"),
        ("crypt", "Barrows, keeps and crypts"),
        ("vault", "The arcane vault"),
    ]),
    ("Fights", [
        ("combat", "Fights anywhere"),
        ("combat_dry", "Fights in the crags and on the steppe"),
        ("combat_dark", "Fights in dark lands and under the ground"),
    ]),
    ("Front end", [("title_orrery", "Title screen, first"), ("title_heroic", "Title screen, after a short pause")]),
    ("The way in", [("travel", "The flight through the loading tunnel into the world")]),
]


def main():
    out = Path(sys.argv[1])
    (out / "m").mkdir(parents=True, exist_ok=True)

    def mp3(t):
        dst = out / "m" / f"{t['id']}.mp3"
        if not dst.exists():
            subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(ROOT / "assets" / "music" / f"{t['id']}.ogg"),
                            "-c:a", "libmp3lame", "-b:a", "96k", str(dst)], check=True)

    with ThreadPoolExecutor(8) as pool:
        list(pool.map(mp3, D["tracks"]))

    listed = {l for _, lists in GROUPS for l, _ in lists}
    missing = {t["list"] for t in D["tracks"]} - listed
    if missing:
        sys.exit(f"page.py has no heading for the lists {sorted(missing)}")
    tracks = [{k: t[k] for k in ("id", "title", "list", "seconds", "prompt")} for t in D["tracks"]]
    total = sum(t["seconds"] for t in tracks)
    page = PAGE.replace("/*TRACKS*/", json.dumps(tracks, ensure_ascii=False)) \
        .replace("/*GROUPS*/", json.dumps(GROUPS, ensure_ascii=False)) \
        .replace("/*VOLUMES*/", json.dumps({"calm": D["play"]["volume"], "combat": D["combat"]["volume"]})) \
        .replace("<!--COUNT-->", str(len(tracks))) \
        .replace("<!--HOURS-->", f"{int(total // 3600)} h {int(total % 3600 // 60)} min") \
        .replace("<!--MODEL-->", html.escape(D["made_with"]["model"]))
    (out / "index.html").write_text(page, encoding="utf-8")
    print(out / "index.html", len(tracks), "pieces")


PAGE = r"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Solvane soundtrack</title>
<meta name="claude:search" content="The background music of the game Solvane: every recorded piece grouped by where it plays (lands, night, towns, caves, fights, front end). Click a piece to hear it, switch between full level and the quiet level of the game, and mark pieces to replace. A dark page with a list of tracks and a player bar at the bottom.">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=IBM+Plex+Mono:wght@400&family=IBM+Plex+Sans:wght@400;500;600&family=Spectral:ital,wght@0,500;0,600;1,500&display=swap" rel="stylesheet">
<style>
:root {
  /* One world: the night the game's moon-glass UI lives in. A list to work through, a player that stays. */
  --night: #131a24;
  --slate: #1c2633;
  --line: #2f3d4f;
  --silver: #dfe6ee;
  --dim: #93a1b3;
  --lamp: #e9b872;
  --mark: #e0796a;
  --display: "Spectral", Georgia, serif;
  --body: "IBM Plex Sans", "Segoe UI", system-ui, sans-serif;
  --mono: "IBM Plex Mono", Consolas, monospace;
  color-scheme: dark;
}
* { box-sizing: border-box; }
html, body { margin: 0; }
body { background: var(--night); color: var(--silver); font: 400 15px/1.5 var(--body); padding: 0 20px 150px; }
main { max-width: 860px; margin: 0 auto; }
header { padding: 36px 0 8px; }
h1 { font: 600 34px/1.15 var(--display); margin: 0 0 6px; text-wrap: balance; }
header p { color: var(--dim); margin: 0 0 14px; max-width: 65ch; }
.bar { display: flex; flex-wrap: wrap; gap: 10px 18px; align-items: center; padding: 12px 0 4px; }
.seg { display: inline-flex; border: 1px solid var(--line); border-radius: 8px; overflow: hidden; }
.seg button { border: 0; border-radius: 0; }
.seg button[aria-pressed="true"] { background: var(--lamp); color: var(--night); font-weight: 600; }
button { font: 500 14px/1 var(--body); color: var(--silver); background: var(--slate); border: 1px solid var(--line);
  border-radius: 8px; padding: 9px 13px; cursor: pointer; }
button:hover { border-color: var(--dim); }
button:focus-visible, .row:focus-visible, input:focus-visible, summary:focus-visible { outline: 2px solid var(--lamp); outline-offset: 2px; }
h2 { font: 600 24px/1.2 var(--display); margin: 44px 0 4px; padding-bottom: 8px; border-bottom: 1px solid var(--line); }
h3 { font: 600 15px/1.3 var(--body); margin: 22px 0 6px; display: flex; gap: 10px; align-items: baseline; flex-wrap: wrap; }
h3 small { font: 400 13px var(--mono); color: var(--dim); }
ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; }
li { border-radius: 8px; }
li.on { background: var(--slate); box-shadow: inset 3px 0 0 var(--lamp); }
li.out .title { text-decoration: line-through; text-decoration-color: var(--mark); color: var(--dim); }
.line { display: grid; grid-template-columns: 1fr auto auto; gap: 12px; align-items: center; }
.row { display: grid; grid-template-columns: 26px 1fr auto auto; gap: 12px; align-items: center; min-width: 0;
  padding: 8px 10px; cursor: pointer; border-radius: 8px; background: none; border: 0; text-align: left; color: inherit; width: 100%; }
.row:hover { background: var(--slate); }
.glyph { color: var(--lamp); font-size: 13px; text-align: center; }
.title { font: 500 17px/1.3 var(--display); min-width: 0; overflow-wrap: anywhere; }
.id { font: 400 12.5px var(--mono); color: var(--dim); }
.len { font-variant-numeric: tabular-nums; color: var(--dim); font-size: 13px; }
.swap { padding: 6px 10px; font-size: 13px; color: var(--dim); }
li.out .swap { color: var(--night); background: var(--mark); border-color: var(--mark); font-weight: 600; }
details { margin: 0 10px 0 48px; }
summary { color: var(--dim); font-size: 13px; cursor: pointer; width: fit-content; padding: 0 0 6px; }
details p { margin: 0 0 12px; color: var(--dim); font-size: 13.5px; max-width: 68ch; }
#deck { position: fixed; left: 0; right: 0; bottom: 0; background: #0e141c; border-top: 1px solid var(--line); padding: 12px 20px 14px; }
#deck .in { max-width: 860px; margin: 0 auto; display: grid; grid-template-columns: auto 1fr; gap: 6px 16px; align-items: center; }
#deck .keys { display: flex; gap: 6px; grid-row: span 2; }
#deck .keys button { width: 42px; height: 42px; padding: 0; font-size: 15px; }
#deck .keys .play { background: var(--lamp); color: var(--night); border-color: var(--lamp); }
#now { display: flex; gap: 10px; align-items: baseline; min-width: 0; flex-wrap: wrap; }
#now b { font: 600 17px/1.2 var(--display); }
#now span { color: var(--dim); font-size: 13px; }
.seek { display: grid; grid-template-columns: 1fr auto; gap: 12px; align-items: center; }
input[type=range] { width: 100%; accent-color: var(--lamp); }
#time { font-variant-numeric: tabular-nums; color: var(--dim); font-size: 13px; }
#marks { color: var(--dim); font-size: 13.5px; }
#marks b { color: var(--mark); font-weight: 600; }
@media (max-width: 560px) {
  .row { grid-template-columns: 22px 1fr auto; } .row .id { display: none; }
  #deck .in { grid-template-columns: 1fr; } #deck .keys { grid-row: auto; }
  details { margin-left: 12px; }
}
@media (prefers-reduced-motion: no-preference) { li { transition: background .15s; } }
</style>
</head>
<body>
<main>
<header>
  <h1>Solvane soundtrack</h1>
  <p><!--COUNT--> pieces, <!--HOURS--> of music, grouped by where the game plays them. Click a piece to hear it. Mark the ones you do not want; the ids are what to tell Claude.</p>
  <div class="bar">
    <div class="seg" role="group" aria-label="Level">
      <button id="loud" aria-pressed="true">Full level, to judge</button>
      <button id="quiet" aria-pressed="false">As quiet as in the game</button>
    </div>
    <button id="copy">Copy my marks</button>
    <span id="marks"></span>
  </div>
</header>
<div id="lists"></div>
<p style="color:var(--dim);font-size:13px;margin-top:40px;max-width:65ch">The themes for Khaz-Dûrn, Kraghold, Nyx-Vael, Sylvaris and Vael-Root were scored locally. Other pieces use <!--MODEL--> through OpenRouter. The game plays Ogg Vorbis files; this page plays MP3 copies of them. In the game a piece is followed by silence, and a fight or a bard's music makes it step aside.</p>
</main>
<div id="deck"><div class="in">
  <div class="keys">
    <button id="prev" aria-label="Previous piece">&#9664;&#9664;</button>
    <button id="play" class="play" aria-label="Play or pause">&#9654;</button>
    <button id="next" aria-label="Next piece">&#9654;&#9654;</button>
  </div>
  <div id="now"><b>Nothing playing</b><span>Pieces play on through their list.</span></div>
  <div class="seek"><input id="seek" type="range" min="0" max="1000" value="0" aria-label="Position in the piece"><span id="time">0:00 / 0:00</span></div>
</div></div>
<audio id="audio" preload="none"></audio>
<script>
const TRACKS = /*TRACKS*/;
const GROUPS = /*GROUPS*/;
const VOLUMES = /*VOLUMES*/;
const $ = id => document.getElementById(id);
const audio = $("audio");
const order = [];           // ids in page order
const rows = {};            // id -> li
let current = null, quiet = false, seeking = false;
let out = new Set();
try { out = new Set(JSON.parse(localStorage.getItem("solvane-soundtrack-out") || "[]")); } catch (e) {}
const clock = s => Math.floor(s / 60) + ":" + String(Math.floor(s % 60)).padStart(2, "0");
const by = id => TRACKS.find(t => t.id === id);

function build() {
  const root = $("lists");
  for (const [group, lists] of GROUPS) {
    const h2 = document.createElement("h2"); h2.textContent = group; root.append(h2);
    for (const [list, where] of lists) {
      const mine = TRACKS.filter(t => t.list === list);
      if (!mine.length) continue;
      const h3 = document.createElement("h3");
      h3.innerHTML = `<span></span><small></small>`;
      h3.children[0].textContent = where;
      h3.children[1].textContent = `${list} · ${mine.length} pieces · ${clock(mine.reduce((a, t) => a + t.seconds, 0))}`;
      const ul = document.createElement("ul");
      for (const t of mine) {
        order.push(t.id);
        const li = document.createElement("li");
        li.innerHTML = `<div class="line"><button class="row"><span class="glyph">&#9654;</span><span class="title"></span><span class="id"></span><span class="len"></span></button><button class="swap" aria-pressed="false">Replace</button></div><details><summary>About the music</summary><p></p></details>`;
        li.querySelector(".title").textContent = t.title;
        li.querySelector(".id").textContent = t.id;
        li.querySelector(".len").textContent = clock(t.seconds);
        li.querySelector("details p").textContent = t.prompt;
        li.querySelector(".row").addEventListener("click", () => current === t.id ? toggle() : start(t.id));
        li.querySelector(".swap").addEventListener("click", () => { out.has(t.id) ? out.delete(t.id) : out.add(t.id); marks(); });
        rows[t.id] = li; ul.append(li);
      }
      root.append(h3, ul);
    }
  }
  marks();
}

function marks() {
  for (const id of order) {
    rows[id].classList.toggle("out", out.has(id));
    rows[id].querySelector(".swap").setAttribute("aria-pressed", out.has(id));
    rows[id].querySelector(".swap").textContent = out.has(id) ? "Marked" : "Replace";
  }
  try { localStorage.setItem("solvane-soundtrack-out", JSON.stringify([...out])); } catch (e) {}
  $("marks").innerHTML = out.size ? `<b>${out.size} marked</b> to replace` : "Nothing marked.";
}

function level() {
  const t = current && by(current);
  audio.volume = quiet ? (t && t.list.startsWith("combat") ? VOLUMES.combat : VOLUMES.calm) : 1;
  $("quiet").setAttribute("aria-pressed", quiet); $("loud").setAttribute("aria-pressed", !quiet);
}

function show() {
  for (const id of order) {
    const on = id === current;
    rows[id].classList.toggle("on", on);
    rows[id].querySelector(".glyph").innerHTML = on && !audio.paused ? "&#10074;&#10074;" : "&#9654;";
  }
  $("play").innerHTML = current && !audio.paused ? "&#10074;&#10074;" : "&#9654;";
  const t = current && by(current);
  if (t) { $("now").innerHTML = "<b></b><span></span>"; $("now").children[0].textContent = t.title; $("now").children[1].textContent = `${t.id} · ${t.list}`; }
}

function start(id) {
  current = id; audio.src = `m/${id}.mp3`; level();
  audio.play().catch(() => { $("now").children[1].textContent = "The browser would not play this piece."; });
  show();
}
function toggle() { if (!current) return start(order[0]); audio.paused ? audio.play().catch(() => {}) : audio.pause(); }
function step(by1) { const i = order.indexOf(current); start(order[(i + by1 + order.length) % order.length]); }

audio.addEventListener("play", show); audio.addEventListener("pause", show);
audio.addEventListener("ended", () => step(1));
audio.addEventListener("timeupdate", () => {
  const d = audio.duration || (current ? by(current).seconds : 0);
  if (!seeking) $("seek").value = d ? 1000 * audio.currentTime / d : 0;
  $("time").textContent = `${clock(audio.currentTime)} / ${clock(d || 0)}`;
});
$("seek").addEventListener("input", () => { seeking = true; });
$("seek").addEventListener("change", () => { const d = audio.duration; if (d) audio.currentTime = d * $("seek").value / 1000; seeking = false; });
$("play").addEventListener("click", toggle);
$("prev").addEventListener("click", () => step(-1));
$("next").addEventListener("click", () => step(1));
$("loud").addEventListener("click", () => { quiet = false; level(); });
$("quiet").addEventListener("click", () => { quiet = true; level(); });
$("copy").addEventListener("click", async () => {
  const text = out.size ? "Replace these pieces: " + order.filter(id => out.has(id)).join(", ") : "No pieces marked.";
  try { await navigator.clipboard.writeText(text); $("marks").textContent = "Copied: " + text; }
  catch (e) { $("marks").textContent = text; }
});
build(); level();
</script>
</body>
</html>
"""

if __name__ == "__main__":
    main()
