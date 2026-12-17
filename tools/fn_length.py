#!/usr/bin/env python3
"""How long the game's functions are, and the guard that keeps new ones short.

A function of thousands of lines is a merge hotspot when several agents work in the repo, and
it cannot be tested in parts. So a function longer than LIMIT lines fails the check (tools/check.py), unless it is in
the baseline (tools/fn_length_baseline.json): the long functions that were there when the
guard came in (2026-12-16). Those may shrink but never grow, and once one is under the limit
it leaves the baseline for good. Split a long function into named phases rather than raise a
number.

    python tools/fn_length.py              # part of tools/check.py (no build, well under a second)
    python tools/fn_length.py --top 30     # the 30 longest functions
    python tools/fn_length.py --update     # after shrinking a baselined function: lower its entry

A function's length is the lines from its `fn` line to its closing brace, comments and blank
lines included (what a reader scrolls through). A function nested in another counts in both.
Names are `<file>::<impl or mod>::<fn>`; a repeated name in one file gets `#2`, `#3`.
"""

import argparse
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BASELINE = os.path.join(ROOT, "tools", "fn_length_baseline.json")
# The crates the guard covers: all of the game's own code.
SOURCES = ["game/src", "rules/src", "sim/src", "coop/src", "areas/src", "song/src"]
LIMIT = 150

IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")


TOKENS = re.compile(
    r"//[^\n]*"  # line comment
    r"|/\*(?:[^*]|\*(?!/))*\*/"  # block comment (nesting is not used in this repo)
    r"|(?<![A-Za-z0-9_])b?r(#*)\"(?:.|\n)*?\"\1"  # raw string
    r"|(?<![A-Za-z0-9_])b?\"(?:[^\"\\]|\\.|\\\n)*\""  # string, byte string
    r"|'(?:\\(?:u\{[0-9A-Fa-f]+\}|x[0-9A-Fa-f]{2}|.)|[^\\'\n])'",  # char literal ('a', '\n', '{')
    re.S,
)


def strip(src: str) -> str:
    """The source with comments, strings and char literals blanked (newlines kept), so braces
    and keywords can be found by plain scanning. Lifetimes ('a) are left as they are."""
    return TOKENS.sub(lambda m: blank(m.group(0)), src)


def ident_before(src: str, i: int) -> bool:
    return i > 0 and (src[i - 1].isalnum() or src[i - 1] == "_")


def blank(s: str) -> str:
    return "".join("\n" if ch == "\n" else " " for ch in s)


def functions(path: str):
    """(qualified name, first line, length) of every function with a body in one file."""
    src = open(path, encoding="utf-8").read()
    code = strip(src)
    line_of = []
    line = 1
    for ch in code:
        line_of.append(line)
        if ch == "\n":
            line += 1
    # A stack of open braces; each is (name of the scope it opens or None, start index).
    stack = []
    pending = None  # (kind, name, start) of an fn/impl/mod/trait header awaiting its `{`
    found = []
    i, n = 0, len(code)
    while i < n:
        c = code[i]
        if c.isalpha() or c == "_":
            m = IDENT.match(code, i)
            word = m.group(0)
            if word == "fn" and not ident_before(code, i):
                name = IDENT.match(code, skip_ws(code, m.end()))
                if name:
                    pending = ("fn", name.group(0), i)
            elif word in ("impl", "mod", "trait") and not ident_before(code, i) and pending is None:
                pending = (word, header_name(code, m.end(), word), i)
            i = m.end()
            continue
        if c == ";" and pending is not None and depth_parens(code, pending[2], i) == 0:
            pending = None  # a declaration without a body (trait method, `mod x;`)
        elif c == "{":
            if pending is not None and depth_parens(code, pending[2], i) == 0:
                stack.append(pending)
                pending = None
            else:
                stack.append(None)
        elif c == "}":
            if stack:
                top = stack.pop()
                if top is not None and top[0] == "fn":
                    scope = [s[1] for s in stack if s is not None]
                    first, last = line_of[top[2]], line_of[i]
                    found.append(("::".join(scope + [top[1]]), first, last - first + 1))
        i += 1
    return found


