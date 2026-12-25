# Saves

A World opens only in the version that made it. From 2.1 on, by the owner's decision, the promise that every release opens the Worlds of the releases before it is withdrawn: nothing upgrades an old World, and nothing touches its file. To go on with one, open it with the release that made it.

## What a World file is

A `.world` file is one gzip stream of JSON, written atomically:

- `summary`: the Pack and its version, the World's time and event count, the file `schema` (`WORLD_FILE_SCHEMA`, 2) and the app that wrote it (`written_by`). A list of Worlds reads only this.
- `document`: host metadata: what Home shows (name, cover, colours) and the sitting ledger (`host_sittings`: how many sittings, the local day the latest began on, the World days it passed, the morning read). None of it is an Event or State; the World never reads it and replay never needs it. The ledger travels with the file, so a World that is moved, synced, saved as a new file, exported or imported keeps its sittings.
- The archive, in the compact encoding: `format_version` (`WORLD_ARCHIVE_COMPACT_VERSION`, 4; in memory and on the Pack wire `WORLD_ARCHIVE_VERSION`, 3), the Pack, the recorded events, what is pending, and a checkpoint at the start of the latest season.

A World code is `wm3:` plus the document as deflated compact JSON (see `world_library::world_code`). It follows the same rules.

## What is refused

A save is refused whole, before any World is opened from it, and the file is left exactly as it was.

| Found | The player reads |
|---|---|
| anything newer: the file `schema`, the archive `format_version`, or the Pack's version (`LibraryError::NewerSave`) | "This World was saved by a newer World Machine. Update to open it." |
| anything older, by the same three, or a file with no summary (`LibraryError::OlderSave`) | "This World is from an earlier version and can't be opened." |
| a `wm1:` or `wm2:` World code | "This World code is from an earlier version and can't be opened" |
| a World of a Pack this app does not have (Pocket Universe, since 2.1) | "This World needs a World Pack this World Machine does not have: …" |

Home lists a refused World with its reason instead of hiding it, and the title screen's Continue and New never lead to one. A newer file is never written over: not by a rename, a save, an export or an import.

## Backups

Beside each World file are kept:

- `<name>.world.bak`: the save before the last, replaced by every save.
- `<name>.world.day.bak`: the file as it stood before the first save of a day (replaced once it is 20 hours old), kept only if it reads whole. A save that goes wrong twice in a row cannot reach it.

A file that is damaged (cut short, emptied or zeroed by a crash or a sync) can be put back: Home offers **Restore the last good save** when one of the two reads as a World file. The damaged file is kept beside it as `<name>.world.damaged` (`world_library::restore_backup`).

After a save the folder is synced too, so the rename survives a power cut on Linux. Save As and Export write in place on disks that cannot hard-link (FAT, exFAT, many network folders), and replace a file only when the save dialog already asked about replacing it.

## The rules, for anyone changing a Pack or the format

1. **Bump the Pack version whenever an Action, a System or a payload changes:** anything that changes what an Action records, what replaying recorded events comes to, or what a payload means. The seed a history starts from is the Pack's code, not the file's, so a changed seed counts too. The bump is what makes an older World refused instead of replayed wrongly.
2. **Bump `WORLD_FILE_SCHEMA`** when a file holds something another version would misread or lose, and **the archive versions** when the archive's encoding changes.
3. **Determinism is tested on fresh Worlds.** `world_pack_testkit::replay::assert_fresh_world_replays` plays a new World and checks that its recorded events rebuild the very World that was played, the snapshot and its wire JSON byte for byte, and that playing on from the save records what playing straight through records. No LLM or other decision maker is asked again.
4. **Wall-clock time never enters Events or State.** The local day in the sitting ledger is the only wall-clock reading in the file. `worlds/tiny-society/tests/one_day_a_day.rs` plays the same sittings on two calendars far apart and checks that the events and state come out the same.
