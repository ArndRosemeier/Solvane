#!/bin/bash
# Solvane Alpha for macOS (experimental): installs the game from the latest
# GitHub release, keeps it up to date and starts it. The Mac twin of
# Launcher.cs and Install.cs; it uses only what macOS ships (curl, shasum,
# unzip, osascript). Apple silicon only.
set -u
RELEASES="https://github.com/ArndRosemeier/Solvane/releases/"
MANIFEST="solvane-manifest-macos.txt"
PLAYER="$HOME/Library/Application Support/SolvaneAlpha/Player"
GAME="solvane"

alert() {
    osascript -e 'on run argv' -e 'display alert "Solvane Alpha" message (item 1 of argv) as critical' \
        -e 'end run' "$1" >/dev/null 2>&1
}
note() {
    osascript -e 'on run argv' -e 'display notification (item 1 of argv) with title "Solvane Alpha"' \
        -e 'end run' "$1" >/dev/null 2>&1 || true
}
ask() {
    osascript -e 'on run argv' \
        -e 'display dialog (item 1 of argv) buttons {"Quit", "Play"} default button "Play" with title "Solvane Alpha"' \
        -e 'end run' "$1" 2>/dev/null | grep -q "Play"
}
fail() {
    alert "$1

Open Play Solvane again to retry."
    exit 1
}
fetch() { # fetch <path under the releases URL> <file> <timeout seconds>
    curl -fsSL --proto '=https' --retry 3 --max-time "$3" -A "SolvaneLauncher/1" -o "$2" "$RELEASES$1"
}
sha() { shasum -a 256 "$1" | cut -d' ' -f1; }
valid_id() { [[ "$1" =~ ^[a-f0-9]{64}$ ]]; }

current() { # the installed build's folder, if it is whole
    local id
    [ -f "$PLAYER/current" ] || return 1
    id=$(cat "$PLAYER/current")
    valid_id "$id" || return 1
    [ -x "$PLAYER/$id/$GAME" ] || return 1
    echo "$PLAYER/$id"
}

retire_all_but() { # old builds and unpacking leftovers go
    local keep="$1" entry
    for entry in "$PLAYER"/*; do
        local name="${entry##*/}"
        if [[ "$name" =~ ^[a-f0-9]{64}(\.unpacking)?$ ]] && [ "$entry" != "$keep" ]; then
            rm -rf "$entry"
        fi
    done
}

