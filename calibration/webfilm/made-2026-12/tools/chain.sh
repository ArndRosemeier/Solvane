#!/bin/bash
# chain.sh <json>:<name>:<limit min>…  film the scripts one after the other; waits for my own build or run to end first.
# "touch stop-queue" stops before the next one.
cd /c/Projekte/_runs/webfilm; rm -f stop-queue
for i in $(seq 1 240); do [ -e ../webfilm-test.lock ] || break; sleep 5; done
grep -q . ../webfilm-test.lock 2>/dev/null && { echo "FAILED: my own lock is still there"; exit 5; }
bad=0
for a in "$@"; do IFS=: read -r j n l <<<"$a"
  [ -e stop-queue ] && { echo "##### stopped before $n"; exit 0; }
  echo "##### $n"; bash step17.sh "$j" "$n" "${l:-15}"; c=$?; echo "##### exit $c $n"; [ $c = 0 ] || bad=$((bad+1))
done
echo "##### all done, $bad failed"
