# Store-page kit

Everything the store page needs, from the game's own pictures and words, for v2.0. The text leads with the handmade town; the demo and the game are whole without the voice. Every picture comes from the release build's real window or from the engine's own key-art renderer, never from a test render or a mock-up.

| | File | State |
|---|---|---|
| Key art, 3840×2160 | `keyart-harbour.jpg` (and `keyart-{ares,maple,icebridge}.jpg`) | Rendered by world-gpui's `key_art` example from the scene's own fixtures, on the 2.0.0 tree of 2026-12-24 (the harbour at dusk in its second year; clear sky upper left for the title), saved as JPEG at quality 88. Not yet signed off for the store page. |
| Five screenshots, 1100×900 real window | `shot-1-day-one.png` … `shot-5-year-three.png` | From P's harness (`scripts/release-shots.sh`), chosen below, from 2.0.0. Not yet signed off for the store page. |
| The 30-second capture plan | [capture-plan.md](capture-plan.md) | Written; recorded from the harness's scenarios. |
| Short description, en / zh / ja | [description.md](description.md) | Written; zh and ja need a native reader. |
| AI disclosure, en / zh / ja | [ai-disclosure.md](ai-disclosure.md) | Drafted for V3 to check; the survey text is [../ai-disclosure.md](../ai-disclosure.md). |

The longer description, the feature list and the system requirements are in [../store-page.md](../store-page.md); the facts sheet is [../README.md](../README.md).

## The five screenshots

Store pages want 16:9 at 1920×1080 or larger. Each shot is the 1100×900 window as the harness saved it; for the store, crop to 1100×619 and scale to 1920×1080, as `scripts/make-trailer.py` does.

| # | File | Moment | Harness source | Why it is on the page |
|---|---|---|---|---|
| 1 | `shot-1-day-one.png` | Day 1, morning: the pub, the lighthouse, the town on its hill, Jonas talking, and the free wildflowers waiting for a spot | `first` (`first-welcome`) | The harbour at first sight, and that you may touch it. |
| 2 | `shot-2-return.png` | Back after three days away: day 12 opens on a letter, what was looked after, a find, and today's choice | `return` (`return-morning`) | The town kept your place, and tells you so. |
| 3 | `shot-3-find.png` | Day 5: Mia asked you to invite Leo out; **Find** has landed on him, his card offering the favour as a reply | `find` (`find-landed`) | People ask things of you, and you can see who. |
| 4 | `shot-4-dusk.png` | Day 21 at dusk: lit windows up the hill, lanterns and lamps, neighbours sitting out | `places` (`places-harbour-19`) | The light follows the clock. |
| 5 | `shot-5-year-three.png` | Day 1,002, pulled back: the whole town your answers built | `zoom` (`zoom-out4`) | Years of a town; every zoom level painted. |

All five are the release build's own 1100×900 window under Xvfb with a software renderer, on 2026-12-24. No picture here comes from a Mac or a PC yet. The zh and ja descriptions still need a native reader.

## How the kit is made again

```bash
# The key art (a release build of world-gpui's example; writes A-keyart-<place>.png)
cargo run --locked --release -p world-gpui --example key_art -- target/keyart
# The real-window pictures (needs Xvfb; see the script's header)
scripts/release-shots.sh target/release-shots/shots
```

The `Release shots` workflow (`.github/workflows/release-shots.yml`) runs the harness for every release tag and keeps the pictures as the run's artifact, so each release has its own.
