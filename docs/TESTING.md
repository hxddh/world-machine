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
| A chain always ends, nobody acts twice in it, every link has a cause, and everything ends up where the rules say, in 1,500 of them; the tide brings what sets something off; every one of the 176 scenes can be reached, plays to its end and leaves nobody missing; a day can be had again; a link leads to the same morning and the same chain | `worlds/harbour/src/tests.rs`, `worlds/harbour/src/play/chain.rs` |
| Everything a scene names is drawn; whoever a photograph is of is in it; a feeling shows on every face | `worlds/harbour-art/src/tests.rs` |
| A day from the tide to the next tide, a friend's morning, and the last night; the hand, and who looks up at what it holds; a chain is followed wherever it goes; saves, spoiled saves, one copy at a time; the album; a moving picture | `apps/world-machine-desktop/src` |
| A day played with a finger, and the page's numbers | `apps/harbour-web/src/app.rs` |
| The link to a day | `apps/world-machine-desktop/src/invite.rs` |
| The type has every character shown; every crate is acknowledged | `apps/world-machine-desktop/tests/bundled.rs` |
| Sound: loudness, no clicks, cost | `crates/world-sound/tests/bars.rs` |

`cargo test -p world-sound --release -- --ignored write_sounds` writes the mix to listen to, and `cargo run --release -p world-sound --example audition` writes an offline HTML listening sheet for every effect, voice and ambience mood.

## In the window on Linux

`scripts/release-shots.sh` and `scripts/soak.sh` need `xvfb xdotool imagemagick mesa-vulkan-drivers` and GPUI's libraries (listed in `.github/workflows/release-shots.yml`). To begin some days on:

```bash
cargo run -p world-machine-desktop --example harbour -- FOLDER 40 en
WORLD_MACHINE_FOLDER=FOLDER cargo run -p world-machine-desktop --features linux-window
```

## In a browser

```bash
rustup target add wasm32-unknown-unknown
pip install fonttools brotli
apps/harbour-web/build.sh                               # makes target/site
node apps/harbour-web/try.js target/site PICTURES SAVES # plays it, with playwright
```

## CI

- **ci.yml**, on pull requests and main: checks, tests, cargo-deny, the first days in the real window, and the app built, linted and tested on a Mac and on Windows.
- **nightly.yml**: every test in release and the soak. A release is built only from a commit it passed on.
- **release-shots.yml**: every page of the app in its real window; part of every release.
- **web.yml**: the web page, built and played in Chrome with a mouse, a finger and the keyboard, in two windows at once, and where nothing can be kept; part of CI and of every release.
- **pages.yml**, by hand after a release: the same page, put where anyone can open it.
- **screenshots.yml**, by hand: the app opened on a real Mac desktop.
- **release-package.yml**, by hand with a tag: builds, checks and publishes a release.
