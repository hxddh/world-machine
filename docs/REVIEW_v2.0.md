# World Machine 2.0: a proposal, from a review of v1.1.0

Reviewed on 2026-12-24 at `f238a50`. **Status: built, and released as 2.0.0.** What was and was not reached is under [What was built](#what-was-built). The owner asked for a full review of the latest version and what the next major version must be for the product to reach the top of its genre, its look and interface above all, and then decided that it is not to be split into several versions. The owner accepted the new harbour scene's direction from real-window captures on 2026-12-24 (its people were still the old figures), and the whole screen, its people and things included, later that day.

**Verdict.** The engine is good enough. The picture, the people and the choices are not. 2.0 should be a new stage, a new interface and fewer, better words on the kernel there is.

## How it was reviewed

- **Seen.** The release app was built and driven under Xvfb: a new World's first days, day 61 (light and dark), and day 402 at noon, 19:00 and 22:00, at rest and zoomed out. Software rendering, so nothing here judges speed. No Mac or PC was used, and nobody played it for days.
- **Read.** Three independent reads: the game and its words; the renderer; the kernel, saves and release. The claims under "Defects" were checked again against the code or the Releases page. Other counts are the reads' own.
- **Drawn.** A target frame, in code, to test whether the look proposed can be made with what the renderer already does: [noon](art/v2.0-target-noon.jpg), [dusk](art/v2.0-target-dusk.jpg), [night](art/v2.0-target-night.jpg), [close](art/v2.0-target-close.jpg). It is a concept, not a capture; [the script that draws it](art/v2.0-target.js) (`drawHarbour(canvas, 'dusk')`) is kept as a reference for part 2.

## Where it stands

Out of 5, by judgement, not measurement.

| | v1.1 | 2.0 must reach | Why |
|---|:-:|:-:|---|
| Picture and composition | 2 | 4.5 | Night has mood; by day it is empty, flat and scattered |
| Interface and type | 1.5 | 4.5 | Clear, but it reads as office software |
| Motion | 2 | 4 | Camera and cards move well; bodies do not |
| People | 2.5 | 4.5 | The hand-written lines are excellent, and diluted by templates |
| Weight of choices | 2 | 4 | About 1.5 questions a day, nearly all of two answers, few costing anything |
| Making | 2 | 4 | The pattern editor charms; nothing turns, recolours or extends |
| Engine and saves | 4.5 | 5 | Sound provenance and replay |
| Release and platforms | 2 | 4 | Not notarized, never signed off on real machines |

## Why the look falls short

![Day 402, noon](review/v11r-day402-noon.jpg)

1. **The stage has no composition.** The harbour is a lawn seen side-on, with no sea horizon, street or height. Things stand on it one by one and seldom overlap, so no palette can stop them reading as stickers. [ART_DIRECTION](ART_DIRECTION.md) §1 already calls plain meadow a defect.
2. **People and buildings are two styles.** Buildings have ink edges and grain; the baked person path (`bake_pose`) has neither. A walk slides rigid limbs sideways: there are no knees or elbows.
3. **Light is a tint.** Shadows are blurred ellipses, not the thing's own outline. Only noon, dusk and night are baked (`living_stage.rs`, `Light`), so the dawn that §4 describes never shows.
4. **The interface is an office's.** Progress bars, pills, a blue primary button, white rounded cards. At rest, three gauges, a date and nine buttons lie over the picture. [The morning](review/v11r-day61-morning.jpg) is a form with four labels, and it covers whoever is speaking.
5. **There is no typography.** No font family is set anywhere. About 85% of text-size calls are the two smallest steps. `TEXT_TERTIARY` on `SURFACE` is 3.58:1, under WCAG AA's 4.5 for the small labels it is used on, and the theme's test asks only for 3.

![Day 61, Make](review/v11r-day61-make.jpg)

Day 61 shows it all at once: the asker is out of frame, the ground is empty, and nine tiles repeat "There's no more room" (the harness's player had used all twelve places; the panel should say so once and offer Move).

## Why the game falls short

- **Voice stops at the edge of a conversation.** `restyle` runs only in `systems/lives` (days and reactions). Replies in talk vary by a person's first trait, so Mara and Emma, both warm, answer alike.
- **The bars count strings, not meaning.** Every everyday line can be distinct and the week still sound like a template: "The news here is that {told}."
- **Little is refused.** The harbour's own works go up whatever is answered.
- **The ending is about 115 real days away** at one day a sitting.
- **The Chinese is translated, not written.** Tics glued to the end of a sentence do not survive: ", mind." became ，记着。, an order.

What is best must be kept: the dry, specific hand-written lines ("The Garden Fair was three marrows and a lettuce"), newcomers who come because of what you built, and lit windows at night.

## Defects

Fixed on 2.0's branch, and released with it; there is no 1.1.x between.

| Defect | Consequence | In 2.0 |
|---|---|---|
| v1.1.0 has no Windows build, but `updates.rs` compared only the tag | Windows 1.0 players are told to update and find nothing to install | Done: only a release with a package for this system is offered, and a stable release cannot be published without its Windows package |
| The release-save test compared today's code with itself; the seed is rebuilt from code, not kept in the file | A change to the seed alters old Worlds and passes | Done: the State of each release save is on record beside it (`*.state`), written while the seeds were still 1.0's |
| `1.0.0-pre.1` compared equal to `1.0.0` | Its testers are never offered the stable build | Done: a build knows the tag it was made for, and a pre-release comes before its release |
| `update_settings` loaded before it wrote | A damaged settings file refuses every later change | Done: it is set aside, whole, and settings start again |
| Small labels at 3.58:1 | Hard to read | Done: 4.5:1 or more on every ground, both appearances, held by a test |
| A World opens only under its exact Pack version | A 1.x World can never have 2.0's rules | Done: Tiny Society 2.0.0 takes over 1.0.0 saves; old events kept, one `world_upgraded` event appended, the 1.0 seed pinned, the old file kept beside the new ([SAVES](SAVES.md)) |
| Golden pictures cover `diorama::paint`, not the living stage the window shows | A redraw is unguarded | Done: the World window's living stage is held by day, at dusk and at night (`living-stage-*.png`). To do: retire the tile painter |
| Reload read the file again even when the last turn could not be written to it | A full disk, then Reload, loses the turn | Done: Reload refuses, and the World stays as it is |

## The plan

**One version.** Everything below ships together as 2.0.0, and nothing of it is released before the whole is done. The order is the order of building, not a list of releases; each part has a gate because the next is built on it.

1. **Foundations.** The defects above, the save upgrade, living-stage goldens, and the external-Pack install surface withdrawn. *Gate: every 1.0 and 1.1 release save upgrades and plays on.*
2. **One quay.** One screen of the new harbour: hillside, street, sea; one hand for people and things; shadows cast from outlines; reflections; four lights with dawn; two residents on a jointed rig. *Gate: a real-window capture beside the target frame, accepted by the owner, and no dropped frames on a real Mac.*
3. **The interface.** A type system with bundled open fonts for Latin, Chinese and Japanese; three carriers (letter, speech, notebook) in place of cards; no progress bars; one icon hand; one motion rhythm. *Gate: at most four controls at rest, 4.5:1 for the smallest text, 200% text intact in three languages.*
4. **The whole harbour.** About twenty hero buildings first, then the 423 library drawings, dropping what cannot be drawn well. *Gate: no camera position shows a screen of empty ground, and memory stays inside today's bars.*
5. **People and choices.** One many-day story for each of the eight residents, one voice each through talk and letters, and one harbour-wide dilemma a season that gives something up. Chinese written by a Chinese writer. *Gate: with names hidden, testers can tell who is speaking.*
6. **Making, and release.** Facing, colour and extensions; residents who answer an arrangement; notarization, signing, new store pictures. *Gate: five strangers, five days, and most open it on the fifth unasked.*

**What the release does not wait for.** The owner decided on 2026-12-24 that 2.0.0 ships once parts 1 to 6 are built, without waiting for what only people can do: notarization, frame times on a real Mac, the illustrator's eight residents, a Chinese writer, and the five testers. The release notes say plainly that each is outstanding.

## What was built

| Part | Built | Gate |
|---|---|---|
| 1. Foundations | All of it, except that the tile painter stays: the strip (the small window) still uses it | Met: every release save upgrades and plays on, in a test |
| 2. One quay | All of it | Accepted by the owner from captures. **Not met:** frames were never timed on a real Mac |
| 3. The interface | All of it | Held by tests, not by a person at 200% text |
| 4. The whole harbour | The hero buildings, and shared parts that lift the rest of the library; the other drawings were not each redrawn, and none was dropped | Memory is held by a test |
| 5. People and choices | Eight stories, five dilemmas, their voices | **Not met:** no hidden-name test, no Chinese writer |
| 6. Making, and release | Turn, paint, build on, and someone who takes to a place you arranged | **Not met:** no notarization or signing, no five strangers |

The scores in "Where it stands" were not given again: whoever built it should not mark it.

**On rendering.** Stay on GPUI and bake better pictures. The target frame uses only layering, multiply grading, outline shadows and strip reflections, all possible at bake time. GPUI at the pinned revision has no public shader hook; a fork for live water and light is worth a small timed spike after part 2, never a dependency.

**On the kernel.** Nothing here needs a domain concept in `world-core`. Stories and dilemmas are Pack data with branching in `systems/storylets`; making belongs in `systems/hands`; layout, type and light are the renderer's. What a player placed is recorded as a place and a spot along it, so the new terrain must map every old spot to ground, which part 1's upgraded saves should test.

## Decisions for the owner

1. **Who draws?** Decided by the owner on 2026-12-24, as recommended: scenes in code, the eight main residents designed by an illustrator later. Until then people drawn in code stand in for them, and the scenes come first.
The other three were not answered one by one; the owner said to go on as recommended, and 2.0.0 is built that way.

2. **How many places?** Recommended: the harbour only. Older Pocket Universe Worlds still open.
3. **How many days a sitting?** Recommended: the player ends the day, up to three by default, once part 5's stories exist; sooner would burn through what is written.
4. **World voice?** Recommended: frozen for 2.0, neither extended nor advertised.
