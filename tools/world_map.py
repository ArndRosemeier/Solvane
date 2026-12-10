"""Draw a continent's macro map (data/world/<continent>/map.json) as a page with layers to switch.

    python tools/world_map.py veridia target/world_map/veridia.html [--life target/world_camps.json]

Layers: regions (with level bands), coast, ridges, rivers, lakes, roads with their bridges, places by
kind, the Suncoast patch, a 1 km grid and the labels. North is up (Engine's -z). The page needs no
network and no build; open it in a browser. Relief and the baked land come with W1, from the areas
crate.

With --life (the game's `world_camps` example writes it) the page also has the level field and the
mob groups the game plans (W4 and the population plan): sites, patrols with their rounds, packs,
and the habitat pockets they live in (copses, tors, gullies, ponds; a black ring marks a den).
"""
import html, json, math, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
continent, out = sys.argv[1], Path(sys.argv[2])
LIFE = json.loads(Path(sys.argv[sys.argv.index("--life") + 1]).read_text()) if "--life" in sys.argv else None
M = json.loads((ROOT / "data/world" / continent / "map.json").read_text())
x0, z0, x1, z1 = M["bounds"]
S = 0.1  # px per metre: 10 m a pixel
W, H = (x1 - x0) * S, (z1 - z0) * S


def p(pt):
    return f"{(pt[0] - x0) * S:.1f},{(pt[1] - z0) * S:.1f}"


def path(pts, closed=False):
    return "M" + " L".join(p(q) for q in pts) + (" Z" if closed else "")


def esc(s):
    return html.escape(str(s), quote=True)


layers = {}


def add(layer, svg):
    layers.setdefault(layer, []).append(svg)


add("sea", f'<rect width="{W:.0f}" height="{H:.0f}" fill="#7fb3bf"/>')
add("regions", f'<clipPath id="land"><path d="{path(M["coast"], True)}"/></clipPath>')
for r in M["regions"]:
    d = " ".join(path(ring, True) for ring in r["outline"])
    add("regions", f'<path d="{d}" fill="{r["colour"]}" stroke="#2a2418" stroke-opacity="0.35" stroke-width="1.2" '
                   f'clip-path="url(#land)"><title>{esc(r["name"])} · Lv {r["levels"][0]}–{r["levels"][1]} · '
                   f'base {r["base_m"]} m, relief {r["relief_m"]} m{" · cliffs" if r["cliffs"] else ""}</title></path>')
add("coast", f'<path d="{path(M["coast"], True)}" fill="none" stroke="#2c4a52" stroke-width="2"/>')
for rd in M["ridges"]:
    w = rd["half_width_m"] * S * 0.9
    add("ridges", f'<path clip-path="url(#land)" d="{path(rd["line"])}" fill="none" stroke="#3a2c1a" stroke-opacity="0.18" stroke-width="{w:.1f}" '
                  f'stroke-linecap="round" stroke-linejoin="round"><title>{esc(rd["id"])}: +{rd["height_m"]} m</title></path>')
    add("ridges", f'<path clip-path="url(#land)" d="{path(rd["line"])}" fill="none" stroke="#3a2c1a" stroke-width="1.2" stroke-dasharray="2 3"/>')
for l in M["lakes"]:
    add("lakes", f'<path d="{path(l["outline"], True)}" fill="#5f9fb0" stroke="#2c5c6a" stroke-width="1">'
                 f'<title>{esc(l["name"] or l["id"])} · {l["kind"]} · level {l["level_m"]} m</title></path>')
    if l.get("island"):
        c = l["island"]["at"]
        add("lakes", f'<circle cx="{p(c).split(",")[0]}" cy="{p(c).split(",")[1]}" r="{l["island"]["radius_m"] * S:.1f}" fill="#b9b27a"/>')
