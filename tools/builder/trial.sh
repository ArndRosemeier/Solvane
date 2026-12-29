#!/bin/bash
# How fast does this machine build and check Engine and Solvane? A trial, once, in a container that
# is thrown away; nothing outside it changes. It needs no password or key: both repos are public.
#
#   docker run --rm --name solvane-trial --cpus 10 --cpu-shares 128 --memory 12g --memory-swap 12g \
#     --pids-limit 4096 -e JOBS=8 ubuntu:24.04 bash -c "apt-get update -qq && apt-get install -y -qq \
#     curl ca-certificates >/dev/null && curl -fsSL \
#     https://raw.githubusercontent.com/ArndRosemeier/Solvane/main/tools/builder/trial.sh | bash"
#
# It prints one line per step: what it was, how long it took, the most memory the container's
# programs held, and how it ended. ONLY=engine or ONLY=solvane does one of the two.
set -u
export DEBIAN_FRONTEND=noninteractive CARGO_BUILD_JOBS=${JOBS:-8} CARGO_TERM_COLOR=never
work=${WORK:-/work}; mkdir -p "$work"; cd "$work"

anon() { cat /sys/fs/cgroup/memory.stat /sys/fs/cgroup/memory/memory.stat 2>/dev/null | awk '$1 == "anon" || $1 == "total_rss" { print $2; exit }'; }
result() { printf '%-46s %5s s   %4s GB   %s\n' "$@" | tee -a "$work/result.txt"; }
step() { # step <what> <folder> <command...>
    local what=$1 dir=$2 start=$SECONDS top=0 now; shift 2
    (cd "$dir" && exec "$@") >"$work/log.txt" 2>&1 &
    local job=$!
    while kill -0 $job 2>/dev/null; do now=$(anon); [ "${now:-0}" -gt $top ] && top=$now; sleep 0.5; done
    wait $job; local code=$?
    result "$what" $((SECONDS - start)) "$(awk "BEGIN { printf \"%.1f\", $top / 1e9 }")" "$([ $code = 0 ] && echo ok || echo "FAILED ($code)")"
    [ $code = 0 ] || tail -n 25 "$work/log.txt"
    return $code
}

echo "trial: $(nproc) cores seen, $CARGO_BUILD_JOBS compilers at once, $(date -u +%FT%TZ)"
step "tools and Rust" "$work" bash -o pipefail -c 'apt-get update -qq && apt-get install -y -qq git python3 build-essential pkg-config libasound2-dev libudev-dev clang lld &&
    curl -fsSL https://static.rust-lang.org/rustup/rustup-init.sh | sh -s -- -y --profile minimal --default-toolchain 1.100.1 -c clippy -c rustfmt' || exit 1
export PATH="$HOME/.cargo/bin:$PATH"

if [ "${ONLY:-engine}" = engine ]; then
    step "Engine: download" "$work" git clone -q --filter=blob:none --single-branch https://github.com/ArndRosemeier/Engine &&
    step "Engine: compiles, from nothing" Engine python3 -B tools/check.py --compiles &&
    step "Engine: tests, from nothing" Engine env CARGO_PROFILE_DEV_DEBUG=0 python3 -B tools/test.py &&
    echo '// trial' >>Engine/engine/src/lib.rs &&
    step "Engine: compiles, after a small change" Engine python3 -B tools/check.py --compiles &&
    step "Engine: tests, after a small change" Engine env CARGO_PROFILE_DEV_DEBUG=0 python3 -B tools/test.py
    rm -rf Engine
fi
if [ "${ONLY:-solvane}" = solvane ]; then
    # Without the character files and the pictures of the scenes: 3 GB that no fast test reads.
    step "Solvane: download" "$work" bash -c 'git clone -q --filter=blob:none --single-branch --no-checkout https://github.com/ArndRosemeier/Solvane && cd Solvane &&
        git sparse-checkout set --no-cone "/*" "!/assets/metahuman/" "!/calibration/" "/calibration/*/Cargo.toml" "/calibration/*/src/" && git checkout -q main' &&
    step "Solvane: compiles, from nothing" Solvane python3 -B tools/check.py --compiles &&
    step "Solvane: tests, from nothing" Solvane python3 -B tools/fast_tests.py &&
    echo '// trial' >>Solvane/game/src/lib.rs &&
    step "Solvane: compiles, after a small change" Solvane python3 -B tools/check.py --compiles &&
    step "Solvane: tests, after a small change" Solvane python3 -B tools/fast_tests.py
fi
echo; echo "trial: done. The result:"; cat "$work/result.txt"
