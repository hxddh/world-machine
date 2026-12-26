#!/usr/bin/env bash
# Plays the release app in its real window for SOAK_MINUTES (20), day after
# day, and holds it to this: it never stops, the days keep going by, and
# its memory after the first third is no more than 60 MB under where it
# ends.
#
#   scripts/soak.sh OUTPUT
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/window.sh"

OUT="$(mkdir -p "$1" && cd "$1" && pwd)"
MINUTES="${SOAK_MINUTES:-20}"
FOLDER="$OUT/harbour"

memory() { awk '/VmRSS/ { print int($2 / 1024) }' "/proc/$APP/status"; }

build
screen 1280 800
save "$FOLDER" 0 en
start "$FOLDER" 1280 800
begun=$SECONDS
settled=0
echo "minute,memory_mb" > "$OUT/memory.csv"
turn=0
while (( SECONDS - begun < MINUTES * 60 )); do
    turn=$((turn + 1))
    # A day: something is put somewhere, and it is played to its end.
    key "$((turn % 3 + 1))"
    for _ in $(seq $((turn % 6))); do key Right; done
    key Return
    sleep 3
    for _ in 1 2 3 4 5; do key Return; sleep 0.8; done
    if (( turn % 8 == 0 )); then
        key a
        for _ in 1 2 3; do key Right; sleep 1; done
        key Escape
        (( turn % 16 == 0 )) && { xdotool windowsize "$WINDOW" "$((1000 + turn % 280))" 780; sleep 1; }
    fi
    now="$(memory)"
    echo "$(( (SECONDS - begun) / 60 )),$now" >> "$OUT/memory.csv"
    if (( settled == 0 && SECONDS - begun > MINUTES * 20 )); then
        settled="$now"
    fi
done
last="$(memory)"
shot "$OUT/last.png"
stop
read -r days pages <<< "$(told "$FOLDER")"
echo "$turn turns in $MINUTES minutes: day $days, $pages pages; $settled MB, then $last MB"
(( days > MINUTES )) || fail "only $days days went by"
(( last - settled < 60 )) || fail "memory grew from $settled MB to $last MB"