update() { # prints the folder of the build to play
    local list="$PLAYER/manifest.download" lines header tag id dir cache line
    rm -f "$list"
    fetch "latest/download/$MANIFEST" "$list" 20 || return 1
    [ "$(wc -c < "$list" | tr -d " ")" -le 32768 ] || { echo "Update list too large." >&2; return 2; }
    header=$(head -n 1 "$list")
    [[ "$header" =~ ^Solvane-1\ windows-[0-9]+\.[0-9]+\.[0-9]+$ ]] \
        || { echo "Unexpected release format. Download the latest Play Solvane." >&2; return 2; }
    tag="${header#Solvane-1 }"
    lines=$(tail -n +2 "$list")
    [ -n "$lines" ] || { echo "Empty release." >&2; return 2; }
    while read -r line; do
        [[ "$line" =~ ^[a-f0-9]{64}\ [0-9]+\ [0-9]+$ ]] \
            || { echo "Invalid Solvane package details." >&2; return 2; }
    done <<< "$lines"
    id=$(sha "$list")
    dir="$PLAYER/$id"
    if [ "$(cat "$PLAYER/current" 2>/dev/null)" = "$id" ] && [ -x "$dir/$GAME" ]; then
        retire_all_but "$dir"
        echo "$dir"
        return 0
    fi

    cache="$PLAYER/packages"
    mkdir -p "$cache"
    local count total=0 n=0 hash size need=0
    count=$(echo "$lines" | wc -l | tr -d ' ')
    while read -r hash size _; do
        [ -f "$cache/$hash.svpack" ] || need=$((need + size))
    done <<< "$lines"
    if [ "$need" -gt 0 ]; then
        note "Downloading $((need / 1048576)) MB of game files. This can take a while."
    fi
    while read -r hash size _; do
        n=$((n + 1))
        local pack="$cache/$hash.svpack"
        if [ -f "$pack" ] && [ "$(sha "$pack")" = "$hash" ]; then continue; fi
        rm -f "$pack"
        curl -fsSL --proto '=https' --retry 5 --retry-delay 3 -C - -A "SolvaneLauncher/1" \
            -o "$pack.part" "${RELEASES}download/$tag/$hash.svpack" \
            || { rm -f "$pack.part"; curl -fsSL --proto '=https' --retry 5 -A "SolvaneLauncher/1" \
                -o "$pack.part" "${RELEASES}download/$tag/$hash.svpack"; } \
            || { echo "Download failed (package $n of $count)." >&2; return 1; }
        [ "$(wc -c < "$pack.part" | tr -d ' ')" = "$size" ] && [ "$(sha "$pack.part")" = "$hash" ] \
            || { rm -f "$pack.part"; echo "A downloaded package was damaged." >&2; return 1; }
        mv "$pack.part" "$pack"
        total=$((total + size))
        if [ $((n % 4)) -eq 0 ]; then note "Downloaded $n of $count packages."; fi
    done <<< "$lines"

    note "Unpacking Solvane…"
    local work="$dir.unpacking"
    rm -rf "$work"
    mkdir -p "$work"
    while read -r hash _; do
        # A package never writes outside the build folder.
        if unzip -Z1 "$cache/$hash.svpack" | grep -Eq '(^/|(^|/)\.\.(/|$))'; then
            rm -rf "$work"; echo "A package names a path outside the game." >&2; return 2
        fi
        unzip -q -o "$cache/$hash.svpack" -d "$work" || { rm -rf "$work"; echo "Unpacking failed." >&2; return 1; }
    done <<< "$lines"
    chmod +x "$work/$GAME" "$work/solvane-server" 2>/dev/null
    local errors
    errors=$(cd "$work" && SOLVANE_MUTE=1 "./$GAME" --check-install 2>&1 >/dev/null) \
        || { rm -rf "$work"; echo "Game files failed verification. $errors" >&2; return 2; }
    rm -rf "$dir"
    mv "$work" "$dir" || return 1
    echo "$id" > "$PLAYER/current.new" && mv "$PLAYER/current.new" "$PLAYER/current"
    retire_all_but "$dir"
    # Packages this release no longer lists go.
    for pack in "$cache"/*.svpack; do
        [ -e "$pack" ] || continue
        local name="${pack##*/}"
        echo "$lines" | grep -q "^${name%.svpack} " || rm -f "$pack"
    done
    rm -f "$list"
    echo "$dir"
}

main() {
    [ "$(uname -m)" = "arm64" ] || fail "Solvane needs a Mac with Apple silicon (M1 or later)."
    mkdir -p "$PLAYER" || fail "Could not create $PLAYER."
    # One launcher at a time.
    if ! mkdir "$PLAYER/launch.lock" 2>/dev/null; then
        local pid
        pid=$(cat "$PLAYER/launch.lock/pid" 2>/dev/null)
        if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null; then exit 0; fi
        rm -rf "$PLAYER/launch.lock"
        mkdir "$PLAYER/launch.lock" || fail "Solvane is already starting."
    fi
    echo $$ > "$PLAYER/launch.lock/pid"
    trap 'rm -rf "$PLAYER/launch.lock"' EXIT

    local dir err="$PLAYER/update-error.log"
    if ! dir=$(update 2>"$err"); then
        local why
        why=$(tail -n 3 "$err")
        [ -n "$why" ] || why="Could not reach GitHub."
        if dir=$(current) && ask "$why

Play the installed version?"; then
            :
        else
            [ -n "${dir:-}" ] || fail "Solvane could not be installed. $why"
            exit 0
        fi
    fi
    rm -f "$err"
    local log="$PLAYER/last-run.log"
    cd "$dir" || fail "The installed game is missing."
    "./$GAME" 2>"$log"
    local code=$?
    if [ "$code" -ne 0 ]; then
        fail "Solvane stopped ($code). Details in $log"
    fi
}

main "$@"