def skip_ws(code: str, i: int) -> int:
    while i < len(code) and code[i].isspace():
        i += 1
    return i


def header_name(code: str, i: int, word: str) -> str:
    """The name an impl, mod or trait block goes by: `impl<T> Foo for Bar<T>` is Bar."""
    end = code.find("{", i)
    head = code[i:end if end >= 0 else i + 200]
    head = head.split(" where ")[0]
    if word == "impl" and " for " in head:
        head = head.split(" for ", 1)[1]
    head = re.sub(r"^\s*<[^{]*?>\s*(?=[A-Za-z_&(])", "", head) if word == "impl" else head
    m = IDENT.search(head)
    return m.group(0) if m else word


def depth_parens(code: str, start: int, end: int) -> int:
    """How many ( and [ are open between start and end: a `{` inside the parameter list (a
    closure default, a struct pattern) does not open the body."""
    d = 0
    for ch in code[start:end]:
        if ch in "([":
            d += 1
        elif ch in ")]":
            d -= 1
    return d


def measure() -> dict:
    out = {}
    for base in SOURCES:
        for dirpath, _, files in os.walk(os.path.join(ROOT, base)):
            for f in sorted(files):
                if not f.endswith(".rs"):
                    continue
                path = os.path.join(dirpath, f)
                rel = os.path.relpath(path, ROOT).replace(os.sep, "/")
                seen = {}
                for name, first, length in functions(path):
                    key = f"{rel}::{name}"
                    seen[key] = seen.get(key, 0) + 1
                    if seen[key] > 1:
                        key += f"#{seen[key]}"
                    out[key] = (first, length)
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--top", type=int, help="list the N longest functions")
    ap.add_argument("--update", action="store_true", help="lower baseline entries to today's lengths")
    ap.add_argument("--init", action="store_true", help="write a new baseline of every long function")
    args = ap.parse_args()
    found = measure()

    if args.top:
        for key, (first, length) in sorted(found.items(), key=lambda kv: -kv[1][1])[: args.top]:
            print(f"{length:6}  {key.rsplit('::', 1)[0].split('::')[0]}:{first}  {key.split('::', 1)[1]}")
        return 0

    baseline = {} if args.init else json.load(open(BASELINE, encoding="utf-8"))["functions"]
    if args.init or args.update:
        new = {}
        for key, (_, length) in found.items():
            if length > LIMIT and (args.init or key in baseline):
                new[key] = min(length, baseline.get(key, length))
        doc = {
            "note": "Functions longer than tools/fn_length.py's LIMIT that were there before the guard "
            "(2026-12-16). Each may shrink, never grow; split, don't add.",
            "functions": dict(sorted(new.items())),
        }
        with open(BASELINE, "w", encoding="utf-8", newline="\n") as f:
            json.dump(doc, f, indent=1)
            f.write("\n")
        print(f"{len(new)} functions in the baseline")
        return 0

    problems = []
    for key, (first, length) in sorted(found.items()):
        if length <= LIMIT:
            continue
        where = f"{key.split('::')[0]}:{first} {key.split('::', 1)[1]}"
        allowed = baseline.get(key)
        if allowed is None:
            problems.append(f"{where} is {length} lines (limit {LIMIT}): split it into named steps")
        elif length > allowed:
            problems.append(f"{where} grew to {length} lines (baseline {allowed}): split what you added into its own function")
    stale = [k for k in baseline if k not in found or found[k][1] < baseline[k]]
    for p in problems:
        print(f"error: {p}")
    if stale:
        print(f"note: {len(stale)} baseline entries shrank or went away; run `python tools/fn_length.py --update` to lock that in")
    if problems:
        print(f"\n{len(problems)} function(s) over the limit. See the top of tools/fn_length.py.")
        return 1
    print(f"function lengths ok ({len(found)} functions, {len(baseline)} baselined over {LIMIT} lines)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
