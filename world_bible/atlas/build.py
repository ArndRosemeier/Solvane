"""Assemble the field atlas from the three final journeys. No network or third-party packages."""
import argparse
import base64
import html
import json
import os
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
FONT = ROOT / "website/fonts"
escape = html.escape


def read(path):
    return path.read_text(encoding="utf-8").strip()


def asset(path, linked):
    if linked:
        return Path(os.path.relpath(path, HERE)).as_posix()
    mime = {".ttf": "font/ttf", ".webp": "image/webp", ".jpg": "image/jpeg"}[path.suffix]
    return "data:" + mime + ";base64," + base64.b64encode(path.read_bytes()).decode()


def inline(text):
    text = escape(text)
    text = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", text)
    return re.sub(r"\*([^*]+)\*", r"<em>\1</em>", text)


def prose(section):
    """Render the subset used in the bible. Keep lists and route tables accessible."""
    content = []
    for block in section.strip().split("\n\n"):
        block = block.strip()
        if not block:
            continue
        lines = block.splitlines()
        if block.startswith("|"):
            cells = [[inline(s.strip()) for s in line.strip("|").split("|")] for line in lines]
            assert len(cells) >= 3 and all(len(row) == len(cells[0]) for row in cells)
            rows = "".join("<tr><td>" + "</td><td>".join(row) + "</td></tr>" for row in cells[2:])
            content.append('<div class="table"><table><thead><tr><th>' +
                           "</th><th>".join(cells[0]) + "</th></tr></thead><tbody>" +
                           rows + "</tbody></table></div>")
        elif re.match(r"^(?:- |\d+\. )", block):
            tag = "ul" if block.startswith("-") else "ol"
            items = re.split(r"(?m)^(?:- |\d+\. )", block)[1:]
            content.append(f"<{tag}>" + "".join(f"<li>{inline(i.strip())}</li>" for i in items)
                           + f"</{tag}>")
        elif block.startswith("###"):
            level = 4 if block.startswith("####") else 3
            content.append(f"<h{level}>" + inline(block.lstrip("# ")) + f"</h{level}>")
        else:
            content.append("<p>" + inline(block) + "</p>")
    return "\n".join(content)


def chapters(linked):
    journeys = json.loads(read(HERE / "journeys.json"))
    assert [j["id"] for j in journeys] == ["east", "south", "north"]
    for book in journeys:
        md = read(ROOT / "world_bible/concepts/final" / (book["file"] + ".md"))
        # The final paragraph is an implementation bibliography. Omit it from the reader.
        text, references = md.rsplit("\n\n", 1)
        assert references.startswith("*") and "](" in references and "](" not in text
        sections = text.split("\n## ")[1:]
        topics = []
        for raw, summary in zip(sections, book["topics"], strict=True):
            title, body = raw.split("\n", 1)
            assert all(len(s.split(" · ")) == 2 for s in summary[1:])
            topics.append(dict(title=title, lead=summary[0], origins=summary[1:], body=prose(body)))
        book["topics"] = topics
        book["art"] = asset(ROOT / book["art"], linked)
        book["inset"] = asset(HERE / (book["inset"] + ".webp"), linked)
        assert 0 < book["after"] < len(topics)
        for person in book["people"]:
            person[0] = asset(ROOT / "game/ui/img/portraits/people" / (person[0] + ".webp"), linked)
    return journeys


def charts():
    """Only take geography and planned crossings from the game. North is negative Z."""
    world = json.loads(read(ROOT / "data/world.json"))
    land = json.loads(read(ROOT / "data/world/veridia/map.json"))
    regions = [{k: r[k] for k in ("name", "id", "levels", "outline", "label_at", "colour")}
               for r in land["regions"]]
    for r in regions:
        r["places"] = [{k: p[k] for k in ("name", "at", "kind")}
                       for p in land["places"] if p["region"] == r["id"]
                       and p["kind"] in ("settlement", "dungeon")]
    return dict(routes=world["travel"]["galleon"]["routes"], regions=regions,
                coast=land["coast"], bounds=land["bounds"],
                roads=[r["line"] for r in land["roads"]],
                rivers=[r["line"] for r in land["rivers"]],
                lakes=[r["outline"] for r in land["lakes"]])


def script_data(data):
    return json.dumps(data, ensure_ascii=False, separators=(",", ":")).replace("<", r"\u003c")


def build(linked=False):
    template = read(HERE / "atlas.html.in")
    for marker, file in [("DISPLAY", "Cinzel-Medium"), ("PROSE", "IMFellEnglish-Regular"),
                         ("SANS", "AlegreyaSans-Regular")]:
        template = template.replace("@@" + marker + "@@", asset(FONT / (file + ".ttf"), linked))
    licenses = "\n\n".join(escape(read(path)) for path in sorted(FONT.glob("OFL-*.txt")))
    template = template.replace("@@LICENSES@@", licenses)
    template = template.replace("@@COVER@@", asset(HERE / "cover.webp", linked))
    template = template.replace("@@WORLD@@", asset(HERE / "solvane.webp", linked))
    template = template.replace("@@CHARTS@@", script_data(charts()))
    return template.replace("@@JOURNEYS@@", script_data(chapters(linked)))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", nargs="?", type=Path, help="Standalone HTML destination")
    parser.add_argument("--linked", action="store_true", help="Refresh the repository edition")
    args = parser.parse_args()
    if args.linked == bool(args.output):
        parser.error("Choose --linked or a standalone output file.")
    index = HERE / "index.html"
    dest = index if args.linked else args.output.resolve()
    if dest.suffix.lower() != ".html" or (dest == index and not args.linked):
        parser.error("Choose a separate .html file for the standalone edition.")
    dest.write_text(build(args.linked), encoding="utf-8", newline="\n")