for rv in M["rivers"]:
    add("rivers", f'<path d="{path(rv["line"])}" fill="none" stroke="#3f8aa0" stroke-width="{max(1.2, rv["width_m"] * S * 1.6):.1f}" '
                  f'stroke-linecap="round" stroke-linejoin="round"><title>{esc(rv["name"])} · {rv["width_m"]} m wide</title></path>')
STYLE = {"causeway": ("#3b2a14", 3.2, "none"), "road": ("#3b2a14", 2.0, "6 3"), "track": ("#5a4426", 1.4, "3 3")}
for rd in M["roads"]:
    c, w, dash = STYLE[rd["class"]]
    add("roads", f'<path d="{path(rd["line"])}" fill="none" stroke="{c}" stroke-width="{w}" stroke-dasharray="{dash}" '
                 f'stroke-linecap="round" stroke-linejoin="round"><title>{esc(rd["name"])} ({rd["class"]})</title></path>')
    for x in rd.get("crossings", []):
        cx, cy = p(x["at"]).split(",")
        add("roads", f'<rect x="{float(cx) - 3.5:.1f}" y="{float(cy) - 3.5:.1f}" width="7" height="7" fill="#f1e6c8" stroke="#3b2a14" '
                     f'stroke-width="1.3" transform="rotate(45 {cx} {cy})"><title>{esc(x["name"] or x["kind"])} over the {x["river"]}</title></rect>')
KIND = {"settlement": ("#f3e3c0", "#2b1d0e"), "dungeon": ("#e8b0a0", "#5a0f0f"), "way_spire": ("#bcd4ff", "#1d3b6b"),
        "star_circle": ("#c8eec0", "#24502a"), "landmark": ("#ffffff", "#3b2a10"), "hand_area": ("#ffd98a", "#3b2a10"),
        "camp": ("#f0a070", "#5a2a10")}
for pl in M["places"]:
    cx, cy = (float(v) for v in p(pl["at"]).split(","))
    fill, stroke = KIND[pl["kind"]]
    fp = pl.get("footprint_m")
    if fp:
        add("footprints", f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{fp * S:.1f}" fill="{fill}" fill-opacity="0.25" stroke="{stroke}" '
                          f'stroke-opacity="0.5" stroke-dasharray="2 2"/>')
        w = pl.get("wall")
        if w:
            col, sw = ("#6b6b6b", 2.4) if w["kind"] == "stone" else ("#7a5230", 1.6)
            add("footprints", f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{fp * S:.1f}" fill="none" stroke="{col}" stroke-width="{sw}">'
                              f'<title>{esc(pl["name"])}: {w["kind"]} wall</title></circle>')
        for q in pl.get("districts", []):
            # A wedge from `from` x footprint to the footprint, round a compass bearing.
            a0, a1 = (math.radians(q["bearing_deg"] + d) for d in (-q["spread_deg"], q["spread_deg"]))
            r0, r1 = q["from"] * fp * S, fp * S
            pt = lambda r, a: f'{cx + r * math.sin(a):.1f},{cy - r * math.cos(a):.1f}'
            add("footprints", f'<path d="M{pt(r0, a0)} L{pt(r1, a0)} A{r1:.1f},{r1:.1f} 0 0 1 {pt(r1, a1)} L{pt(r0, a1)} '
                              f'A{r0:.1f},{r0:.1f} 0 0 0 {pt(r0, a0)} Z" fill="#9a6fc0" fill-opacity="0.45" stroke="#5a3a80" '
                              f'stroke-width="0.8"><title>{esc(pl["name"])}: {q["culture"]} quarter</title></path>')
        h = pl.get("harbour")
        if h:
            hx, hy = (float(v) for v in p(h["at"]).split(","))
            ex, ey = hx + h["out"][0] * 22, hy + h["out"][1] * 22
            add("footprints", f'<line x1="{hx:.1f}" y1="{hy:.1f}" x2="{ex:.1f}" y2="{ey:.1f}" stroke="#1d3b6b" stroke-width="2.2" '
                              f'marker-end="url(#arrow)"><title>{esc(pl["name"])}: harbour</title></line>')
    tip = f'{esc(pl["name"])} · {pl["kind"]}{" · " + pl["size"] if pl.get("size") else ""} · ground {pl["ground"]}'
    if pl["kind"] == "settlement":
        r = {"capital": 9, "town": 7.5}.get(pl.get("size"), 5)
        shape = (f'<rect x="{cx - r:.1f}" y="{cy - r:.1f}" width="{2 * r}" height="{2 * r}" fill="{fill}" stroke="{stroke}" '
                 f'stroke-width="2" transform="rotate(45 {cx:.1f} {cy:.1f})"><title>{tip}</title></rect>')
    elif pl["kind"] == "dungeon":
        shape = (f'<path d="M{cx - 7:.1f},{cy + 5:.1f} L{cx:.1f},{cy - 7:.1f} L{cx + 7:.1f},{cy + 5:.1f} Z" fill="{fill}" '
                 f'stroke="{stroke}" stroke-width="2"><title>{tip}</title></path>')
    else:
        shape = f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="4.5" fill="{fill}" stroke="{stroke}" stroke-width="1.6"><title>{tip}</title></circle>'
    add("places", shape)
    big = pl["kind"] == "settlement" and pl.get("size") in ("capital", "town")
    add("labels", f'<text x="{cx + 8:.1f}" y="{cy + 4:.1f}" font-size="{15 if big else 10.5}" font-weight="{"bold" if big else "normal"}" '
                  f'class="lbl">{esc(pl["name"])}</text>')
