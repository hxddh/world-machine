# Testing

```bash
./scripts/check-boundaries.sh     # what may depend on what
cargo test --workspace            # under a minute once built
cargo clippy --workspace --all-targets -- -D warnings
scripts/release-shots.sh OUT      # the release app played in its real window
scripts/soak.sh OUT               # the same for twenty minutes, watching memory
```

| What | Where |
| --- | --- |
| Actions, events, causes, replay | `crates/world-core` |
| Every one of the 156 scenes can be reached, plays to its end, leaves nobody missing, and is acted more than told; a season always has something new to show; what a story leaves is there to be seen, and someone who puts things down anywhere still comes to the end of some | `worlds/harbour/src/tests.rs` |
| Everything a scene names is drawn | `worlds/harbour-art/src/tests.rs` |
| A day from the tide to the next tide; saves, spoiled saves; the album | `apps/world-machine-desktop/src` |
| The type has every character shown; every crate is acknowledged | `apps/world-machine-desktop/tests/bundled.rs` |
| Sound: loudness, no clicks, cost | `crates/world-sound/tests/bars.rs` |

`cargo test -p world-sound --release -- --ignored write_sounds` writes the sounds to listen to.

## In the window on Linux

`scripts/release-shots.sh` and `scripts/soak.sh` need `xvfb xdotool imagemagick mesa-vulkan-drivers` and GPUI's libraries (listed in `.github/workflows/release-shots.yml`). To begin some days on:

```bash
cargo run -p world-machine-desktop --example harbour -- FOLDER 40 en
WORLD_MACHINE_FOLDER=FOLDER cargo run -p world-machine-desktop --features linux-window
```

## CI

- **ci.yml**, on pull requests and main: checks, tests, cargo-deny, the first days in the real window, and the app built, linted and tested on a Mac and on Windows.
- **nightly.yml**: every test in release and the soak. A release is built only from a commit it passed on.
- **release-shots.yml**: every page of the app in its real window; part of every release.
- **screenshots.yml**, by hand: the app opened on a real Mac desktop.
- **release-package.yml**, by hand with a tag: builds, checks and publishes a release.
