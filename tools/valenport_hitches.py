"""Summarize a local Engine f93a92c CSV and hitch.log. Print aggregates only."""
from __future__ import annotations

import argparse
import csv
import math
import re
from collections import defaultdict
from pathlib import Path
from statistics import median


def hitches(lines):
    # The log includes frames outside the CSV. Join by frame ID, never by row.
    events = {}
    event = None
    for line in lines:
        if line.startswith("HITCH "):
            frame = int(re.search(r"\bframe=(\d+)", line)[1])
            if frame in events:
                raise ValueError("duplicate hitch frame, check for multiple sessions")
            event = events[frame] = {}
        elif event is not None and line.startswith("  engine "):
            for name, value in re.findall(r"([\w.]+) (\d+\.\d+)", line):
                event[name] = float(value)
        elif event is not None and line.startswith("  main thread on CPU:"):
            event["cpu"] = [float(v) for v in re.findall(r"(\d+\.\d+)ms", line)]
    return events


def summarize(rows, events):
    groups = defaultdict(list)
    phases = ("update", "anim", "sync", "render", "between")
    last = -1
    parked = None
    for row in rows:
        frame = int(row["frame"])
        if frame <= last:
            raise ValueError("capture frame IDs must increase")
        ms = float(row["interval_ms"])
        times = [float(row[p + "_ms"]) for p in phases]
        if any(not math.isfinite(x) or x < 0 for x in [ms] + times):
            raise ValueError("invalid duration")
        count = int(row["parked"])
        consecutive = frame == last + 1
        changed = consecutive and count != parked and parked is not None
        last, parked = frame, count
        if ms < 25:
            groups["under"].append(times)
            continue
        groups["slow"].append(times)
        excess = ms - 25
        groups["all"].append(excess)
        if times[2] >= 5:
            groups["sync >=5 ms"].append(excess)
        if times[4] >= 5:
            groups["between >=5 ms"].append(excess)
        if changed:
            groups["parked count changed"].append(excess)
        if int(row["mesh_new"]) or int(row["mesh_rebuild"]):
            groups["new or rebuilt mesh"].append(excess)
        event = events.get(frame)
        if event is None:
            label = "previous only" if consecutive and frame - 1 in events else "neither"
            groups[label].append(excess)
        else:
            groups["same frame"].append(excess)
            if len(event.get("cpu", [])) == 4:
                groups["CPU gap"].append([max(0, t - c) for t, c in zip(times, event["cpu"])])
            if "sync.batches" in event:
                groups["full sync observed"].append(excess)
                if changed:
                    groups["full sync + parked change"].append(excess)
            for name, value in event.items():
                if name != "cpu" and value >= 5:
                    groups["step " + name].append((excess, value))
        if consecutive and "sync.batches" in events.get(frame - 1, {}):
            groups["after observed full sync"].append(excess)
            if (event or {}).get("tick.animations", 0) >= 5:
                groups["  with animations >=5 ms"].append(excess)

    if last < 0:
        raise ValueError("empty capture")
    yield f"Intervals {len(groups['under']) + len(groups['slow'])}, >=25 ms {len(groups['slow'])}"
    yield "Same-ID median ms (anim = all ticks, render spans acquire)"
    yield "group n " + " ".join(phases)
    for name in ("under", "slow", "CPU gap"):
        data = groups[name]
        if data:
            # CPU gap is elapsed less main-thread CPU for logged slow rows only.
            values = " ".join(f"{median(col):.2f}" for col in zip(*data))
            if name == "CPU gap":
                values += " n/a"
            yield f"{name} {len(data)} {values}"
    yield "Group | slow count | total ms above 25"
    for name in ("all", "same frame", "previous only", "neither", "parked count changed",
                 "new or rebuilt mesh", "sync >=5 ms", "between >=5 ms",
                 "full sync observed", "full sync + parked change",
                 "after observed full sync", "  with animations >=5 ms"):
        yield f"{name} | {len(groups[name])} | {sum(groups[name]):.1f}"
    yield "Overlapping same-ID steps >=5 ms | slow count | total ms above 25 | step median/max ms"
    steps = [(sum(e for e, v in data), name[5:], data)
             for name, data in groups.items() if name.startswith("step ")]
    for total, name, data in sorted(steps, reverse=True)[:15]:
        values = [v for e, v in data]
        yield f"{name} | {len(data)} | {total:.1f} | {median(values):.1f}/{max(values):.1f}"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", type=Path)
    parser.add_argument("log", type=Path)
    args = parser.parse_args()
    with args.log.open(encoding="utf-8-sig") as src:
        events = hitches(src)
    with args.capture.open(encoding="utf-8-sig", newline="") as src:
        print(*summarize(csv.DictReader(src), events), sep="\n")
