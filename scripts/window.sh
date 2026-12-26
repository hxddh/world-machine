# The app in its real window, under Xvfb: what release-shots.sh and soak.sh
# drive it with. Sourced, not run.
#
#   build                        the app and the save-writing example, release
#   save FOLDER DAYS LANGUAGE    a save some days on, in FOLDER
#   told FOLDER                  "days gone, pages seen" of a save
#   start FOLDER WIDTH HEIGHT    the app with that save, and waits for it
#   key/click/shot/alive/stop
#
# Needs xvfb, xdotool, imagemagick and GPUI's Linux libraries (see
# .github/workflows/release-shots.yml).

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target}/release"
export DISPLAY="${WINDOW_DISPLAY:-:83}"
export WORLD_MACHINE_NO_UPDATE_CHECK=1
XVFB="" APP="" WINDOW="" LOG=""

build() {
    (cd "$ROOT" && cargo build --locked --release -p world-machine-desktop \
        --features linux-window --bins --examples)
}

save() { "$TARGET/examples/harbour" "$1" "$2" "$3"; }
told() { "$TARGET/examples/harbour" "$1"; }

fail() {
    echo "FAILED: $*" >&2
    [[ -n "$LOG" ]] && tail -n 20 "$LOG" >&2
    exit 1
}

screen() {
    # Between one app and the next there is nobody on the screen, and it
    # must not begin again just as the next one arrives.
    Xvfb "$DISPLAY" -noreset -screen 0 "$1x$2x24" >/dev/null 2>&1 &
    XVFB=$!
    trap 'kill $APP $XVFB 2>/dev/null || true' EXIT
    sleep 2
}

start() {
    LOG="$1/app.log"
    WORLD_MACHINE_FOLDER="$1" "$TARGET/world-machine-desktop" >"$LOG" 2>&1 &
    APP=$!
    WINDOW=""
    for _ in $(seq 100); do
        WINDOW="$(xdotool search --onlyvisible --name '^World Machine$' 2>/dev/null | head -n 1 || true)"
        [[ -n "$WINDOW" ]] && break
        sleep 0.3
    done
    [[ -n "$WINDOW" ]] || fail "no window opened"
    xdotool windowmove "$WINDOW" 0 0 windowsize "$WINDOW" "$2" "$3"
    # No window manager is here to give it the keyboard.
    xdotool windowfocus "$WINDOW"
    sleep 4
    alive
}

alive() { kill -0 "$APP" 2>/dev/null || fail "the app is gone"; }
key() { alive; for name in "$@"; do xdotool key "$name"; sleep 0.4; done; }
click() { alive; xdotool mousemove "$1" "$2"; sleep 0.2; xdotool click 1; }

# A picture of the window, which must be painted: a harbour and the album
# alike have thousands of colours in them, a blank window a handful.
shot() {
    alive
    import -window "$WINDOW" "$1"
    local colours
    colours="$(identify -format '%k' "$1")"
    echo "$(basename "$1"): $colours colours"
    (( colours > 1500 )) || fail "$1 is not painted"
}

stop() {
    # As a player quits: it writes everything down first.
    xdotool key --clearmodifiers ctrl+q || true
    for _ in $(seq 50); do
        kill -0 "$APP" 2>/dev/null || { APP=""; return 0; }
        sleep 0.2
    done
    fail "the app would not quit"
}
