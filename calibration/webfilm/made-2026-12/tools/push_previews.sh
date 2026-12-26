#!/bin/bash
# push_previews.sh "<subject>" <clip>[:from[:to]]...: make previews and push them to this session's own branch.
set -e
export MSYS_NO_PATHCONV=1
subject="$1"; shift; to=calibration/webfilm/incoming/preview
cd /c/Projekte/Solvane-webpics
[ "$(git symbolic-ref --short HEAD)" = claude/project-thread-vwzfpd ]
python C:/Projekte/_runs/webfilm/previews.py $to "$@" | tee /tmp/previews.txt
! grep -q FAILED /tmp/previews.txt
git add -f $to
others=$(git diff --cached --name-only | grep -v "^calibration/webfilm/incoming/" || true)
[ -z "$others" ] || { echo "unexpected files staged: $others"; exit 1; }
git commit -q -m "$subject" -m "Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
git push origin claude/project-thread-vwzfpd 2>&1 | tail -1
git show --stat --format='%h %s' HEAD | tail -1
