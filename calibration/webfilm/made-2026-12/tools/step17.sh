#!/bin/bash
# step.sh <script.json> <name> <limit minutes> [--six]: film a script and encode its scenes beside it.
# Every run is a round of its own: two minutes' pause after the last one, then wait while Hero World runs or holds a lock.
cd /c/Projekte/_runs/webfilm || exit 1
busy() { tasklist 2>/dev/null | grep -qi "heroworld" || find .. -maxdepth 1 -name "*.lock" ! -name "webfilm-test.lock" -mmin -60 | grep -q .; }
if [ -e last-round ]; then while [ $(( $(date +%s) - $(stat -c %Y last-round) )) -lt 120 ]; do sleep 3; done; fi
for i in $(seq 1 360); do
  if busy; then [ $((i % 30)) = 1 ] && echo "Hero World is running or holds a lock, waiting"; sleep 10; continue; fi
  free=$(pwsh -NoProfile -Command '[int]((Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB)' | tr -d '\r')
  if [ "$free" -ge 17 ]; then ok=$((ok+1)); [ $ok -ge 2 ] && break; sleep 15; continue; fi; ok=0
  [ $((i % 6)) = 1 ] && echo "only $free GB of memory to commit, waiting"; sleep 10
done
{ [ "${free:-0}" -ge 17 ] && ! busy; } || { echo "too little memory or Hero World still busy after an hour: not started"; exit 5; }
[ -e "out/$2" ] && mkdir -p out/old/runs && mv "out/$2" "out/old/runs/$2-$(date +%H%M%S)"
# clips.py keeps a film that is there already: an earlier take goes aside, or the new pictures would be lost.
for n in $(python -c "import json,sys; print(*[s['name'] for s in json.load(open(sys.argv[1]))['scenes']])" "$1" | tr -d '\r'); do
  for f in "out/clips/$n.mp4" "out/clips/$n.jpg"; do [ -e "$f" ] && { d="out/old/takes-$(date +%H%M)"; mkdir -p "$d"; mv "$f" "$d/"; }; done
done
pwsh -NoProfile -File film.ps1 -Script "$1" -Out "C:\\Projekte\\_runs\\webfilm\\out\\$2" -LimitMin "$3" > "out/$2.run.txt" 2>&1 &
film=$!
until [ -e "out/$2/stdout.txt" ] || ! kill -0 $film 2>/dev/null; do sleep 1; done
[ -e "out/$2/stdout.txt" ] && python clips.py "out/$2" out/clips --watch --delete-frames $4
wait $film; code=$?; touch last-round
echo "=== game"; cat "out/$2.run.txt" | cut -c1-250
grep -h "never came" "out/$2/stdout.txt"
exit $code
