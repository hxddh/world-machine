# World Machine v1.1.0: what an adversarial read of 1.0 found

Reviewed on 2026-11-28 at `e050df7`. The brief treated every lead as a hypothesis to prove or refute before touching code, inside the 1.0 save contract ([SAVES](SAVES.md)) and the kernel's boundaries ([AGENTS](../AGENTS.md)).

## How it was reviewed

- **Read, in four parts.** The parsers of untrusted input; the desktop's openings, subprocesses and packaging; the library's file operations under hostile disks; and the window's morning and night. Each finding was checked against the code before anything was changed.
- **Reproduced first.** Every defect below has a test that failed (or crashed) on `e050df7` and passes now. The one that cannot fail on Linux is said to be so.
- **Played.** The debug app was opened from an empty library under Xvfb (`scripts/linux-preview.sh`), and the release window's first sitting and a return were played by `scripts/release-shots.sh`, which fails on any unpainted frame.

## Confirmed and fixed

| # | Defect | Reproduced by | Root cause and fix |
|---|---|---|---|
| 1 | A World file or code nested deep enough **aborts the whole app** (SIGABRT, stack overflow) when opened or pasted. A code of under 2 KB does it. | `world_persistence::…a_deeply_nested_payload_is_refused_not_a_stack_overflow`, `world_library::world_code::…a_deeply_nested_code_is_refused_not_a_crash` | The compact reader (`fast.rs`) recursed once a bracket with no bound, ahead of `serde_json`'s limit of 128. Past a depth of 100 it now hands the text to the general reader, which refuses it; the two readers still agree on everything shallower. A 2,000-code random-damage corpus and every truncation of a code are tested too. |
| 2 | **No double-click opens anything on Windows.** | `system_open::…a_windows_drive_path_is_a_path_not_a_url_scheme` | Command-line paths shared the macOS open-URL queue, and `Url::parse("C:\…")` succeeds with the scheme `c`, which was refused. Paths and URLs are now queued apart, and a drive-letter path is never a URL. |
| 3 | `.worldpack` is not associated on Windows (it is on macOS). | (installer script) | Four registry lines in `world-machine.iss`. |
| 4 | **World voice and its judge are silent on Windows.** | `world_voice::…windows_runs_the_systems_own_curl` | `CURL` was `/usr/bin/curl` on every platform. It is now `System32\curl.exe` on Windows, from `SystemRoot`. |
| 5 | With 4 fixed, the request body is not found on Windows. | `world_voice::…a_windows_body_path_survives_the_configuration` | The temporary path went raw into a double-quoted `curl` config line, where `\U`, `\A` are escapes. It is escaped like the key. |
| 6 | A console window would flash for every `curl` or Pi request from the window app. | (Windows-only flag) | `CREATE_NO_WINDOW` in `world-run` and the Pi transport, as `world-pack-process` already had. |
| 7 | Pocket Universe's Pack put an unchecked key into `curl`'s configuration (a line break could start an option). | `pocket-universe-pack` tests | It checks the key with `is_plausible_api_key` and uses the voice's own escaping. |
| 8 | **The day backup did not survive a sitting's second save on macOS or Windows.** | `backups_tests::a_day_backup_of_an_old_file_outlasts_the_days_second_save` (guards the stamp; it cannot fail on Linux, whose `fs::copy` never kept the time) | The age check read the copy's mtime, but `fs::copy` keeps the source's on macOS (`fclonefileat`) and Windows (`CopyFileExW`). A World last saved days ago was kept as an "old" day backup and replaced by the next save. The copy is now stamped and synced before it is renamed into place. |
| 9 | A backup copied on a disk without links could replace a good one with an empty file after a power cut. | (power cut) | The copy is synced before the rename. |
| 10 | Only the last rename of a save retried while Windows' indexer or antivirus held a file; `.bak`, export, restore and remove failed outright. | (Windows) | `rename_patiently` everywhere a save, backup, restore or removal renames. |
| 11 | Remove moved the World first, then its backups; a failure part way left orphaned backups that a later World of the same name could be "restored" from. | `backups_tests::removing_moves_the_backups_and_then_the_world` | Backups first, the World last, folders synced. |
| 12 | A failed restore whose rollback also failed was silent, and the World seemed to vanish from Home. | (two failures) | The error names where the file is kept. |
| 13 | Import looked whether the name was free before taking the lock. | (race) | Lock first, as the session's import already did. |
| 14 | A crash between writing a temporary file and renaming it left a World-sized `.tmp` forever. | `backups_tests::a_crashed_runs_temporary_files_are_cleared_an_hour_on` | Listing the Worlds removes the app's own hidden `.tmp` files once they are an hour old. |
| 15 | The new pier's lamp is unlit at night (S1d #5). | `living_tests::the_new_piers_lamp_is_lit_at_night` (night 321 vs noon 276 warm pixels before; more than 4× after) | Only buildings found their lamplight glass and bloomed it; things were painted lamplight yellow and nothing more. `bake_thing` now blooms and haloes lit glass. |
| 16 | Tiny Society's Pack was built, signed and shipped in every package (and the demo built Pocket Universe's too), though the app runs Tiny Society itself and never reads it. | `included_packs::…a_world_the_app_runs_itself_needs_no_bundle`, `check-included-packs.py` | The file only gated New's featured entry. A built-in World's entry needs no file now; the packaging builds only `EMBEDDED_PACK_NAMES` (empty-array-safe on macOS's bash 3.2), and the demo ships no Pack. |

## Refuted, deferred or redesigned

- **`world-document` and `world-pack-bundle` are bounded.** Decompression stops at 512 MB, a bundle's header at 1 MB, and everything else goes through `serde_json` with its depth limit. No crash path was found. The 512 MB bound is generous: a gzip bomb of about 0.5 MB can make the app hold that much while refusing the file. It was not lowered, since the size of the largest real World is not measured.
- **Environment variable names cannot be injected.** Every one is a fixed `WORLD_MACHINE_*` constant.
- **`curl` config injection in the app's voice: refuted.** The key is checked and every value escaped. Only Pocket Universe's Pack had the gap (7).
- **Default model ids** (`claude-sonnet-5`, judge `claude-haiku-4-5`) are well-formed current ids. They were not called, since there is no key here.
- **Signing the Windows Pack was "deferred by design".** That design assumed signing serves only verification. Defender and SmartScreen judge the child process by its own signature, so it is now signed before it is bundled, as on macOS.
- **Replacing the screen copies with offscreen drawing: deferred.** The pinned GPUI reads a frame back (`Window::render_to_image`) only behind `test-support`, which swaps in test schedulers, and keeps glyph rasterising `pub(crate)`. A clean picture with its words needs either that feature in production or a GPUI change, and neither can be checked without a Mac and a PC. The CPU painter already draws the scene layers, so the stage is not the obstacle; the text is.
- **Copy that is recorded is not rewritten.** "Checked every peg of your flag", "You found … by Island School" and the letter template "The news here is that {told}." are written into each World's events. Changing them changes what an Action records, which the contract makes a Pack bump with the 1.0 version registered beside it. That is too much machinery for three lines. The "Overnight, " opener was folded in the window instead, which records nothing.
- **Homes and works that open nothing when clicked: not done.** They are worked out for the picture, not recorded in the World. Making them inspectable is a projection change for each Pack, not a polish.
- **The turn on the window's thread: not re-measured.** It is in-process since 1.0 (milliseconds), and this review changed nothing in it.
- **`apps/fm-helper`: removed.** It was never packaged, its environment variable was never read and its judge had no caller. `fm` remains this Mac's model.

## What the player sees differently

See the [changelog](../CHANGELOG.md). Seen in the release window under Xvfb (`scripts/release-shots.sh first return`):

- The morning card names the day, and its "Looked after overnight" line reads as a sentence about someone, not "Overnight, …" again.
- "Begin the day" glides to what was looked after, which glows a moment.
- Goodnight names the day just lived ("The end of Day 12" after a morning of "Day 12"), and saying it darkens the day into the night instead of cutting from noon to 23:00. The first release window showed "The end of Day 13": the day's last turn had already begun the next. It now uses the HUD's own rule for a sleeping World, and was shot again.

Seen again in Chinese at 200% text and in Japanese at 200% in the dark appearance: the morning names the day (第12天, 12日目), the label is 夜里有人照看 / 夜のうちに, Goodnight is 第12天过完了 / 12日目はここまで, and asleep the HUD says 12夜目, the same day. Nothing overlapped but Goodnight's "まだ起きている", which stuck out past the card's left edge; its row now wraps (`sitting::…goodnights_buttons_stay_on_its_paper_at_large_text`, which fails without it in a narrow window, since the test's text is narrower than a real font's). The release-shots harness finds a card by its button, and at 200% it misses it ("no morning card", "no Goodnight"); the cards were there, so that is the harness's, not the app's.

Gates at the end: `check-boundaries.sh`, every `scripts/check-*.py`, `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace --no-fail-fast` (1,566 passed, 0 failed), and both release-shot scenarios with no unpainted frame (`first`: 1,009 frames, wash gone at 0.04 s; `return`: 496 frames, 0.05 s). CI's `deny` went red on RUSTSEC-2026-0543 (`chrono` unmaintained, no upgrade). `deny.toml` reports an unmaintained crate only when the app uses it directly, and leaves the ones gpui brings in to gpui; the app's own three uses (the sky's hour, the midnight a sitting waits for, a photo's name) now read the clock through `jiff`, so no ignore was added. `heapless` and `url`, flagged the same day, are bumped.
- At night the new pier's lamp shines like the others.

## Still needs a real machine or a person

- A real Windows PC: double-click opening of all three file types, World voice through `curl.exe`, no console flash, the installer's associations, and postcards on a screen scaled above 100%.
- A real Mac: the day backup's stamp on APFS, Photo, postcards and moment strips through `screencapture`, and every 1.0 item still open in [KNOWN_ISSUES](KNOWN_ISSUES.md).
- A native reader for the Chinese and Japanese: the two new labels ("夜里有人照看" / "夜のうちに", "{day}过完了" / "{day}はここまで") and the rewritten store page.
- The art director: the dusk into the night and the lamp's halo.
