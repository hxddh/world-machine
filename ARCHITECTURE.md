# Architecture

World Machine is one game, in a window and in a web page, on a small kernel for worlds that are changed only by recorded events.

```text
world-core ──────────── harbour ─────────┐
    │                      │             │
world-persistence      harbour-art       ├── world-machine-desktop
    │                      │             │
    │                  world-paint       │
    └──────────────────────┴─ world-sound┘
```

| Part | What it is | What it may not know |
| --- | --- | --- |
| `crates/world-core` | Actions, events with their causes, and state. No dependencies. | Any world, window or model |
| `crates/world-persistence` | A World as text and back, and files written whole or not at all. | Any world or window |
| `crates/world-paint` | A picture as a list of strokes, and a rasteriser for it. | Any world or window |
| `crates/world-sound` | The sound as a pure function of commands. | Any world, window or sound device |
| `worlds/harbour` | The harbour: its rules, what one thing sets off (`chain.rs`), its 164 scenes and what is said (`scenes/*.txt`), what each story leaves behind (`marks.rs`), and how all of it plays over time. | How any of it looks |
| `worlds/harbour-art` | The harbour drawn: place, people, things, weather. | The window |
| `apps/world-machine-desktop` | The library: how a day goes (`game.rs`), what the hand does and everything that moves (`table.rs`), the album, moving pictures, words, files. The program: the window (GPUI), sound output, updates. | |
| `apps/harbour-web` | The same library behind a web page: a day, a hand and a clock as WebAssembly, and a page that draws the strokes it is given. | The window |

`scripts/check-boundaries.sh` holds the last column.

## How a day goes

1. The rules offer three things, chosen by the World's own seed, how much each would set off, and what the album still lacks.
2. The player proposes an Action: *put this thing there*. The World checks it and records an Event with the changes it makes. `chain::chain` then says what that sets off, one link after another: a pure function of what stands where. Three rules make it: things have tempers, everyone cares for one or two kinds of thing, and nobody and nothing acts twice in a day, so it always ends. While a thing is only held over a spot, the same function says who would be the first to mind, and they look up; nothing is recorded. Each link is an Action of its own, and its Event names the one that caused it in `caused_by`. If the chain brings the right things together, it comes to a scene, and that is the last Event of the day.
3. `play::act_out` turns the links and the scene's script into a timeline, a pure function of time. The window draws it at 60 frames a second and the album draws one moment of it; neither can change what happened.
4. The next day is an Action too, and so is having the same day again.

A link to a friend holds the morning (what stood where, and what the tide brought) and what was put down, not what came of it: that comes out the same. The friend's visit is a World of its own that is never kept.

A page of the album holds all it takes to play it again. Nothing is decided again, and nothing is recorded.

## What is kept

`Harbour.world` holds the harbour as it stood before today, its album included, and every Event since; reading it applies the recorded changes in order. The record begins again with each morning, and with each new try at the same one, so a save is as large as its album, not as its years. It is written after every change, beside a copy of the one before. A file that cannot be read is put aside under another name, never deleted. Language, sound and the window's place are in a settings file of their own: they are not the World's.

## Drawing

The place, by day and by night, is rasterised once for a window's size, on the CPU, away from the window. Over it go the living parts, stroke by stroke, as GPU paths: about 0.1 ms to list and 2 ms to paint. The album's photographs are rasterised from the same strokes, so there are no picture files in the app at all.

In a browser the page draws the same strokes on a canvas, and the sound is made by the same code a little ahead of time. A moving picture (`film.rs`) paints the place once and the moving parts for each frame, and keeps only the dots that changed; its words are drawn from the app's own typeface.

## Adding a scene

A scene is a few lines in `worlds/harbour/scenes/`: what it needs, its title, caption and clue in three languages, what it follows from, what it leaves behind for good, and its moves, one after another. The tests refuse one that nobody can reach, that overlaps another, that talks too much, or that leaves somebody missing.
