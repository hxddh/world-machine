#!/usr/bin/env bash
# Plays the release app in its real window and keeps what it showed:
#
#   scripts/release-shots.sh OUTPUT [first|pages|sizes]...
#
#   first   a new harbour's first day, in each language: something is put
#           down, it all happens, what came of it is told, the next day comes
#   pages   each season, the last night, the album, a page of it, the
#           settings, and a friend's harbour
#   sizes   the harbour and the album in small, wide and tall windows
#
# It fails if the app stops, a picture is not painted, or the days do not
# go by. With no names it plays all of them.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/window.sh"

OUT="$(mkdir -p "$1" && cd "$1" && pwd)"
shift
[[ $# -gt 0 ]] || set -- first pages sizes
WORK="$(mktemp -d)"

first() {
    for language in zh-Hans en ja; do
        local folder="$WORK/first-$language"
        save "$folder" 0 "$language"
        start "$folder" 1280 800
        shot "$OUT/first-$language-1-morning.png"
        key 1
        shot "$OUT/first-$language-2-where.png"
        key Return
        sleep 3
        shot "$OUT/first-$language-3-chain.png"
        sleep 5
        shot "$OUT/first-$language-4-later.png"
        # Whatever it is, it is over by then.
        sleep 40
        shot "$OUT/first-$language-5-done.png"
        key Return
        sleep 6
        shot "$OUT/first-$language-6-next.png"
        stop
        read -r days pages <<< "$(told "$folder")"
        (( days == 2 )) || fail "after a day it was day $days, with $pages pages"
        echo "first, $language: day $days, $pages page(s)"
    done
}

pages() {
    for days in 6 20 34 48; do
        save "$WORK/season-$days" "$days" zh-Hans
        start "$WORK/season-$days" 1440 900
        shot "$OUT/season-$days.png"
        stop
    done
    save "$WORK/last" last zh-Hans
    start "$WORK/last" 1440 900
    shot "$OUT/last-night.png"
    stop
    start "$WORK/season-48" 1440 900
    key a
    sleep 5
    shot "$OUT/album.png"
    key Right
    sleep 5
    shot "$OUT/album-2.png"
    click 518 186
    sleep 3
    shot "$OUT/page.png"
    key Escape
    for _ in $(seq 8); do key Right; done
    sleep 4
    shot "$OUT/rumours.png"
    key Escape
    key Escape
    sleep 1
    shot "$OUT/settings.png"
    key Escape
    # The link the app copies is one it can open.
    key 1
    key Return
    sleep 2
    key Return
    sleep 3
    shot "$OUT/done.png"
    key c
    key ctrl+v
    sleep 3
    shot "$OUT/friend.png"
    key Return
    sleep 3
    shot "$OUT/friend-done.png"
    stop
}

sizes() {
    save "$WORK/sizes" 60 en
    local size
    for size in "760 500" "1720 800" "1000 980"; do
        read -r width height <<< "$size"
        start "$WORK/sizes" "$width" "$height"
        shot "$OUT/size-${width}x$height.png"
        key a
        sleep 4
        shot "$OUT/size-${width}x$height-album.png"
        stop
    done
}

build
screen 1720 1000
for scenario in "$@"; do
    case "$scenario" in
        first | pages | sizes) "$scenario" ;;
        *) fail "no scenario named $scenario" ;;
    esac
done
echo "Every picture is painted, and the days go by."