for r in M["regions"]:
    cx, cz = r["label_at"]
    add("labels", f'<text x="{(cx - x0) * S:.1f}" y="{(cz - z0) * S:.1f}" text-anchor="middle" font-size="12.5" font-style="italic" '
                  f'letter-spacing="1.4" class="lbl reg">{esc(r["name"].upper())}</text>')
    add("levels", f'<text x="{(cx - x0) * S:.1f}" y="{(cz - z0) * S + 15:.1f}" text-anchor="middle" font-size="11" class="lbl">'
                  f'Lv {r["levels"][0]}–{r["levels"][1]}{" · alpha" if r["alpha"] else ""}</text>')
for l in M["lakes"]:
    if l["name"] and l.get("area_ha", 9) >= 2:
        xs = [q[0] for q in l["outline"]]; zs = [q[1] for q in l["outline"]]
        add("labels", f'<text x="{((min(xs) + max(xs)) / 2 - x0) * S:.1f}" y="{(max(zs) - z0) * S + 12:.1f}" text-anchor="middle" '
                      f'font-size="10" font-style="italic" fill="#0e3a5a" class="lbl water">{esc(l["name"])}</text>')
for mp in M["maps"]:
    a = p([mp["at"][0] - 500, mp["at"][1] - 500])
    ax, az = (float(v) for v in a.split(","))
    add("patch", f'<rect x="{ax:.1f}" y="{az:.1f}" width="{1000 * S:.0f}" height="{1000 * S:.0f}" fill="none" stroke="#d6339f" '
                 f'stroke-width="1.6" stroke-dasharray="4 3"><title>{esc(mp["id"])}: authored map, its own file</title></rect>')
grid = []
for gx in range(int(x0 // 1000) * 1000, int(x1) + 1, 1000):
    grid.append(f'<line x1="{(gx - x0) * S:.1f}" y1="0" x2="{(gx - x0) * S:.1f}" y2="{H:.0f}"/>')
    grid.append(f'<text x="{(gx - x0) * S + 3:.1f}" y="12" font-size="9">x {gx}</text>')
for gz in range(int(z0 // 1000) * 1000, int(z1) + 1, 1000):
    grid.append(f'<line x1="0" y1="{(gz - z0) * S:.1f}" x2="{W:.0f}" y2="{(gz - z0) * S:.1f}"/>')
    grid.append(f'<text x="3" y="{(gz - z0) * S - 3:.1f}" font-size="9">z {gz}</text>')
add("grid", '<g stroke="#000" stroke-opacity="0.15" fill="#000" fill-opacity="0.45">' + "".join(grid) + "</g>")

if LIFE:
    lv = LIFE["levels"]
    step, (ox, oz) = lv["step_m"], lv["origin"]
    for j, row in enumerate(lv["rows"]):
        for i, v in enumerate(row):
            if v < 0:
                continue
            t = max(0.0, min(1.0, (v - 1) / 59))
            hue = 120 - 120 * min(1.0, t * 4)  # green at level 1 .. red at 16 and above
            add("life_levels", f'<rect x="{(ox + (i - 0.5) * step - x0) * S:.1f}" y="{(oz + (j - 0.5) * step - z0) * S:.1f}" '
                               f'width="{step * S:.1f}" height="{step * S:.1f}" fill="hsl({hue:.0f},70%,48%)" fill-opacity="0.38">'
                               f'<title>level {v}</title></rect>')
    POCKET_COLOURS = {"copse": "#2e7d32", "thicket": "#558b2f", "hedge_island": "#7cb342", "glade": "#9ccc65",
                      "fallen_giant": "#6d4c41", "tor": "#757575", "outcrop": "#9e9e9e", "boulder_field": "#bdbdbd",
                      "gully": "#a1572c", "dry_wash": "#d7a86e", "pond": "#1e88e5", "spring": "#4fc3f7",
                      "waterhole": "#0d47a1", "wall_stub": "#f5f0e1", "barrow": "#8d6e63", "cairn": "#ffcc80",
                      "acacia_island": "#c0ca33"}
    for pk in LIFE.get("pockets", []):
        px, py = ((pk["at"][0] - x0) * S, (pk["at"][1] - z0) * S)
        r = max(1.6, pk["r"] * S)
        add("pockets", f'<circle cx="{px:.1f}" cy="{py:.1f}" r="{r:.1f}" fill="{POCKET_COLOURS.get(pk["kind"], "#000")}" '
                       f'fill-opacity="0.85" stroke="{"#000" if pk.get("den") else "none"}" stroke-width="0.6">'
                       f'<title>{esc(pk["kind"])} ({esc(pk["id"])}){" · den" if pk.get("den") else ""}</title></circle>')
    for c in LIFE["camps"]:
        cx, cy = ((c["at"][0] - x0) * S, (c["at"][1] - z0) * S)
        tip = f'{esc(c["name"])} ({esc(c["id"])}) · {c["kind"]} · ' + esc(", ".join(c["mobs"]))
        if c.get("route"):
            add("camps", f'<path d="{path(c["route"])}" fill="none" stroke="#7a1010" stroke-width="1.4" stroke-dasharray="3 2"/>')
        colour = {"site": "#b3261e", "patrol": "#e0702a", "pack": "#6a3d9a"}[c["kind"]]
        add("camps", f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="5" fill="{colour}" stroke="#fff" stroke-width="1.4"><title>{tip}</title></circle>')
        lvls = [int(m.rsplit(" ", 1)[1]) for m in c["mobs"]]
        add("camps", f'<text x="{cx + 7:.1f}" y="{cy + 3.5:.1f}" font-size="9" class="lbl">{min(lvls)}–{max(lvls)}</text>'
                     if min(lvls) != max(lvls) else f'<text x="{cx + 7:.1f}" y="{cy + 3.5:.1f}" font-size="9" class="lbl">{lvls[0]}</text>')

    for cl in LIFE.get("clashes", []):
        cx, cy = ((cl["at"][0] - x0) * S, (cl["at"][1] - z0) * S)
        add("clashes", f'<g stroke="#000" stroke-width="2.2"><line x1="{cx - 5:.1f}" y1="{cy - 5:.1f}" x2="{cx + 5:.1f}" y2="{cy + 5:.1f}"/>'
                       f'<line x1="{cx - 5:.1f}" y1="{cy + 5:.1f}" x2="{cx + 5:.1f}" y2="{cy - 5:.1f}"/>'
                       f'<title>clash: {esc(" vs ".join(cl["camps"]))}</title></g>')

ORDER = ["sea", "regions", "coast", "ridges", "lakes", "rivers", "footprints", "roads", "patch", "life_levels", "places", "pockets", "camps", "clashes", "grid", "levels", "labels"]
NAMES = {"regions": "Regions", "coast": "Coast", "ridges": "Ridges", "lakes": "Lakes", "rivers": "Rivers",
         "footprints": "Footprints, walls, quarters, harbours", "roads": "Roads and bridges", "patch": "Suncoast patch", "places": "Places",
         "grid": "1 km grid", "levels": "Level bands", "labels": "Names"}
if LIFE:
    NAMES.update({"life_levels": "Level field", "camps": f'Mob groups ({len(LIFE["camps"])})',
                  "pockets": f'Habitat pockets ({len(LIFE.get("pockets", []))})',
                  "clashes": f'Clashes of enemy patrols ({len(LIFE.get("clashes", []))})'})
OFF = {"footprints", "grid"}
svg = [f'<svg id="map" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W:.0f} {H:.0f}" font-family="Georgia, serif">',
       '<defs><marker id="arrow" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="5" markerHeight="5" orient="auto">'
       '<path d="M0,0 L10,5 L0,10 Z" fill="#1d3b6b"/></marker></defs>']
for k in ORDER:
    hidden = ' style="display:none"' if k in OFF else ""
    svg.append(f'<g data-layer="{k}"{hidden}>' + "".join(layers.get(k, [])) + "</g>")
svg.append("</svg>")
land = sum(r["area_km2"] for r in M["regions"]) if all("area_km2" in r for r in M["regions"]) else None
toggles = "".join(f'<label><input type="checkbox" data-for="{k}"{"" if k in OFF else " checked"}> {v}</label>'
                  for k, v in NAMES.items())
counts = (f'{len(M["regions"])} regions · {len(M["rivers"])} rivers · {len(M["lakes"])} lakes · {len(M["roads"])} roads · '
          f'{sum(len(r.get("crossings", [])) for r in M["roads"])} crossings · {len(M["places"])} places'
          + (f" · {land:.1f} km² of land" if land else ""))
page = f"""<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>{esc(M["id"].title())} map file</title>
<style>
:root{{color-scheme:light dark}}
body{{margin:0;font:15px/1.5 system-ui,sans-serif;background:light-dark(#efe9da,#1c2224);color:light-dark(#1d1a14,#ece4d2)}}
.bar{{display:flex;flex-wrap:wrap;gap:6px 14px;padding:10px 14px;align-items:center}}
.bar label{{white-space:nowrap;cursor:pointer;min-height:32px;display:inline-flex;align-items:center;gap:5px}}
.bar input{{width:18px;height:18px}}
.meta{{padding:0 14px 8px;font-size:13px;opacity:.8}}
#wrap{{overflow:auto;padding:0 14px 14px}}
svg{{width:100%;height:auto;min-width:640px;display:block;border-radius:6px}}
.lbl{{fill:#1a1208;stroke:#f6ecd6;stroke-width:2.6;paint-order:stroke}}
.lbl.water{{fill:#0e3a5a;stroke:#e8f2f4}}
.lbl.reg{{opacity:.8}}
</style></head><body>
<div class="bar">{toggles}</div>
<div class="meta">data/world/{esc(continent)}/map.json · {counts} · north up, x east, z south, metres · hover anything for its data</div>
<div id="wrap">{"".join(svg)}</div>
<script>
document.querySelectorAll('input[data-for]').forEach(cb => cb.addEventListener('change', () => {{
  document.querySelector('g[data-layer="' + cb.dataset.for + '"]').style.display = cb.checked ? '' : 'none';
}}));
</script>
</body></html>
"""
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text(page)
print(out, f"{len(page) // 1024} KB")
