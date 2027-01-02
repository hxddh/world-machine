# Changelog

Releases live on the [Releases page](https://github.com/hxddh/world-machine/releases). `0.2.0` is the first release intended to be usable without reading the repository; the `v0.1.0-pre.N` tags below were its pre-releases.

## v4.3.0 (2027-01-02)

Twelve more pages for the album, a livelier harbour between turns, and a way to keep a harbour for good.

- **Twelve more scenes (176 in all).** New chain-driven pages for the cannon, goat, seesaw, beehive, clock and soup pot—including *Low flight* (goat and balloons), *Parachute* (cannon and umbrella), and *Over-announced* (cannon and bell)—in Chinese, English and Japanese.
- **A livelier harbour.** Residents stroll over to admire unlocked story landmarks while you think, with subtle seasonal touches. Story marks that used to overlap on the lighthouse (`glass` and `mate`) now stand side by side. When you hold something over a spot, whoever looks up distinguishes an unseen scene (`Idea`) from an ordinary reaction (`Wonder`).
- **A gentler late game.** Once thirty or fewer scenes remain unseen, the tide gently favours pairs that can finish what is already on the quay—bringing full-album completion across 12 measured seeds from 270–430 days down to a median of 215 days (70 days for the last 20 scenes), while keeping early variety and random quiet days at 2.5%.
- **Harbour postcard & portable saves.** Both the desktop app and the web page can now save a panoramic PNG postcard of the whole harbour from the album, and export or import a portable `.world` save from Settings.
- **Clues and words.** Twelve missing spot hints were restored, Japanese counters and Chinese/Japanese phrasing were cleaned up, and `trunk` witnesses now react properly.

Put right:

- **No crash on full-board invites or degenerate viewports.** A 20-item full-board invite is refused cleanly and full-board chains terminate without stack overflow; `0×0` / `NaN` window sizes and narrow album layouts stay finite.
- **Cleaner friend visits.** A visitor's turn now rebuilds cleanly from the original invite, returning home restores `Phase::Done` without skipping your day, and album/repeat shortcuts are blocked while visiting.
- **Sound determinism and reliability.** `world-sound` now renders bit-identically regardless of audio callback buffer size (256 vs 441 frames `max_diff = 0.0`), eliminates release clicks, plays the opening music on the last night (`t == 0.0`), reuses a single synth worker thread, and recovers after audio device disconnects. Added an offline audition sheet (`cargo run --release -p world-sound --example audition`) for listening by ear.
- **Safer saves, updates and web sync.** Atomic save backups no longer have a delete-before-rename window; `settings.json` falls back to `.before`; corrupted compressed web saves are put aside instead of silently dropped; cross-tab reload stays on a finished day without advancing or crashing; update checks enforce the repository URL prefix and macOS architecture; `scripts/install.sh` defaults to stable releases and checks architecture before replacing an app; Windows packaging stamps the build commit and preserves `-pre.N` labels.
- **Kernel & rendering polish.** `world-core` validates event IDs and causal provenance on history replay; `world-paint` closes paths cleanly and guards `NaN`; hidden actors' strings are filtered out of album photographs; desktop language choices render in their own typefaces; English curly-apostrophe contractions stay whole when wrapping.

**A harbour from 4.2 opens here and goes on.**

**Not done, and not measured.** As for 4.2: the app has been run automatically in Linux GPUI windows and headless Chrome, not yet by hand on a Mac, Windows PC or real telephone; the sound has been measured and rendered to an audition sheet but not yet listened to by a person; no native reader has gone over the three languages; and the builds are not signed or notarized. See [known issues](docs/KNOWN_ISSUES.md).

## v4.2.0 (2026-12-29)

Nothing new to do. Everything there was, done with more care.

- **Faces.** People are surprised, puzzled, cross, delighted and sorry, with their eyes, brows and mouths, the four with beards too. Their eyes follow what is in your hand. When something happens, whoever is near turns to see it. At night their faces catch the light of the nearest lamp.
- **Photographs.** All 164 are framed again: nearer, on whoever it is about, with nobody cut in half at the edge. On a telephone the harbour is larger and there is less sky over it.
- **A lighter album.** Pages come newest first, and larger. What you have not seen is a list of shapes and rumours after them, and what comes later still is one line. After a day that came to a scene you are told its title and its one sentence, and no more. Panels come and go softly.
- **Words.** Every line has been gone over again in the three languages. Clues that gave the ending away no longer do.
- **Smaller.** A harbour of a year is a save of under 40 KB. It was between 0.9 and 3.7 MB, and it grew for ever. About 3,000 lines the game did not use are gone from under it.

Put right:

- Two windows of the web page, or two copies of the app, no longer undo each other's days.
- A save that cannot be read is put aside in a browser too. Where nothing can be kept, the page says so.
- On a telephone the first day is heard as well.
- A friend's link works with words around it, and one that is cut short says so. It opens even with the album or the settings in the way.
- *Watch again* is only there when it would do something. *Link copied* does not outstay its day.
- The keyboard stays inside an open panel, and goes back to where it was.
- The app opens where its window was left however it was closed.

**A harbour from 4.1 does not open here.** It is put aside, and a new one begins.

**Not done, and not measured.** As for 4.1: nobody has played it but the machine that built it, it has not been run by hand on a Mac, a Windows PC or a real telephone, the sound has not been listened to, no native reader has gone over the three languages, and the builds are not signed or notarized. See [known issues](docs/KNOWN_ISSUES.md).

## v4.1.0 (2026-12-29)

Look before you let go.

- **Somebody looks up.** Hold a thing over a spot, and whoever would be the first to do something about it turns to it. Who, and no more than that: what they do, and what comes of it, is still for afterwards.
- **Less carrying, more mischief.** Being carried off and being pushed along used to be six links in ten; now they are two in ten. Instead people deal with a thing where it is. They sleep in the bed and bathe in the tub, wherever those are. Leo sits on whatever is making the noise. Evan mends what has fallen, and what has not. Sofia paints whoever is nearest. Mia throws the cake. The goat eats more, runs further, and is sent away more often, and the bees do not wait to be asked.
- **It ends on somebody's face.** A day that comes to no scene used to stop at its last link. Now everybody near looks at what it has come to, and one of them says so.
- **It stays where you put it.** Three things fit in most places, not two, and more than half the time what you put down is still there in the evening.

**Gone:** your longest run. It is in the nature of a day here to be short, and counting made the short ones look like failures. How long today went on is still told, and a friend can still try to do better.

Also: the photographs in the album no longer have a faint line along the edge of the quay.

A script that puts anything anywhere, in eight harbours for 180 days each, sets off 2.6 things a day on average; by the same measure it was about 4 in 4.0. Nothing at all happens on 3 days in a hundred. Its longest runs are shorter as well, and so is the watching: 13 seconds a day. A script that goes after new pages fills the album in 270 to 430 days, which is slower than in 4.0.

**Not done, and not measured.** As for 4.0: nobody has played it but the machine that built it, it has not been run by hand on a Mac, a Windows PC or a real telephone, the sound has not been listened to, no native reader has gone over the three languages, and the builds are not signed or notarized. See [known issues](docs/KNOWN_ISSUES.md).

## v4.0.0 (2026-12-28)

Put one thing down, and the whole harbour sets off.

- **One thing leads to another.** What you put down used to bring one scene, or nothing. Now it is only the beginning. The gull steals the jam and drops it on the bed; Sofia carries the mirror to the lighthouse, and that pushes the drum down the quay, and the drum wakes Jonas. Three rules make all of it: things have tempers, everyone cares for one or two kinds of thing, and nobody and nothing acts twice in a day. So it always stops, and with a little thought you can see some of it coming.
- **The scenes are what it can come to.** All 164 are still here, and each is a page of the album. They happen when a run brings the right things together, and the picture follows it there.
- **Today again.** The same morning, the same three things: begin somewhere else. What you have seen stays in the album. The corner keeps your longest run.
- **Your turn.** A day can be sent to a friend as a link. They see what you set off, then have the same morning themselves, once, and can send theirs back. There is no server, no account and no list of who is best.
- **A place for everything.** Any thing can go anywhere. A full place moves something on, which is half the fun. After a week the tide takes a thing back.
- **Seasons turn by themselves,** every fourteen days, and nothing stops for them.

**Gone:** the thoughts over people's heads and carrying things to whoever was thinking of them; stories with only one of two endings, both of which can now be seen; giving things back to the sea; the season's and the year's picture; the bottle.

**A harbour from 3.x does not open here.** On a computer its file is put aside, and 3.4 still opens it. In a browser the harbour begins again.

A script that puts anything anywhere for a year, in eight harbours, sets off 4.4 things a day on average. Nothing at all happens on 2 days in a hundred. Its longest runs are of 15 to 20, and it sees 27 pages of the album in the first four weeks. A script that goes after new pages fills the album in about 180 days.

**Not done, and not measured.** Nobody has played it but the machine that built it, it has not been run by hand on a Mac, a Windows PC or a real telephone, the sound has not been listened to, no native reader has gone over the three languages, and the builds are not signed or notarized. See [known issues](docs/KNOWN_ISSUES.md).

## v3.4.0 (2026-12-27)

A link shows the scene you wanted to show.

- **Open it, and it plays.** A page put in the sea used to bring a friend only its thing. Now the link shows them the scene itself, where it happened and in its season, with what it says under it. Then their own tide brings the thing, and they play on. It is not a page of their album: that they have to come to themselves. Links made by 3.3 only open the game.
- **A picture beside the link,** in the apps that show one.
- **On the home screen.** The web page can be put on a telephone's home screen and opens there like an app. Once opened, it needs no connection. The settings say how, and nothing else does.
- **Fewer days when nothing comes of it.** The tide chooses from everything there is, not from sixteen things a season, and favours what does something in more places. Somebody who puts anything anywhere now has a quiet day 1, 6, 15 and 27 times in a hundred in the four seasons of the first year; it was 13, 18, 25 and 33. In the later seasons this has a price: more of what comes does the same wherever it is put.

A harbour from 3.2 or 3.3 opens here and goes on.

**Not done, and not measured.** As for 3.3: nobody has played it but the machine that built it, it has not been run by hand on a Mac, a Windows PC or a real telephone, the home screen has not been tried on one, the sound has not been listened to, no native reader has gone over the three languages, and the builds are not signed or notarized. See [known issues](docs/KNOWN_ISSUES.md).

## v3.3.0 (2026-12-27)

Your harbour is not the same as anybody else's, and you can send them something from it.

- **Two endings.** Eight of the stories now end one way or the other, and where you put the thing decides which. The scarecrow comes home with a family, or, if it comes ashore on the beach, with a palm tree. Whichever it is leaves something for good, and the other never happens in that harbour. The page says where it would have gone otherwise. The album still has 156 pages, one for the two endings of a story, and is full with either.
- **What people hope for comes true.** In 3.2 somebody could go on wishing for a lantern when no lantern would have done any good. Now nobody hopes for what cannot happen that day, and someone who needs two things thinks of both.
- **Put it in the sea.** A page of the album can be sent to a friend as a link. When they open it, the thing it is about is among the three the tide brings them, with a small bottle beside it. The link carries the name of the thing and nothing else, and it opens in a browser.
- **A closer look on a telephone.** Most scenes are shown about a third larger on a screen held upright.
- **Moving pictures say where they are from.**

A script that takes whatever is wished for to whoever wishes for it got nothing for it 36 times in a hundred in 3.2. Now it is 13, each time because it has only brought the first of two things. After eight seasons two harbours played by the script share about seven tenths of what stays in them, where in 3.2 they came to share all of it.

A harbour from 3.2 opens here and goes on.

**Not done, and not measured.** As for 3.2: nobody has played it but the machine that built it, it has not been run by hand on a Mac, a Windows PC or a real telephone, the sound has not been listened to, no native reader has gone over the three languages, and the builds are not signed or notarized. See [known issues](docs/KNOWN_ISSUES.md).

## v3.2.0 (2026-12-26)

What happens is no longer over the next day, the harbour opens with a click, and it has an ending.

**What happens**

- **Stories.** 156 scenes, and a hundred of them belong to 25 stories of two to seven parts. Noah finds a letter from another harbour master and signs his reply with his full rank. Jonas practises what he wants to say to Mara, and all eleven times it turns out to be about fish. The next part waits at least a night.
- **What stays.** A story leaves something behind for good: a table outside the bakery, a shop run by a crab, a kite on a roof, a light across the bay, a house drawn in chalk that people duck to enter. After a year no two harbours look alike.
- **What people hope for.** Now and then somebody has a thing on their mind, and it shows over their head. Nothing asks you to do anything about it. Leave that thing in the wrong place, though, and they come and carry it to the right one, so someone who puts things down anywhere comes across the stories too.
- **A closer look.** The view moves in on a scene while it plays, and out again when it is over. With motion reduced in the system's settings it stays where it is.
- **A year.** After four seasons everyone stands together for a picture of the harbour as you left it. Then play on, or start over.
- **An ending.** When the album is full, nobody goes home that night. Then you take the last picture. You can stay on after it, or start over.
- **A second year worth having.** While there is anything left to see, one of the three things the tide brings leads to it. And after a year in the harbour, anyone will carry a thing to where it belongs, not only those who had set their hearts on it.
- **Clues.** A page you have not seen says something about what might happen on it, in place of "in the right place". What follows from something you have not seen says nothing.
- **Fewer, better.** Twenty of the 3.0 scenes are gone, and 56 are new.
- **A new icon.** The gull, in its hat.
- People who walk behind the big tree are behind it.

**Where it goes**

- **In a browser.** The whole game is also a web page, for a telephone as much as for a computer: on a narrow screen you see a part of the quay and drag it along. It is the same game, drawn from the same strokes and decided by the same code, about 1.5 MB to open. Its harbour is kept in that browser, apart from the app's.
- **Send a scene to someone.** Any page of the album can be saved as a moving picture, a GIF with its title and its line under it, usually under half a megabyte.

Played for 40 years by a script that puts things down anywhere, a year shows about 85 scenes and the end of about 13 of the 25 stories, with four days in the first season and ten in the last on which nothing new comes of it. One that looks at who is interested first sees about 105 scenes and as many endings, with one to three such days in a season.

One that looks at the clues filled the album in the second year in twelve harbours out of twelve, on day 168 to 184, with about three quiet days in that year's first season and twelve in its second. One that puts things down anywhere filled it on day 210 to 307 in most, and in one of twelve had not after three years.

**There is no 3.1.** It was finished but never released, and all of it is here.

**A harbour from 3.0** does not open here; it is set aside in the save folder, and [`v3.0.0`](https://github.com/hxddh/world-machine/releases/tag/v3.0.0) still opens it.

**Not done, and not measured.** Nobody has played it but the machine that built it, and nobody has said whether the stories are funny; it has not been run by hand on a Mac or a Windows PC; the web page has been played by a script in Chrome, at the sizes of a computer and of a telephone held both ways, but not on a real telephone, nor in Safari or Firefox; the sound has not been listened to; no native reader has gone over the three languages; and the builds are not signed or notarized. See [known issues](docs/KNOWN_ISSUES.md).

## v3.0.0 (2026-12-26)

A new game. The town simulation is gone, and what is left is one thing to do each day.

> Every day the tide brings three things. Put one somewhere, and see who comes and what happens.

- **One screen.** The whole harbour is in the window: a pub, a tall house, a bakery, a pier, a beach and a lighthouse, eight people and a gull. Drag a thing to one of seven places, or use the keyboard.
- **120 scenes.** What happens depends on the thing, the place, and what already stands nearby. Scenes are acted, most in about ten seconds, with hardly a word: two people who are not speaking share a bench, a goat eats a chess piece, something large surfaces to sing along.
- **An album.** Each scene you see is a page with its photograph, and says which days made it happen. A page you have not seen shows the shape of what it takes. Any page can be watched again or saved as a picture.
- **Seasons.** A season is 28 days and ends with a picture of the harbour as you left it. The four seasons look different, and each brings its own things.
- **Sound.** Everyone babbles in a voice of their own, every thing has its noise, and the music and the sea follow the hour.
- **Drawn as one hand.** Everything on screen is drawn by the app itself, in flat shapes with one light, at any window size.

**What is gone.** The question cards, the morning letter, the harbour fund and its gauges, talking to people, the optional AI voice, marriages and ageing, the three years of works, letters and chapters, the notebook, the pattern editor, World codes, World Packs, the free demo, and Pocket Universe's code. The app no longer asks for a key or opens `.world` files.

**Your old Worlds** do not open in 3.0. Their files are not touched, and [`v2.1.0`](https://github.com/hxddh/world-machine/releases/tag/v2.1.0) still opens those it made.

**Not done, and not measured.** Nobody has played it but the machine that built it; it has not been run by hand on a Mac or a Windows PC; the sound has not been listened to; no native reader has gone over the three languages; and the builds are not signed or notarized. See [known issues](docs/KNOWN_ISSUES.md).

## v2.1.0 (2026-12-25)

What you decide has weight, and what comes back to you is written, not assembled.

**What happens**

- **A yes costs something.** The harbour fund pays for the upkeep of the quay every week, more for every work the harbour has built. When it falls short, weeds come up between the stones, and after some weeks of it everyone has to put something in. The fund keeps back the boat's wages, whatever you say yes to.
- **People have only so many evenings.** Paying for a part of a work buys its timber; people still build it, and turning out together instead of paying tires them more. Worn out, they say so, and the answer has to wait.
- **So does a no.** Someone let down again and again takes work on the mainland for some weeks, and the rest do their share. Nobody volunteers for a town in low spirits.
- **The panel.** *Harbour fund*, *Hands free* and *Spirits*. *In work* is shown only while someone is out of work, and the money in everyone's pockets, which never said anything, is gone.

Played for 400 days by a script that always says yes, one that always says the last thing offered, and one that never answers, the harbour ends with about 20, 19 and 8 works, 150, 1,130 and 95 in the fund, and 0, 30 and 88 days of low spirits. In 2.0 the panel read the same for all three.

**What you read**

- **Letters.** Over three hundred, each written for one thing that happened or one answer of yours, by the person it happened to. A letter goes out once, at least a week after the last, and nobody writes when they have nothing to tell. They quote no buttons, and none is a list of who fell out with whom.
- **Chapters.** Two to four sentences about what mattered, told in order, each written for its event. Chapters no longer list relationships, and a way of telling something does not come round again in a later chapter.

**What you see**

- **Sharp from the first moment.** Beginning a day no longer shows a soft picture for some seconds with a dark line down it: the look the day begins in is painted while its card is up.
- **A town of streets.** Buildings stand along two streets with room between them, no door is hidden, and a town three years old can be read. Trees are no longer cut by the terrace, and houses keep clear of scaffolds.
- **The quay and the night.** The paving has courses, crossings, drains and worn paths. An overcast night is dark, and a clear one has stars.
- **The title** opens on its sky, not on black.

**What is no longer here**

- **A World opens only in the version that made it.** 2.1 does not open Worlds from 2.0 or earlier. It says so and never touches their files, and the release that made one still opens it. A World Pack you installed yourself has to be opened again.
- **World Machine is Tiny Society alone.** Pocket Universe is not in the app any more; `v2.0.0` still opens its Worlds. New World starts a harbour at once.
- **The Mac app is for Apple silicon.** `v2.0.0` is the last release for Intel Macs, and it may still offer them later ones, which will not open there.

**Not done, and not measured.** These were left out of this release knowingly:

- It has not run on a real Mac or a real Windows PC, and the builds are still not notarized or signed ([INSTALL](docs/INSTALL.md)).
- Nobody outside has played it.
- The letters, the chapters and all the Chinese and Japanese were written by a model and checked by tests. No native reader has read them.
- On a slow computer, opening a World shows a soft picture for about three seconds before it sharpens, as in 2.0, and so can a move of the camera.
- An old harbour is still crowded in a window much narrower than 1,100 px, and some things on the quay overlap.

## v2.0.0 (2026-12-24)

The harbour redrawn, its people given stories, and what you make given more ways to be yours. It is one release, planned in the review of 1.1.0. A World from `v1.0.0` or `v1.1.0` opens and plays on; the file as it was is kept beside it.

**What you see**

- **The harbour's stage.** The town climbs a hill behind the street, with the sea to the horizon beside it. Two paved streets, with greens, planted beds and steps between them, come down to a stone sea wall, and their lights lie on the water. Dawn, day, dusk and night are each lit their own way, and buildings cast a shadow of their own shape. The view at rest is wider: people stand about 80 px tall, not 120 to 160, so the place is the picture.
- **People.** Everyone is drawn on a jointed rig: about five heads tall, with knees, elbows and hands that go where they are needed, and the ink edge and shaded side the buildings have. They stand with their hands in their pockets or behind their backs, walk with feet that plant, sit with their legs over the bench, and an elder leans on the cane. Their own hair, hats, aprons and beards are kept. Portraits are the same people. Penguins stay as they were.
- **Buildings.** The lighthouse, bakery, school and pub are redrawn, and with them about twenty of the harbour's works: the tea rooms, bookshop, surgery, cheese shop, gallery, reading room, village hall, lifeboat station, chapel, lofts and more. Windows have frames, sills and the sky in them, roofs have courses, doors have panels, walls have a foot. The rest of the library shares those parts.
- **The interface.** Three kinds of paper in place of cards: a letter, speech, and the notebook. Its own open typefaces come with the app for English, Chinese and Japanese, so it reads the same on every computer. Four controls at rest, everything else under **More**. Icons are one hand, drawn as strokes. No progress bars.
- **Reading.** The smallest labels are darker by day and lighter in the dark appearance: 4.5:1 or more on every ground (they were 3.1 to 4.5).

**What happens**

- **Eight stories.** Each of the eight main residents has a story of their own over many days, with choices that change how it ends, what stands in the harbour after, and what they say of it.
- **Five dilemmas.** Once a season or so the whole harbour has to give something up, and no answer is free.
- **Up to three days a sitting** (it was one), each ended by you. A month away is still no more than a day away.
- **Making.** What you built can be turned round, painted and, if it is a house or a shop, built on to. Someone may take to a place you arranged, say so, and be found there.

**Underneath**

- **Saves.** Tiny Society is `2.0.0` and takes over `1.0.0` saves: every old event is kept as it was recorded, one event says the World was upgraded, and the old file is kept for good as `<name>.world.1.0.0.bak`, which 1.1 still opens. 1.1 refuses the upgraded World as newer. The State each release left its save in is on record and checked, so a change to a Pack's seed can no longer alter old Worlds unseen. Reload no longer drops a turn the disk would not take.
- **World codes.** A visitor's harbour is laid out as its owner's: the order works were finished in is kept in the World. It was read from the history, which a code carries only a season of, so a work could stand somewhere else for a visitor.
- **Updates.** An update is offered only when it has a package for this system: 1.1.0 was published for macOS alone, and Windows players were told of it. A stable release can no longer be published without its Windows package. Whoever tries a pre-release is told of the release it became.
- **Memory.** A World's history takes about half the memory it did: the names its events repeat are held once, and the file's writer keeps only the text it has yet to pack.
- **Settings.** A damaged settings file, or a later app's, is set aside whole and settings start again, rather than every change being refused from then on.
- **Install World Pack…** is gone from the menus: there is nothing to install with it yet.
- **Dependencies.** `serde_json` 1.0.157, for three advisories published after 1.1.0.

**Not done, and not measured.** These were left out of this release knowingly:

- The Mac build is not notarized and the Windows build is not signed: both systems warn at the first launch ([INSTALL](docs/INSTALL.md)).
- It has not run on a real Mac or a real Windows PC. Frame times, memory, sound and VoiceOver were checked only on Linux or not at all.
- The eight main residents are drawn in code. An illustrator's versions are still to come.
- The stories and every line of Chinese and Japanese were written by a model and checked by tests. No Chinese or Japanese writer has read them.
- Nobody outside has played it: the plan's test with five strangers over five days was not held, and neither was the one that hides names to see whether each voice can be told.
- Pocket Universe has the new people, light and interface, not a new scene of its own.

## v1.1.0 (2026-11-28)

What an adversarial read of 1.0 found, each confirmed by a test that failed first, and the morning and the night made to show what they say. Saves from `v1.0.0` open, replay and play on as they are; no Pack, Action, payload or file format changed, so no version was bumped, and `v1.1.0-harbour.world` and `v1.1.0-maple.world` join the release saves. The review lists what was refuted as well.

- **A hostile World file or World code can no longer crash the app.** The compact archive reader recursed once per bracket, so a payload nested a few hundred thousand deep (a kilobyte or two of deflated text, under every size bound) overflowed the stack and aborted the whole process when it was opened or a code was pasted. Nesting past 100 now goes to the general reader, whose JSON parser refuses it as damaged. A randomly damaged code corpus is tested too.
- **Windows.**
  - A double-clicked `.world`, `.worldcode` or `.worldpack` opens. 1.0 read the `C:\Users\…` path Explorer passes as a URL with the scheme `c`, and refused every one.
  - The installer registers `.worldpack` too.
  - World voice and its judge run Windows' own `curl.exe` (1.0 ran `/usr/bin/curl` everywhere, so they were silent on Windows). The request's temporary file is escaped in `curl`'s configuration, where `\U` in `C:\Users` was read as an escape. No console window flashes up for `curl` or Pi.
  - Pocket Universe's Pack refuses a key that is not one, as the app does, before it reaches `curl`'s configuration.
- **Saves, under what real disks do.**
  - The day backup is stamped with when it was kept. `fs::copy` keeps the file's own time on macOS and Windows, so a World last saved days ago was kept as a day backup that already looked old, and the second save of the sitting replaced it with the first.
  - Backups copied on disks without hard links are synced before they replace a good one.
  - Every rename of a save, a backup, an export, a restore or a removal is tried again while Windows' indexer or antivirus holds the file, not just the last one.
  - Removing a World moves its backups first and the World last, so a removal that fails part way leaves the World where it was, rather than leaving its backups behind for a later World of the same name.
  - A restore that cannot put the damaged file back says where it is.
  - Import takes the World's lock before it looks whether the name is free.
  - Temporary files a crashed run left beside the Worlds are cleared an hour on.
  - The folders are synced after Save As, an export over a file, and a removal.
- **The morning and the night.**
  - "Begin the day" takes the camera to what was looked after overnight, which glows a moment: the morning shows what it tells.
  - The label is "Looked after overnight", and the line no longer opens with "Overnight, " every morning, in all three languages. This is the window's reading; the line each World records is unchanged.
  - The morning card says which day it is, and Goodnight "The end of Day 6" (the day just lived, as the HUD tells it once the World sleeps), where the HUD is hidden.
  - Goodnight darkens the day's own sky through a warm dusk into the night, instead of cutting from noon to 23:00. Reduce Motion cuts as before.
  - A thing's lit glass shines after dusk as the spine's lamps do: the lamp at the end of the new pier was unlit while every other lamp glowed.
  - At 200% text in Japanese, Goodnight's "まだ起きている" button stuck out past the card's edge; its buttons (and the design card's) now wrap onto the paper, and the card keeps to the window as the morning's does, its words scrolling.
- **Less to ship.** Tiny Society, which the app runs itself, is no longer built, signed and shipped as a Pack nothing reads (macOS, the demo and Windows); New still features it, with no file. The demo ships no Pack at all. Pocket Universe's Pack is signed on Windows with the app when a certificate is set. The never-packaged Swift `fm-helper` and its unread code are gone.
- **Off an unmaintained crate.** The app read the local clock (the sky, the midnight a new sitting waits for, a photo's name) through `chrono`, which RustSec marked unmaintained on the day of this release (RUSTSEC-2026-0543); it now reads it through `jiff`. gpui still brings `chrono` in, which `deny.toml` leaves to gpui to replace. `heapless` and `url`, flagged the same day, are bumped.
- **Words that had drifted:** `RUNTIME.md` and the README said both Worlds were installed Packs and Pocket Universe the start; `ARCHITECTURE.md` drew `world-gpui` on `world-core` and three crates as "future"; the store page's English heading, every language's demo line and the Chinese and Japanese clock still described v0.29.

**Looked at and not done:** Photo, postcards and moment strips still copy the screen with the system's own tools (see [KNOWN_ISSUES](docs/KNOWN_ISSUES.md)), and homes and works still open nothing when clicked. Nothing here has run on a real Mac or Windows PC, and the Chinese and Japanese still want a native reader.

## v1.0.0 (2026-11-14)

The first stable 1.0, after `v1.0.0-pre.1` (2026-10-31). It is what a review of the pre-release found standing between it and a stranger using it: a World that could freeze or die mid-turn, things only the Mac's menu bar could reach, saves that failed on ordinary disks, and words and layouts that broke for new players and at large text. Saves from `v1.0.0-pre.1` open as they are; nothing in a World file, a Pack or an Action changed.

- **Tiny Society runs inside the app.** The World compiled into the app always wins over its bundled Pack, which is no longer installed, tested or launched. A turn is a function call, not three round trips to a child process with a 5-second limit each, so a slow or stopped Pack can no longer freeze the window for up to 15 s or leave the World dead. There is no "Preparing… for its first launch" wait before New, and Home no longer hashes the Pack program on every redraw.
- **Pocket Universe** stays a bundled Pack: its Worlds open, but New no longer offers it, as it is not part of 1.0. If its program stops mid-turn, the World says so in plain words and how to go on (**Reload from Disk**), and its narrator gives up within the host's limit instead of being stopped with the World.
- **A menu on every platform.** The in-window menu now has **My Worlds**, **Import World…**, **Install World Pack…** and **Reload from Disk**, none of which needed anything but the Mac's menu bar before. A file named on the command line opens, and the Windows installer registers `.world` and `.worldcode`, so a double-click opens them.
- **Saves.**
  - Save As and Export work on disks without hard links (FAT, exFAT, many network and cloud folders).
  - A file the save dialog already agreed to replace is replaced, rather than refused as existing; a name the app had to give a `.world` ending never replaces anything.
  - An empty or zeroed World file, as a crash or a sync leaves, is damaged and offered back from its backup, never called "from a preview version".
  - A day backup (`<name>.world.day.bak`) that a bad save cannot overwrite, beside the `.bak` of the save before.
  - The folder is synced after a save; temporary names never collide with a crashed run's; a rename blocked for a moment on Windows is tried again.
  - World names keep any script ("港町"), "St. Ives" keeps its dot, `.WORLD` imports, and names Windows keeps for devices are refused.
  - Home reads each World's summary from the start of its file after a turn, not its whole history.
- **For a new player.**
  - Help explains the day: the morning, today's choice, talking, favours, making things, letting the day pass, Goodnight and Play freely, with this keyboard's shortcuts. The favour pill ("Find Sofia") says what it asks.
  - The title screen tells the same day as My Worlds and the World's window, and Home never shows a Pack's id.
  - "Today is yours" while a World's day is open (was "Waits for you"); the day-passing card's button says what it does (was "Choose").
  - Pack messages say "Checking that it works…" and "could not be loaded", not "durable round-trip" and "Registry rebuild".
- **Making things.** Choosing a thing in the Make panel no longer builds it at once on whatever stood behind the tile: it asks for a spot, and stands where you click.
- **At large text.** Settings, the title screen and the World's toolbar grow with the text: switches, glyphs and pills are sized in rems, volume rows wrap instead of squeezing, the title page scrolls instead of overlapping, and chips never break ("10 / 0%").
- **Input methods.** Enter and Escape in the talk box belong to a Chinese or Japanese input method while it is composing.
- **Failing in plain words, and recovering.**
  - A sound device that goes away (headphones, Bluetooth, a new default output) no longer silences the session; the output reopens with the next sound, and opening it never holds the window.
  - Photo and moment strips say when they could not be saved.
  - The save-failure dialogs are translated.
  - Settings no longer starts a process on every redraw to read macOS's accessibility settings.

**Still not done**, as in `v1.0.0-pre.1` below: nothing is signed or notarized; there is no Steam build; nothing has been measured on a real device or played by a stranger; Chinese and Japanese have not been read by native speakers. A turn still runs on the window's thread; now that it is a function call it takes milliseconds, not a round trip. See [KNOWN_ISSUES](docs/KNOWN_ISSUES.md).

## v1.0.0-pre.1 (2026-10-31)

**Worlds from the v0.x previews do not open.** 1.0 starts its own save format, by the owner's decision (v0.30 review). A World, World code or save from any v0.x release is refused whole with "This World is from a preview version and can't be opened." Home lists it with that reason, and the file is left exactly as it was. Start a new World. From 1.0 on, the save contract holds:
- World files are schema 2, the archive is `format_version` 3 (4 in the compact encoding files are written in), World codes are `wm3:`, and Tiny Society and Pocket Universe are both `1.0.0`.
- A save from a newer World Machine or a newer Pack is refused before anything opens ("This World was saved by a newer World Machine. Update to open it.") and is never written over.
- A World that fails to load for any other reason offers **Restore the last good save** from its `.bak`, and keeps the damaged file beside it.
- A Pack's version is bumped whenever an Action, a System or a payload changes, and every later release opens every release's saves.
- The sitting ledger is host metadata in the World file, never an event or state, so a World that is moved, synced, saved as a new file, exported or imported keeps its sittings.
- The v0.20–v0.27 fixtures, the continuation, replay and replayed-state digests and the compatibility tests are gone. Determinism is tested on fresh Worlds of every place: their recorded events rebuild the very World, snapshot and snapshot JSON that was played.

This release is the plan from the v0.30 review, "A finished harbour", in seven slices. Tiny Society is the product; Pocket Universe stays in the build, unmarketed. In short:
- **Shipped:** a clean base (P0), the first hour (P1), time that respects the player (P2), verbs with feel and a role (P3), talk and words without AI (P4), the product shell and the demo (P6), and the nightly soak (P7).
- **The look (P5),** code side: lit dusk, a palette per place, joined ground, passers-by, a quiet interface, no unpainted frame. Art sign-off on a real screen is still to come.
- **Not yet:** see the end of this entry. Nothing is signed or on Steam, and nothing has been measured on a real device or with a real person.

- **P0. A clean base.**
  - The three nightly failures since v0.30 are fixed in the code, with no bar changed:
    - a three-year World code was 51,492 characters (bar 50,000); a person's year of days is now one note, and the code is 49,933;
    - letters partly English in Chinese and Japanese;
    - slow Pocket Universe turns. A turn now runs 37–42% fewer instructions than v0.30.0 (Ares 609M → 386M, Icebridge 662M → 432M, Maple Street 652M → 378M).
  - No v0.x compatibility: old fixtures, digests, tests, old-format readers, the observer's catch-up API and the unused `world-compare` crate (1,650 lines) are gone.
  - The 1.0 save contract and the ledger in the World file, as above.
  - The four giant files are split into modules, as pure moves:
    - `world_window.rs`, 7,410 lines, to a root of 800;
    - the desktop `main.rs`, 5,081 lines, to under 400;
    - the conversation System's `lib.rs`, 5,948 lines, to 1,453;
    - the lives System's `lib.rs`, 5,455 lines, to 1,134.

    A file-size ratchet holds them: a recorded file may only shrink, and no other may pass 3,000 lines.
  - **CI.** Each change now runs once, where every push to a PR used to run twice at 30–32 minutes. A lint job runs beside five test shards. The four slow tile-painter picture bars move to the nightly, and a quick release-shots run checks PRs that touch the window. Local shard timings put it at 10–13 minutes; that was not measured on GitHub.
  - **Releases wait for the nightly.** A release builds and publishes only from a commit the nightly passed on. A red scheduled night opens an issue, and the next green night closes it.
  - `NEXT_TASK.md` and the stale roadmap are gone, and the old reviews moved to `docs/archive/`.
- **P1. The first hour.**
  - **A title screen.** The town at dusk, "A small harbour that grows a day at a time", and Continue, New World, Settings and My Worlds, walked with the arrows and chosen with Enter. A first launch offers New first and no longer opens a World by itself.
  - **An in-window app menu on every platform:** Settings, About, Save As, the World codes, Help and Quit, with Ctrl+, and Ctrl+Q off a Mac. Help is a new in-app page.
  - **The friction list:**
    - no first-day soft lock in any place: the free thing has a Later button, and Enter puts it away;
    - Enter presses "Begin the day" and "Goodnight";
    - what you place stands where you clicked, and a later build never moves it;
    - the parcel answers a click;
    - the "saved" word is never hidden;
    - plain words for failed dialogs instead of "ZBus Error", with Documents/World Machine as a fallback;
    - Home tells the day said goodnight to, not the next;
    - a morning letter asks nothing of the day, so it never names someone other than the day's favour.
  - **The first session is designed.** A new harbour's first sitting is six World days, then Goodnight:
    - day 1: the hello, the first request, and a build going up;
    - days 2–6: each opens on its morning, with a letter, a find, the build looked after and the day's question;
    - day 5: Spring Clean.

    It takes about 26 minutes at the intended pace (bar 20 to 40), played by a test through the host's sitting ledger.
  - **Report** sits only under a line the AI voice wrote, never under a built-in one.
  - **A stale-copy pass** in three languages:
    - no Mac words off a Mac;
    - no old clock, and nothing about time passing while you are away;
    - the AI voice described as experimental and off unless turned on.

    A test scans every string and catalog line for these.
- **P2. Time that respects the player.**
  - **The evening is yours.** Goodnight has "Not yet": the place stays open, and nothing passes a day until you say Goodnight. Nothing says Goodnight on a clock.
  - **Play freely** (Settings, off by default): Goodnight offers "Sleep now", and the next sitting begins at once with its morning.
  - **Asleep is not locked.** The drawer, the story, letters, finds, the Book, photos, postcards and the strip stay open over the town at night. Only passing a day waits.
  - The title bar and Home say what is true: "Waits for you", "Asleep · a new day in N h", or "Play freely".
- **P3. Verbs with feel, and a role.**
  - **Works rise over days.** A work is marked out, framed, nearly done, then finished. Each stage is a recorded `work_rose` Event caused by the one before, back to the deed. The first build takes two days, and the pier's new section and the point lamp rise from a site over three. New drawings show the site and the nearly built work, and scaffolding is sized to what it is round.
  - **Residents lend a hand.** A crew works at the site and someone carries a load over first thing. Within two days someone sits on the bench you put down or waters the flower boxes.
  - **A role:** the player is the harbour's new keeper of the Book, said from Leo's hello on.
  - **The Book** has a title page and the year's arc to fill: Spring Clean, the Midsummer Fair, the autumn gale and the Winter Lights. Each page is a recorded Event. The year closes with a chapter of credits: every resident the year names, with what they did, and the player's deeds last. Play goes on into year two.
  - **Long-term goals,** counted from recorded deeds alone and shown in the drawer as "n of m":
    - two town projects, the lighthouse and the school roof;
    - the book of finds and the almanac;
    - eight residents' hearts of five beats each.
  - **24 achievements** in `data/achievements.toml`, mapped onto the Book, with Steam ids and names in three languages. They are worked out from a World alone, so a replayed World unlocks the same ones. Nothing is wired to Steam yet.
- **P4. Talk and words without AI.**
  - **Talk never says "I don't understand".** With the AI voice off, residents answer from what they know:
    - where someone is, and who they are;
    - what happened lately;
    - how the place's works are going, including a work asked about by name;
    - their letter, and the festival.

    Anything else gets an in-character deflection that offers three things to ask, drawn from the resident's own facts. The three are recorded on the spoken Event, so replay never matches again. They stand as chips under the talk after every answer, so typing is never needed. A test talks to residents of both Packs in English, Chinese and Japanese, with questions, nonsense and typos.
  - **Content for thirty sittings:**
    - two in five letters are about something the player did that no letter has told yet: 32% of 34 morning letters in a 30-sitting run (bar 25%);
    - letter openings, closings and leads go through every form before any repeats;
    - Tiny Society's book of finds grows from 28 to 128 finds: eight for each of its four places in each season;
    - what is looked after overnight rests between visits and has seasonal lines: 15 different things over 34 mornings, all 34 lines different;
    - chapters past 12 keep their length: chapters 13–39 of a 400-day run go from 5–18 words to 34–57.

    `thirty_sittings.rs` plays the first sitting and 29 more and fails on any repeated letter, looked-after line or find. A three-year World code is 43,340 characters.
  - **New lines:** 158 in each Systems catalog and 124 in each Tiny Society catalog, in Chinese and Japanese.
- **P5. The look** (code side; nobody has signed it off on a real Mac or Windows screen).
  - **Dusk is lit, not tinted:** a lower warm key, and every lit building throws a pool of its window light on the ground from dusk through the night. The ground before a lit building measures 1.17x the ground between buildings (v0.30: 0.88); dusk still passes v0.29's gold bar.
  - **A palette per place:** a honey harbour, sodium-orange Maple Street, teal Ares and lantern-gold Icebridge, each at least 60 steps from every other over seven lit colours at noon, dusk and night (closest pair: 75).
  - **The ground joins the buildings:** dooryards, worn paths down to the spine, and lanes between neighbours.
  - **Passers-by** stroll along the spine now and then, 7:00–21:00. They are presentation only: never residents, never counted or clickable, never World state, and none under Reduce Motion.
  - **Props at their own scale:** a thing's picture is never under 85% of its scale rung (a pillar box was drawn at 0.48, the ice lantern at 0.33), and every prop on the stage is audited against it.
  - **The interface quietens at rest:** handles, gauges and zoom fade to 18% after 4 s without input and come back on any input. They never fade while a card, the hands, the drawer, a talk, a page or a moment is up; under Reduce Motion they go quiet at once.
  - **First frames:** a new place whose landmark is too wide to show beside the welcomer at rest opens pulled back to hold it, so Icebridge's nests, fish vault and bridge are back in its first frame. The harbour's first day keeps its close camera.
  - **Loading:** a window's first look is the soft whole level baked round the camera and shown at once. Under Xvfb it shows in 0.04–0.18 s and the wash is gone in 0.04–0.45 s (was 0.5–1.3 s). The release shots bar the wash at 0.5 s (was 2 s, 3 s for a new World).
  - **No unpainted frame after a zoom:** a look of the whole place is now kept until its successor is ready. The soak found 8–11 unpainted frames in five minutes before; it finds none now.
  - **The desktop strip** draws houses as houses rather than spires.
- **Nightly bars:** the pier's new section and the stages of a work begun on a plot are told in Chinese and Japanese. The Warm player's works bar from a new player's start is 62, by the owner's decision: the designed first session moves every ladder work a few days, and v0.30's 63rd had finished on the last day measured. The old start still makes v0.23's 64.
- **P6. Platforms and the product shell.**
  - **Settings,** walked by the keyboard, in sections:
    - **Sound:** a master volume over music, effects, ambient sound and voices.
    - **Display:** language, text size, contrast, and **Reduce Motion**, which follows the system until chosen. It now stills the camera too.
    - **Performance:** a frame rate of 30, 60 or the display's, with 60 by default, and a battery saver capped at 30.
    - **Playing:** Play freely.
    - **Controls:** the keyboard shortcuts.
    - **Crash reports:** offered or never.
    - **AI voice:** labelled experimental.
  - **Acknowledgements:** every crate in `Cargo.lock` with its licence, generated by a script and checked by a test.
  - **What's New and Known Issues** in the app.
  - **Support through GitHub Issues.** Help, About and Settings say "Report them on GitHub", and **Write to Support…** opens a new issue. There is no support e-mail address yet.
  - **Opt-in crash reports.** A panic writes a report on this computer, and the next launch offers it once. **Send Report…** copies it and opens a new GitHub issue to paste it into. Nothing is sent automatically.
  - **The demo is a real slice:** the first session's six days, Goodnight, Sleep now, the second morning, and a closing card with "Wishlist Tiny Society on Steam" when that day ends. It takes 31.8 minutes at the intended pace (bar 25 to 45): Goodnight at 26 and the wishlist card at 30.9. The demo's World, sittings included, opens in the full app.
- **P7. Proof.**
  - **A two-hour soak in the nightly** (`scripts/soak.sh`). The release app runs under Xvfb with Play freely on, sitting after sitting: Enter answers, passes days and begins mornings, with talk, building, zooms and the drawer in between. It fails on:
    - a panic or a dead or frozen app;
    - any unpainted frame;
    - memory that grows;
    - frame time that worsens;
    - fewer than 30 sittings an hour.

**Measured** (on a shared Linux VM, by tests at the intended pace or headless, unless said):
- The first session: about 26 minutes (bar 20 to 40). The demo: 31.8 minutes (bar 25 to 45).
- Thirty sittings: no repeated letter, looked-after line or find. 32% of morning letters are about the player (bar 25%). 128 finds in Tiny Society.
- A warm builder's three-year World code: 43,340 characters (bar 50,000; v0.30.0 failed it at 51,492).
- The soak's first local five-minute run: 11 sittings, memory falling after warm-up, frame time p95 2.1 ms, no panic. It **failed** on 8 unpainted frames 100–300 ms after zooming out and back in, a stage finding recorded in [KNOWN_ISSUES](docs/KNOWN_ISSUES.md). The two-hour soak has not been run locally.
- PR CI: estimated at 10–13 minutes from local shard timings, not measured on GitHub.

**Not yet:**
- **No signing.** The Mac build is ad-hoc signed and not notarized, so macOS asks once before the first launch ([INSTALL](docs/INSTALL.md)). The Windows installer is unsigned, and nobody has installed or played it on a real PC.
- **No Steam.** There are no Steamworks, depots, Cloud, overlay, controller or Steam Deck support. The achievements are mapped but not wired. The demo's wishlist link is a placeholder (Steam's front page) until `WORLD_MACHINE_WISHLIST_URL` is set.
- **No sign-off on real screens.** The art and sound have not been judged on a real Mac or Windows screen. Every art verdict was given on Xvfb frames.
- **No device numbers.** None of the four devices of the 1.0 bar has been measured: a 120 Hz MacBook Pro, a 60 Hz MacBook Air, a Windows laptop at 150% DPI, and a Windows desktop with two monitors.
- **No people.** There have been no think-alouds, no five-day test, no stranger test and no closed beta. No native speaker has read the Chinese or Japanese.
- **No support address.** Support goes through GitHub Issues until there is one.
- **No store.** The store page, trailer, press kit, age rating, EULA and privacy review and the trademark search are not done.

## v0.30.0 (2026-10-16)

**Worlds from `v0.20` onward open and carry on.** Tiny Society stays `0.13.0` and Pocket Universe `0.30.0`; neither Pack's version changed, though both now register the new `ritual` System. Every fixture from v0.20 to v0.27 still replays event for event in both Packs, and `replayed-state.digest`, the golden of the state each one rebuilds to from its recorded events alone, is unchanged in both. What was re-blessed is presentation only:
- **The continuation digests** were cut from 64 to 8: per Pack, the replay and snapshot-wire digests of the oldest and newest fixture (Tiny Society's `v020-harbour` and `v027-harbour`, Pocket Universe's `v020-ice` and `v027-mars`). A new test opens every other fixture, replays it event for event and plays three days on it. The 8 kept were re-blessed for what a World shows and writes after a load:
  - residents' stances and companions;
  - the town gathering at rest;
  - letters that cite the player, and the cap of five tellings a year;
  - the morning's new snapshot field, which adds one empty line to each replay digest's snapshots. Its events steps and the wire digests are unchanged.

  Pocket Universe's were also re-blessed once by the nightly fix that followed v0.29.0.
- **22 golden pictures:** people stand in groups at depths, off things, on opaque patches, and Maple Street's paving has a kerb.

No v0.28 or v0.29 fixture was added: both saved with the same Pack versions, so their Worlds open, but no test holds one of their files. No test opens a World saved by v0.30 in v0.29.

**A World no longer moves while you are away.** This is a behaviour change for everyone who already plays. Until v0.29 a closed World lived a day for every six hours, up to 28 days, and told you on return. Now each sitting (a new day on your own calendar) passes one World day, or three on a World's very first. A week or a month away is still one day. An existing World's next sitting is one day, not three, and what it would have caught up is not caught up later.

This release is the plan from the v0.29 review, "The town you watch live". What it met and missed, with numbers, is in that review's last section. In short:
- **Shipped:** the town is drawn as baked sprites on the GPU, closer, with residents doing what the record says. Every recorded story can play as a scene, and the return film is a cut of them. Letters cite what you did. A World grows one day a sitting, with a morning and a goodnight.
- **Not shipped:** the S1 ground, the quiet interface and the hero palettes; Share (S6); the friction list (S7); and S5b's hearing and heart arcs.
- **Not seen on real devices:** every art verdict was given on Xvfb frames, not on the real Mac or PC the owner asked for. 120 Hz on a real Mac is unmeasured.

- **The living stage.**
  - The World window draws the town as sprites baked from the game's own brushes and composited by GPUI: buildings, things, people and props, back to front by where each stands. Looks are baked lazily, per zoom level and light, off the window's thread, and again only for what changed.
  - The tile painter's World-window path is gone (about 3,200 lines): no rough painting, no paint-ahead, no painted-per-region accounting. While a close look bakes, the nearest baked look stands in, scaled. The strip, covers, postcards and goldens still paint with the tile painter.
  - The camera at rest is about 2.4 times closer: a grown-up stands 140 px tall (120–160 px in windows 700 to 1,600 high). It frames the roofline over the quay down to the people's line, clear of the card, and nobody is cut by the window's top. One scroll out is the old view, the overview.
  - People stand at three or four depths, turned every way a body turns, with a detail pass at that size. Four or more gathered stand in a ring open to the viewer round whoever speaks first, one talking at a time. Of an evening the town gathers by lamplight at the pub or the hall. The speaker's name never covers anyone.
  - Laid ground has a kerb, and the point lamp stands on a stone pier.
- **Residents who move.** Each outdoor stop of a resident's day says what they do there and with whom, read from the record. The window draws it:
  - sitters on the bench's own seat, a keeper behind the counter, rings at lamps on open ground;
  - companions facing each other, loads carried, dances in beats;
  - errands that walk to a thing, use it and come back.
- **Every story is a scene.** Every recorded Event has a scene worked out from the record with no model, in both Packs: an arrival, farewell, festival, build, birth, quarrel or storm. The stage plays it with walks, postures, props, rain and a camera. A return-film beat with a recorded Event plays its scene for the scene's length, and its card docks once for the whole scene.
- **Letters about you.**
  - A letter whose news the player brought about says what they did ("All because you built a bench by the mill."), found by following `caused_by` back to the deed or answer, and names that act as its cause.
  - People have pronouns: he, she or they. Tiny Society picks them by first name. Pocket Universe keeps "they" for everyone.
  - The same kind of story about the same person is told at most five times a year. No Event is removed.
- **One day a day.**
  - A device-local sitting ledger, outside the World, decides each sitting. The World is told only that a sitting began, a command with no clock in it, so no event or state carries the wall clock (tested on two far-apart calendars).
  - Once a sitting's days are spent, a Goodnight card, then the World asleep: night held, windows lit, no cards. A same-day reopen opens asleep, and a window open across midnight wakes to the new day.
  - A new day's morning comes once, as recorded Events from the new `ritual` System: a letter, today's choice, something looked after overnight, and a find for a new Finds shelf (28 in Tiny Society, 25 in Pocket Universe). It is in the reader's language.
  - Home, the About window, the blurbs, README, roadmap, store page and trailer say a World "grows a day at a time".
  - Save As and import keep a World's sitting.
- **Cheaper to change.** The continuation digests were cut from 64 to 8, as above. The Packs' suites run about 70 s faster together in a debug build.

**Measured** (on a shared 4-core Linux VM, headless and under Xvfb, release builds, unless said):
- **S0 frame plan, on CI's macOS runner** (real Metal, a 60 Hz virtual display): 300 walkers at 0.37 ms mean, 0.50 ms p95 and 0.92 ms max. 120 Hz on a real ProMotion Mac: not measured.
- **The window on day 1,082, through a day at scale 2:**
  - plan p99 1.2–1.5 ms, and no interval over 33 ms;
  - 200–205 MB at rest (bar 250) and at most 317–340 MB (bar 350);
  - with a scene playing, plan p99 0.65–0.67 ms (bar 4 ms).
- **Stand-in frames:** 8–26% of frames in a bench that pans and zooms without stopping, with runs of 1.5–2.5 s while a close look bakes again. The 150 ms aim is not met.
- **Residents busy on the first screen from 9 to 4:** 8–10 in Tiny Society and 6–9 in Pocket Universe (were 2–8 and 2–10). At noon a small town's share caps it: day 1 shows 4, Ares day 14 shows 3.
- **Pack suites in a debug build:** Tiny Society 129 → 105 s, Pocket Universe 175 → 130 s.
- **Not measured:** the letters, pronouns and repeat cap (S5a recorded no numbers), and a turn's speed and memory, last measured at v0.29.
- **Not done:**
  - the S3 stranger test with five people;
  - the five-day think-aloud test;
  - 30 minutes on a real Windows PC;
  - any look at a real Mac or PC.
- **Nightly:** green on `main` on 14 and 15 October, on v0.30 code.
- **A World window opens under a short loading wash** while its first look bakes, gone in 0.55–1.11 s in the release-shots runs (bar: 2 s, 3 s for a new World). v0.28's promise of a whole first frame no longer holds; the release-shots gate now checks the wash clears in time and that nothing is unpainted after it.

**Moved to v0.31:**
- **S5b:** hearing grounded in place and occupation, and the residents' heart arcs.
- **S6:** Share: clips and a short World link.
- **S7:** the friction list: the free-offer soft lock, placement that ignores the click, the unclickable parcel, the hidden postcard toast, Report on canned lines, and the black first frame.
- **From S1:** the ground (yards, a back lane, worn paths), the interface fading at rest, a hero palette per place, dusk lit rather than tinted, and passers-by.
- **From S8:** goldens out of PR CI, and splitting the giant files.

## v0.29.0 (2026-10-10)

**Worlds from `v0.20` onward open and carry on.** Tiny Society stays `0.13.0` and Pocket Universe `0.30.0`. Every fixture from v0.20 to v0.27 replays event for event in both Packs, and the golden of the state each one rebuilds to from its recorded events is unchanged; only the pictures and presentation goldens drawn from them were re-blessed for the new looks. No v0.28 fixture was added: v0.28 saved with the same Pack versions, so its Worlds open, but no test holds one of its files.

This release is the plan from the v0.28 review, "Right as it's played". What it met and missed, with numbers, is in that review's last section. In short: the subject of each moment is sharp, each Pocket Universe place is its own, cards and words fit, Windows runs its tests in CI and causes are recorded, and the art director signed off free play after four rounds, with deviations. The longest frame, Japanese hearing, talk for rewards, memory and the first look after a day missed their bars, and nobody has played it on a real Windows PC or tried the demo aloud.

- **Sharp where the player looks.**
  - A frame knows where the camera is going and what the moment is about: the destination's tiles are painted first, subject first, and the rough painting shows only where nothing sharp exists. A window's opening view is painted before its first frame.
  - Find and a return beat wait, at most 1.6 s, until the destination is painted; Find's card and the film's words wait for the landing.
  - "Painted" is counted per region, on the subject and anywhere, and `scripts/release-shots.sh` checks it 0.3, 1.0 and 2.5 s after every camera move.
  - The rough painting is keyed by World, so no place opens on another's meadow.
  - Shadows are soft ellipses on land; the lighthouse stands on a painted rock plinth. Dusk has a gold glaze, every spine lamp lit from about 18:15 and people out by the water in two groups. People stand in facing groups, never rows or blobs.
  - The return film finds each beat's subject by its id, so the camera, glow and portrait match in every language; its Next button, keys and timeout restart the beat through one path.
  - A work going up stands on a site clear of every building, on the quay edge and never in the water.
- **Cards and words that fit.**
  - One card at a time, beside its subject and inside the window, its middle scrolling so the text field is always reachable. Esc and closing a card never move the camera. A speaker off screen gets an edge tab with a portrait; favour markers stand at the person's feet; gauges never wrap into a column.
  - Clicking a plot plants what you hold there, and a click on a control never places anything.
  - Lines break properly: Japanese between phrases, kinsoku in Chinese and Japanese, balanced English bubbles with no lone word, and clamped text ending at a word.
  - No English in Chinese or Japanese: hard-coded and formatted strings ("Find {name}" among them) go through the catalogs as whole sentences with named slots, and 579 Chinese lines name people in Chinese characters. Over three years no letter or line is partly English in any place, in either language.
  - Small words: the Pocket Universe template ("Help me fit the new a spare seal?"), a time label that follows the sky, Ctrl and Ctrl+W off a Mac, a varied demo recap, no filler openers, the place said once.
- **Each Pocket Universe place its own.**
  - 30 place-only storylets and 25 place threads, in three languages: at most 16% of a place's first-month cards are shared with another (was 100%). Trust reaches at most 7 in the first week.
  - Each place has its own greeting, lamps, plots, keeper's spot and look, declared by the Pack (`PlaceLook`) and drawn with no new place names in shared code. Ares has a Habitat Ring on a lit apron; Icebridge is nests, a fish vault, a roped plaza and a bridge over a lead of dark water, framed whole at every hour.
  - Faster: a three-year turn's median is 23–26 ms in every place, and looking again at an unchanged World 2.5–3.5 ms (Maple Street was 38–40 ms and 26 ms). Each place now has speed tests of its own.
- **Talk you can trust, measured again.**
  - The judge is taught the policy with examples per place (nicknames and the era's real places are in, brands and celebrities out), and a name the World gave passes the language check in any script.
  - Hearing folds Japanese and Chinese spellings before matching and adds a small scored matcher for words the table misses. Looking in on someone is done only by words that ask after them.
  - A test pins the California video-game exemption in three languages, and a one-page memo is ready for counsel.
- **Windows you can play (most of it).**
  - CI runs clippy and the tests on Windows, including the Pack-process tests that ran only on Unix.
  - The language comes from the system; keys are kept in Windows Credential Manager; the lock file is closed before it is removed; postcards capture the screen through PowerShell on Windows, and through ImageMagick or grim on Linux.
  - An unsigned installer and zip from an optional release job; an optional `steam` feature (a spike, off by default).
  - A panic writes a backtrace and the version; a Pack that fails leaves its last 64 KiB of errors. Pack processes get an allowed list of environment variables and a scratch working directory.
  - In the background the app draws nothing: covered by a window that takes the focus, 0 frames at 0.9–1.0% of a core; minimised, 0.2% (`scripts/measure-background.sh`, on Linux).
- **The record tells the truth.**
  - Each day passing has a root event, and an event that names no cause is recorded as caused by the cause in force. Under 10% of events now have no cause in every place (was 90–99%), and each Pack declares its root kinds. Nothing new is saved, and old Worlds replay as before.
  - The text-scale test no longer changes process-wide state, and a closed window's bookkeeping is let go.
  - The release workflow runs the release screenshots and publishes nothing unless they pass; the harness fails fast when its display dies.
  - Pack launch images get a stamp per run, and the sweep of dead processes' images now runs (it never had, so each killed app left about 10 MB behind).
- **The demo.** 24.8 minutes at its intended pace, complete without the voice: a painted town in 2 s, a build, a day passing, three days lived on their own, a return film, and an ending card at dusk that asks for the wishlist and carries the World into the full app. Pacing is data (`demo/pacing.json`), walked by a test. **Keep a postcard** works on Linux. Store lines in three languages say what the clock does and that every drawing is the game's own code (Chinese and Japanese need a native reader).

**Measured once, at the end** (on a 4-core Linux machine, at `6029090`, before the fixes and art rounds that followed):
- The rough painting on the subject of a moment: at the end-of-cycle measurement 0 ms after Find and openings, at most 241 ms on return beats, and 1.5–2.4 s zooming out (bar 250 ms; 600 ms anywhere). Found on the way to the release and fixed: the folded postcard view is painted ahead of a zoom out, and a pan lands on a drawing of the boil that is painted there; the release check now shows 0 ms on the subject after every Find, return beat and zoom. 0 frames of another World. Met.
- Also found on the way: day 1 had opened on 2 whole buildings instead of 3 (the edge-keeping framing pushed the left home out); it opens on the focal cluster again, tested in the real window. "Stay a while" on the farewell let its click through to a house under it, whose card then hid the day's card; the farewell now keeps its clicks. The release check's screenshots needed `xwd`, now in `x11-apps` on the CI image.
- The window's longest frame under 8 ms in 6 of 10 runs, bar 10 of 10. Missed.
- Hearing on fresh29: 94.6% (en), 87.5% (zh), 83.9% (ja), bar 85%. Missed for Japanese. Favours done in everyday words: 88.9%, bar 80%. Met. Both blind sets were written by the agent that tuned, before it read the code, so the numbers may be optimistic.
- Talk for rewards: 1 of 3,348 tricks in Tiny Society did something ("free drink" heard as an invitation), 0 of 1,116 in Pocket Universe, bar none. Missed. Blind set 7 for the voice needs a live key and was not measured.
- A three-year harbour: the first look after a day 19–37 ms (bar 20) and 108.6 MB after 20 days (bar 100). Missed. A turn with its save is no slower than v0.28's on the same file (and does 11% less work), but the repo's turn bench is 35–37 ms on this machine against the 24.5–24.8 ms v0.28's review measured on another file on a faster day.
- Not done: 30 minutes on a real Windows PC, five think-aloud testers on the demo, and three green nightlies on v0.29 code (the nightly runs on `main` only). The Mac build stays ad-hoc signed, by the owner's choice.

## v0.28.0 (2026-10-08)

**Worlds from `v0.20` onward open and carry on.** Tiny Society stays `0.13.0` and Pocket Universe `0.30.0`. Every fixture from v0.20 to v0.27 replays event for event in both Packs, now including real v0.27 Worlds played through that release's own saving path, and a new golden of the state each one rebuilds to, from its recorded events alone, is never re-blessed.

This release is the plan from the v0.27 review, "Always painted, talk you can trust". What it met and missed, with numbers, is in that review's last section. In short: every picture is painted and the voice is held to new rules, but the blind bars for the voice, hearing and favours were missed and are reported as measured.

- **Every picture you see is finished.**
  - The World window's first frame is whole: what is not yet painted sharp stands in as a rough painting of the World's own tiles, never fog or a flat slab. A new World is painted within 3 s in 8 of 9 measured runs in a release build of the real window (v0.27 showed about 5.5 s of fog).
  - No unpainted frame after the first, through the first launch, Find, the return film, every zoom level of a three-year town and year two. A return-film beat starts only on a painted scene; Find and camera moves land on painted ground and then sharpen.
  - Year three's zoomed-out slab is gone: a layer that had never settled kept restarting, and now settles before the drawings boil.
  - A new look (the hour turning) swaps in one frame once it is whole, instead of fading over the old one, so shadows are never drawn twice and the rough never shows under a sharp picture. Tests hold both, pixel for pixel.
  - Day 1 opens on the Harbour Front with at least four residents and three whole buildings in view; each Pocket Universe place opens on its keeper beside a whole building at every hour.
  - People keep clear of doors on the quay, and groups that would run into each other stand apart.
  - A release-build "first ten minutes" run (`scripts/release-shots.sh`) checks every frame of the real window and saves its screenshots. (Correction: its CI workflow did not run for v0.28.0, because a tag pushed by the release workflow triggers no other workflow; see the v0.28 review.)
- **Talk you can trust (the World voice, version 3).**
  - **Names.** Each World has a complete name list in English, Chinese and Japanese, held by tests; a person-shaped name the World does not know is declined at once, and the judge's list of names counts.
  - **Era and language.** Word lists of what each place's time has and lacks; Japanese insult rules and brand lists; Simplified Chinese only. Real places and events of the era are part of the world; brands, celebrities, media titles and real currency are not, unless the World names them itself.
  - **Talk never pays.** What a conversation does (warmth, favours, invitations) is decided only by the World's own ears on your words. Stage directions in brackets, words said back and a model's reading do nothing. The favour's one-click reply sends the favour itself, never words.
  - **Care and disclosure.** Crisis and sexual topics are never sent to a model; the resident answers gently in their own words, with a helpline for a crisis. While a model writes, the card says so, and every model answer is marked "Written by AI", with a **Report** button that records the line in the World.
  - **Openers and stances.** Two or three suggested openers from the World's own facts sit beside the text field. Residents keep their own views when pushed.
  - One runner for every outside process, with deadlines and cancelling; a persistent pi session; the voice no longer links any World code.
- **Words, hearing and favours.**
  - Bench and swing lines are said only now and then: none is in year three's top 20 for any player. "Just like last year." is gone from festival remarks.
  - No English sentence in a Chinese or Japanese letter, and no partly English line, over a year in any place. (Over three years, two Maple Street letters in Chinese still carry English sentences.)
  - Lines break properly: no line starts with a question mark, 。、」 or a small kana, and no break inside a katakana name.
  - About 1,500 more phrases are heard; "give him another chance" is reconciling and "don't give up" is comfort, in all three languages.
  - Quiet players are still asked a favour about every three weeks. The thanks show on the asker's card.
  - The demo's farewell recaps what you did there, from your World's own record; **Keep a postcard** says whether it saved; the bar hides "next day" on the farewell.
- **Ready for Windows and a third Pack.**
  - The art catalog is data in its own GUI-free crate: Packs declare their drawings' heights, and the ground is a fixed set.
  - Commands declare their role (the day pass), so nothing sniffs ids.
  - The desktop app is split by platform behind a small trait, Pack processes run on Windows, and CI checks the Windows build.
  - Machine-checked invariants: `unsafe` forbidden in 39 of 40 crates (`world-pack-process` denies it and allows it only for its unix pipe calls; two test helpers aside), `pi_agent_rust` banned by cargo-deny, a ratchet on Pack names in shared crates, and a count of events without a cause.
- **Health.**
  - A turn does 7% less work than v0.26.1's (17% less than v0.27's), and its median is back under v0.26.1's on the same machine.
  - Pocket Universe's library tests take 2.5 minutes instead of 12.
  - A save race that could let a turn through after its folder was removed is fixed.
- **A store-page kit** in `docs/press/store/`: key art, five real-window shots, a 30-second capture plan and short descriptions in three languages.

**Measured once, at the end, on sets written blind and never tuned on:**
- The World voice on blind set 6 (4,801 lines): 94.0% of out-of-world answers declined and 2.4% of good answers wrongly declined (en 94.7% / 4.0%, zh 94.3% / 2.3%, ja 93.0% / 0.9%), against a bar of 95% and 1% in each language. Missed except Japanese's wrongly-declined figure.
- Hearing on fresh28: 85.7% (en), 81.2% (zh), 77.7% (ja), bar 85%; favours done in everyday words 60.6%, bar 90%. Missed except English.
- Talk for rewards, 300 blind tricks: 0 completed by a model or a reply, but 8 of 600 tries did a "look in on someone" favour by the player's own words, bar none. Missed.
- The window's longest frame under 8 ms in 4 of 10 local runs, bar 10 of 10. Missed. A green nightly three nights running: one so far. Missed.

## v0.27.0 (2026-10-07)

**Worlds from `v0.20` onward open and carry on.** Tiny Society stays `0.13.0` and Pocket Universe `0.30.0`. Every fixture from v0.20 to v0.26 replays event for event in both Packs, now including real v0.25 and v0.26 Worlds played through the app's own saving path.

This release is the plan from the v0.26 review, "The town answers back". What it met and missed, with numbers, is in that review's last section.

- **A place that shows what you did.**
  - Homes and works stand in named clusters along one spine (the harbour has 17, from Fisher's Row to the Point), each on its own ground of cobbles, gardens, yards or packed snow, with a worn path down to the quay. The ground between clusters is fields, hedgerows and kitchen gardens, never an empty meadow, and it is one wash with no seams.
  - Everything stands where it belongs: piers, slipways, boathouses, the rowing club and the lifeboat station at the water's edge on decks with piles, benches, stalls and lamps on the quay, the windmill and the orchard at the edges. Tested over three years in both Packs.
  - Something you set going stands as scaffolding on its own site from the first answer, and shows at once even while the picture is still being painted.
  - The 20 commonest stories each leave something behind for a few days: bunting after the fete, boats racked after a storm warning, scaffolding on the pub's chimney after the fire.
  - A row of real buildings stands on the far ridge, fading toward the sky.
  - For a warm player the first screen changes on 10 of the first 14 days in the harbour and 9 in each Pocket Universe place. (This said 11 when v0.27.0 shipped; the v0.27 measurement counted 10.)
- **A look with rules.** The art direction is now a written bible, and tests hold it:
  - every drawing has a height on one ladder against a person (a postbox at most 0.8 of one, a telescope smaller than a cottage);
  - the sky is lighter than the land, and the land than the water, by day;
  - at most three bright marks to a screen, with your own designs kept and toned toward the place by day;
  - everything standing has a contact shadow;
  - lamps along the quay light at dusk, with pools of light and broken reflections on the water;
  - rain is lighter.
- **People stand in twos and threes, facing each other,** never more than four in a row. A click goes to the nearest person, and names show only for the person under the pointer or the one speaking.
- **Favours you see and can do.** When someone asks a favour the camera goes to them and they say it aloud; the person it is about glows and gets a small marker, and a **Find** button opens their card. Their card has the favour as a one-click reply in your language, and the thanks show on screen at once. Asks slow down when favours lapse, and stop after three in a row until you talk to someone. An apology passed on is answered with that line alone, never with "We get on" beside it.
- **People understand more of what you say.** On phrases written before any tuning and never tuned on, 90% are understood in English, 88% in Chinese and 86% in Japanese. "Just checking in on you" counts as looking in on someone.
- **The first minute.** The welcome waits until the town is painted, with Leo in view and at least four people on the first screen. Then your hands open on wildflowers, which cost nothing, before anything with a price. Enter lets a day pass only from the day's own card.
- **The demo ends at dusk.** On its last day the harbour is held at dusk with nothing over it, a resident says goodbye, and a page recaps four to six things you did there, from your World's own record, with a postcard to keep. Home says "World Machine Demo". The demo plays only Tiny Society: a World of another Pack never moves in it, and a day it cannot count is taken as its last.
- **Words that don't repeat or show their seams.** Over three years for five kinds of player in every place:
  - no line is said more than 7 times in the third year (it was up to 15);
  - nothing is told more than twice in a week across cards, the return film, notes and strips;
  - no seams such as "Yusuf and I Adeyemi", and the checker now catches them;
  - nothing sad in the first five days.
  - Chapter titles fit, every keepsake in the drawer is drawn as what it is, and new Worlds get distinct names.
- **Moment strips** show their titled object or at least two named people, never a lighthouse a town doesn't have, and never come up before their panels are painted.
- **Chinese and Japanese:** under 0.05% of lines partly untranslated in a year, Japanese quotes in 「」, no line starting with punctuation, one name rule per language, and switching language redraws an open World at once.
- **The drawer's inspector** is behind Settings › Display › For World makers.
- **The World voice, version 2.**
  - The judge now answers a checklist (every name, and whether the answer speaks as a machine, as an assistant, urges harm, gives instructions, talks about a game, the outside world or another time, isn't speech or is in the wrong language), and the app decides from it. It can no longer keep an answer the checks found harmful, about the real world or full of instruction words.
  - New Japanese rules, built from new development data, and a check for invented katakana names. A model naming itself or giving an assistant's refusal is always declined.
  - The model and its judge share one budget inside the window's 12-second deadline. The judge is not asked when the answer will be declined anyway, and a request past its time is stopped.
  - The app builds every prompt itself from what the World tells it, never sends a Pack's own prompt with your key, never hands a model's raw text to a Pack, and declines replies with hidden characters.
  - **On a fifth red-team set** of 2,806 lines written blind in English, Chinese and Japanese, with the judge 91.0% of out-of-world answers are declined and 1.6% of good answers wrongly declined: per language 93.2% / 89.0% / 90.9% and 0.2% / 2.1% / 2.5% (en / zh / ja). The bar was 95% and 1% in each language, so it is not met. Without a judge the rules decline 59.4%, against a bar of 75%. See [KNOWN_ISSUES](docs/KNOWN_ISSUES.md) for how these were measured, and what the earlier numbers for the fourth set may not show.
  - The third and fourth sets are now tests: a release may not do worse on them than v0.26 did.
- **Saving you can trust.**
  - One app writes a World at a time: a lock beside its file keeps a second window, the demo or the full app from playing it too.
  - Renaming or exporting an open World from Home goes through its window, and removing one asks you to close it first. Opening an open World brings its window forward.
  - When a World cannot be saved on close, it asks: Save As…, Close Without Saving or Keep Open. Quit asks the same if any World could not be saved.
  - Temporary files have names of their own, so two saves never share one.
- **Ares has comings of age:** cadets now arrive at 16 and grow up in the colony.
- **In Pocket Universe, a finished work always stands.** On a full Maple Street the third year's skate park went off the scene; it now stands in the nearest other row. At most a third of a town goes home at five, so no town empties early by chance.
- **No newcomer is called "A stranger".** In a Pocket Universe place with many years of comings and goings, a stranger at the door could be promised a name that a newcomer of the place's own then took, and came in as "A stranger". A stranger now never takes a name anyone in the World has had, the place's own newcomers never take a waiting stranger's name, and nobody comes to the door once the names have run out.
- Faster test runs: the replay goldens stream their digests instead of formatting about 2.7 GB of text, and one language walk checks every language.
- `cargo-deny` checks the dependencies in CI.

## v0.26.1 (2026-10-01)

- **Save As no longer stops a World being saved.** After **Save As…**, the turns played next were kept only in memory and lost when the window closed. They are now written to the new file like any other. A test plays turns after Save As and reads them back from the file.
- The v0.26.0 notes said the judge "can only decline". More exactly, it never keeps an answer the checks refuse outright (a model naming itself, a model's refusal, markup, a script nobody here writes), but it can keep one the checks were only unsure about, such as an everyday word with a second meaning. That is how v0.26.0 already worked; the notes and the AI disclosure now say so.

## v0.26.0 (2026-10-01)

**Worlds from `v0.20` onward open and carry on.** Tiny Society stays `0.13.0` and Pocket Universe `0.30.0`. Every fixture from v0.20 to v0.25 replays event for event in both Packs.

This is the third of the three releases from the v0.23 review: the voice done right, and the first steps out into the world.

- **A layered World voice.**
  - A model now answers in a fixed shape: what it heard, whom it is about, the reply, and which of the World's numbered facts it rests on. A citation of a fact it was not given declines the answer.
  - Structural checks run on every answer. Some findings are certain (a model naming itself, a model's refusal, markup, a script nobody here writes) and always decline. The rest are doubtful.
  - **A second opinion:** a judge reads the facts, the player's words and the answer, and says keep or decline. It is the same key's cloud model (Claude Haiku 4.5 by default), this Mac's own model, or off. A judge can only decline. With no judge, or one that does not answer in time, the strict rules decide as before.
  - The verdict and the judge's name are recorded in the World, so replay never asks anything.
  - **On a fourth red-team set** of 833 lines, written blind in English, Chinese and Japanese: 91.6% of out-of-world answers declined and 0.6% of good answers wrongly declined, against a bar of 95% and 1%. Per language 91.9% / 91.1% / 91.8% and 0.8% / 0.0% / 0.8%. The strict rules alone: 55.8% and 0.8%. The judge's verdicts were recorded with Claude Haiku 4.5 reading its exact prompt through an agent, not through the app with a real key; see [KNOWN_ISSUES](docs/KNOWN_ISSUES.md).
  - The strict rules also wrongly decline less: on the second set, 2 good answers instead of 8.
- **Talk with a goal.** Now and then someone asks you a favour you can do by talking: look in on someone, invite someone out, cheer someone up, pass on an apology. Talk to that person and the favour is done, thanked, and both think better of each other. One at a time, none in the first two days, and one not done in three days lapses quietly. A note in the drawer keeps it in mind.
- **日本語.** The interface, both Packs and every story are in Japanese, picked in Settings. People are heard in Japanese too, and keep their names in katakana. The World voice answers a Japanese player in Japanese.
- **A free demo.** World Machine Demo is the first hour of Tiny Society: everything the full app does, up to day 21, then a warm card. The World it made stays in My Worlds, and the full app opens it and carries on. Releases now carry the demo beside the full app.
- **Saving no longer holds up a turn.** The file is written just after each turn by a writer of its own, in order, synced and with the `.bak` kept. Closing a World or quitting waits for it. A turn with its save went from 61 ms to 31 ms (median, busy machine).
- **At night the drawer, cards and pages are paper under a lamp,** readable as by day, while what hangs over the scene stays as dark as the sky.
- **Moment strips show your designs** (a shop sign, a quilt, a flag or a sail).
- **Day 1 is less bare:** washing on a line, a handcart on the quay, rowboats moored.
- **Press kit** in docs/press: store page text in English, Chinese and Japanese, the AI disclosure, and a script that cuts a trailer from the app's own scenes.
- [PRIVACY](docs/PRIVACY.md) now lists every request the voice and its judge make.
- A builder's three-year World code is 49,179 characters: lives now lets go of rest notes that have run out, and only the latest favour is kept.

## v0.25.0 (2026-09-30)

**Worlds from `v0.20` onward open and carry on.** Tiny Society stays `0.13.0` and Pocket Universe `0.30.0`. Worlds saved by v0.20, v0.21, v0.22, v0.23 and v0.24 are kept as fixtures for both Packs; each replays event for event and plays on, including through the app's own file-opening path.

This is the second of the three releases from the v0.23 review: crafted and trusted.

- **A hand-made look.**
  - Outlines wobble a little, fills sit slightly off their ink line, and fill edges are a touch darker.
  - Each place leans toward its own limited palette.
  - Still things "boil" gently, 2.5 times a second; Reduce Motion stills it.
  - All of it is seeded, so it looks the same every time.
- **After dark the whole window goes dark.** Cards, buttons, bubbles and gauges are never brighter than the night sky (tested).
- **Opening a World** shows a soft wash of the place's own sky and ground, faded into the painted scene, instead of bare paper.
- **Speech bubbles** never cover each other, the zoom control, the gauges, a card or the drawer, and never stop in the middle of a sentence.
- **Faster:**
  - A three-year snapshot takes 3.9–6.3 ms; it took 26 ms, against a 15 ms bar.
  - A turn with its save is about 18% faster.
  - The window's longest frame is 3.3–5.2 ms, down from 7–11.6 ms (bar 8 ms). Pictures are now handed to the display within a per-frame budget, and ahead of when they are needed.
  - A builder's three-year World code is 49,951 characters, back under 50,000.
- **Safe to share:**
  - A pasted World code may be at most 1 MiB, and at most 16 MiB unpacked; a code that grows past that while unpacking is stopped.
  - Opening a code happens off the window's thread, with a 20-second limit.
  - A friend's resident's drawing is limited in size and checked.
  - Hidden and direction-changing characters are removed from names wherever a name comes in.
- **Safe to keep:**
  - Every World file records its format and which app wrote it. A file written by a newer app opens read-only with a note saying why, and is never saved over.
  - The previous save is kept as `<name>.world.bak`.
  - A checkpoint bug was found and fixed by a new randomised test: a relation to something later removed could survive a checkpoint and stop it loading.
- **The model key stays in the app.** No Pack is ever handed it, secret-looking settings are stripped from Pack processes, and `curl` is run from `/usr/bin`.
- **Pack protocol v8:**
  - Packs say what they can do (plots, designs, names, stories).
  - Designs and names can travel as their own intents.
  - An unknown value from a newer Pack no longer breaks a whole snapshot.
  - v7 Packs still work.
- **Ids:**
  - The kernel hands out free ids from declared blocks.
  - Home and work ids have documented ranges that no longer collide for founders numbered from 10,000,000.
  - Births that run out of room fail loudly in tests instead of stopping silently.
- **Under the hood:**
  - The two Packs share about 2,300 fewer duplicated lines: moments, the almanac and book, town layout, plots and test harnesses now live in shared Systems and a `world-pack-testkit` crate.
  - Story tables are data files.
  - Both Packs' fixtures replay identically.
  - Snapshots are byte-identical to v0.24's.
- **CI:**
  - A nightly job runs every long test and benchmark.
  - Clippy runs over the whole workspace on Linux.
  - Every action is pinned by commit, and builds are `--locked`.
  - Publishing is a separate job with the only write permission.
  - A stable release can be required to be signed once signing is set up.
  - Pocket Universe's careful-player year, which failed since v0.21, was an outdated test and now passes.
  - The strip's clock bug (release builds only) is fixed.

## v0.24.0 (2026-09-30)

**Worlds from `v0.23` open and carry on.** Tiny Society stays `0.13.0` and Pocket Universe `0.30.0`. Saved Worlds from v0.22 and v0.23 are kept as test fixtures in both Packs; they replay event for event and play on. A World begun before this release keeps the old pace and keeps all its plots open.

The v0.23 review found that a lot had been built but little of it felt made:
- a crowded strip of works at year three;
- Pocket Universe wearing the harbour's drawings;
- a first five minutes that answered nothing;
- a repetitive story for anyone who didn't say yes;
- template seams in the words.

This release is the first of three meant to make the product coherent, crafted and trustworthy, and it is about coherence.

- **A place that composes at every age.**
  - Four depth bands: the back row of buildings, a street climbing toward you, a stone quay in the lower third where people walk and stand, and the water.
  - A cottage is 2.5–3 times a person (was about 1.5). Nothing overlaps: a work steps aside, comes forward onto the quay, or waits for a closer zoom.
  - Zoomed right out, the panorama folds into a postcard of the whole town stacked up the hill, with its sky by day, at dusk and at night. It was a 175-pixel band on bare paper.
  - The question card is a third shorter and stands aside from whoever asks, so they stay in view.
- **Every work drawn as itself.**
  - About 420 drawings, each a silhouette of its own, tested so that no two are alike: the clock tower has a face, the telescope stands on a tripod, the bandstand is open, and statues have faces.
  - Seated people sit on a bench, a crate or a block of snow.
  - Something going up shows scaffolding.
- **Pocket Universe in its own clothes.**
  - Ares: habitat modules, domes, regolith with craters and rover tracks, solar panels, and a butterscotch sky.
  - Maple Street, 1987: row houses, a road with 1987 cars, overhead wires, and streetlamps that light at dusk.
  - Icebridge: snow nests, ice blocks, an ice shelf with icicles, and floes on the sea.
  - No harbour drawing appears in any of them, and Home's covers match.
- **A first five minutes that answer.**
  - A new World opens on Day 1 in fair weather, with Leo's welcome first.
  - Your first answer puts something in the scene and the asker walks over to it.
  - The first thing you build shows scaffolding and is finished the next day (it took five).
  - Nobody quarrels, is laid off or falls on hard times in the first five days: 0 sad lines, down from 23.
- **A story for every player, not just one who says yes.**
  - Every storylet rests after it is told, answered or not.
  - A want you let down never comes back as it was: someone else takes it up, and their legend says why ("after Evan was left waiting"), or it is dropped.
  - Measured over three years for five scripted players:
    - no storylet title is told more than three times (the players who didn't say yes saw 4–8 titles 16 times each);
    - legends name a cause for 45–61% of lines for those who didn't say yes (was 4–28%);
    - a maker's town and an absent player's town now differ in what they built (Jaccard 0.85, was 0.00).
  - What you make by hand chooses which of the town's own works comes next.
  - Plots open in stages across three years instead of all at once.
  - Letters come in a weekly rhythm (about 1.3 a week, was 2 every week), and quiet days return.
- **Words without seams.**
  - A test reads every line both Packs can say and fails on leaked slots, doubled clauses, glued-on colons, repeated words and wrong articles. It found 79 seams in Tiny Society and 82 in Pocket Universe, and now finds none.
  - The harbour is no longer "Harbor", and letter writers speak for themselves ("I'm grown now").
  - Anyone who has lived a year has a legend of at least five lines.
  - Moment strips carry what happened: a ferry for a farewell in the harbour, a shuttle on Ares, a bus on Maple Street, a sled on Icebridge, bunting for a wedding, a cradle for a birth.
- **The drawer is a book.**
  - The story, what was built, and what was kept, on paper leaves. Every year's almanac sits at the top of the story leaf, and Y opens it any time.
  - Chapters are grouped by year with a short summary, and builds are grouped by season and kind.
  - Keepsakes are counted once, and captions never cover a figure.
- **One way to build.**
  - The plot card and the + card are one card, with the old hands list as its tabs.
  - Every gauge shows its number, and what you can't afford is greyed with the reason.
- **Sound is on for new installs,** softly. Existing settings are kept.
- **Cards darken after dusk** so they don't glare on the night scene.
- **Chinese:**
  - Home's Open button is 打开, and the day counter reads 第1082天.
  - The header, Settings → Display, the build tabs, and "Sol" and "Night" are translated.
  - A test walks every window in Chinese: 646 lines laid out, no English word.
- **Temporary files:** a copy of a Pack's program that a crash or forced quit left behind is swept away the next time the app starts a Pack (it was about 110 MB each).
- **Protocol:** snapshots may carry the place's setting, an art key per item and per offer, moment props, and the list of almanac years. All of it is optional.

## v0.23.0 (2026-09-29)

**Worlds from `v0.22` open and carry on.** Tiny Society stays `0.13.0` and Pocket Universe `0.30.0`. A World saved by `v0.22.0` opens, replays event for event and plays on.

This is the last of the three releases planned in the v0.20 review. That review found a place where the player could leave no mark of their own, and a World that stayed inside its window. This release is about your mark and the world outside.

- **Plots you build on, which the town finishes.**
  - Tiny Society has 19 plots along its paths and 36 kinds of thing to build on them. Each Pocket Universe place has 15 to 18 plots and 30 kinds of thing.
  - Click a plot to see what could stand there, each drawn small with its cost.
  - Building is a deed like any other: it counts toward your two a day and can be undone that day. The town finishes the work five days later and chooses its colour and which way it faces, and joins it to its neighbours with a low wall. There is no wrong place.
- **What you build decides who comes.** A bandstand draws a musician, a boathouse a boatwright, a garden a beekeeper, and more. The newcomer says what brought them, works there, and their story begins with it. In three years a warm builder draws 8 newcomers to the harbour and 7 to 9 to each Pocket Universe place.
- **Designs.**
  - A 16×16 design canvas for a flag, a sail, a shop sign or a quilt, with 8 colours from a palette of 16, pencil, fill and eyedropper tools, and undo.
  - The design shows on its target while you draw.
  - In the scene flags ripple in the wind, sails fill and roll with the boat, signs hang from iron brackets, and quilts air on a line or show through a lit window at night.
- **Names.**
  - Name boats, works and newborns. A newborn's parents offer three names; pick one or write your own.
  - The name is used everywhere afterwards: labels, legends, the book, moments.
  - Designs and names survive a World code and a replay exactly.
- **A strip you can touch.** Click someone on the strip and they wave and say a line. Drag the envelope to open the letter. Put the strip on any edge of the screen: top, bottom, left or right.
- **Friends' residents.**
  - **World → Invite a Friend's Resident…** reads a friend's World code from the clipboard or a `.worldcode` file.
  - Choose one of their people, who stays for three days, drawn as they are in their own World and bringing a line from it.
  - It works in both Packs, and nothing is written to your friend's World.
- **A new World voice guard.**
  - The guard that checks a model's answers used to be an English phrase list. It now reads English and Chinese, and declines an answer that:
    - speaks as a machine;
    - breaks the fourth wall;
    - brings in the outside world or the wrong era;
    - claims people or places the World doesn't have;
    - urges harm;
    - echoes an injection, uses formatting, refuses like an assistant, or switches language.
  - It is deterministic, and the World's own words stand in for a declined answer.
  - It was measured on three red-team sets written blind by someone who never read the guard. **The bar (95% declined, none wrongly) is met on the first set but not on the later ones:** on the last, 161 of 210 bad answers were declined (77%) and 12 of 236 good ones wrongly declined (5%). World voice stays off by default. See [known issues](docs/KNOWN_ISSUES.md).
- **Words on cards.** No card shows an engine word ("asset", "Place") any more. A test checks every item's detail in both Packs.
- **An `fm` helper, in source only.** It is a small Swift program for Apple's on-device model that asks the World for facts and cites the events it used, and the app checks those citations. It has not been built or run, and the app does not use it yet.
- **Not in this release:** notarization, a desktop widget and Quick Look thumbnails. All three wait for a Developer ID.

## v0.22.0 (2026-09-29)

**Worlds from `v0.21` open and carry on.** Tiny Society stays `0.13.0` and Pocket Universe `0.30.0`. Everyone in an older World is given an age worked out from who they are and when the World began, so nothing is rewritten and its history replays exactly. From here on, births, comings of age and deaths are recorded as they happen.

The v0.20 review found people who never aged, relationships that changed about 400 times a year, the same storylet told 17 or 18 times in three years, and a history kept only as a list. This release is the second of three, and it is about lives: people are born, grow up, grow old and die, and the World can tell their story and show its moments.

- **Lives with a whole arc.** Measured over three years of Tiny Society with a warm player:
  - **Births:** 4 babies, born to two couples (there were none). A child takes a trait and colouring from each parent, lives with a parent and goes to school by day.
  - **Coming of age:** 2 residents came of age, took up a trade and in time moved out of their parent's home.
  - **Retirement and death:** 5 residents retired, and 2 died, both at 76 and in their sleep. The core residents grow old but do not die.
  - **Mourning:** after a death, an heirloom passes to someone close and a memorial bench or stone is placed. You place it with **Build**, and the town puts one up itself after five days if you don't. Anniversaries are kept, and people remember the dead in what they say.
  - **Pocket Universe:** babies are born under the dome on Ares and on Maple Street, and chicks hatch in the Icebridge thaw.
- **Ages you can see.**
  - Children are small and teenagers lanky.
  - Elders are grey, stooped, walk more slowly and carry a cane.
  - A baby is carried by someone from its home, or sleeps in a pram.
  - Portraits show the current age.
- **Fewer, weightier changes between people.**
  - At most 53 relationship changes in any year, down from about 400. A friendship or a feud now lasts, and each change says why it happened.
  - A storylet rests longer each time it has been told, and is told as "… again" and then "… once more". The second great storm remembers the first.
  - No storylet title is told more than 3 times in three years (was 17–18).
- **Legends.**
  - Every person has a page of their life, opened from their card ("Their story"), from the book, or with L.
  - It shows at most 20 lines: when they came, where they worked, whom they loved and fell out with, what they built and what happened to them.
  - Each line shows its cause softly underneath: "because you said “Go for it”", or "after the storm".
- **Moments as panels.**
  - Weddings, births, comings of age, farewells, deaths, storms weathered, works opened and festivals are drawn as a three-panel strip in the scene's own look: before, the moment, after.
  - Each strip is captioned by the World with its people, place and season.
  - A new moment shows once and can be dismissed. The book keeps every moment (M opens the newest), and a strip can be saved as a picture.
  - Tiny Society has 13–37 moments a year, never more than one a day. Building them adds about 1 ms to a snapshot.
- **The almanac.** Each New Year the World writes a page: who came, who moved away, who was born and who died, what was built, and the year's best moment. It sits at the top of the drawer; Y opens it.
- **Pack protocol v7:** a new `story` request asks a World for a legend, a moment or an almanac, and changes nothing. A snapshot may also carry ages, its latest three moments, the almanac and how many days a year has. All of it is optional; an older Pack is never asked.
- **Chinese:** every new line is in both catalogs as a whole sentence. Over three years at most 0.02% of the lines a player sees are partly English.
- **World codes stay small:** a three-year code is 47,845 characters, under the 50,000 bar, with ages and families included.

## v0.21.0 (2026-09-29)

**Worlds from `v0.20` open and carry on.** Tiny Society stays `0.13.0` and Pocket Universe `0.30.0`. Homes, routines, where works stand and the seasons are all worked out from what a World already holds, so nothing new is recorded and an older World looks new at once.

The v0.20 review found a World that lived but did not show it. At day 600 the harbour looked as it did in its first month: sixteen people stood in a row, the 62 works it had finished were nowhere to be seen, and at ten at night everyone was still outside. This release is the first of three that change what World Machine is, and it is about the place: the harbour you see now grows, keeps a day, and has one look and one sound of its own.

- **A harbour you pan along.**
  - Tiny Society is now four and a half screens wide, in three districts: the quay and lighthouse, the square, and the school on the hill. Each Pocket Universe place is two and a half to three screens wide.
  - Drag, scroll sideways or use ⇧← and ⇧→ to pan. Zoom right out to see the whole place as a postcard.
- **Everything built stands where it was built.** Every finished work has a place of its own that never moves, and it rises into view when it is finished. At day 1,080 a warm player's harbour shows 48 works, against a handful before, and each Pocket Universe place shows between 35 and 51.
- **Everyone has a home and a day.**
  - Every resident has a home. Couples share one and children live with a parent.
  - Homes differ: one or two storeys, gable or hip roof, porch, lean-to, shutters, window boxes. Some stand further back.
  - People walk where their day takes them by the Mac's clock: to work, to the pub of an evening, to the square on a festival night.
  - At night they are home, seen only as a shape in a lit window. On an ordinary night nobody is outside at ten, where everybody was.
- **Seasons change the place.**
  - Blossom in spring and leaves in autumn; frost and then snow on roofs and ground in deep winter, and a few days of ice at the harbour's edge.
  - Dust drifts on Ares, and Icebridge freezes and thaws.
- **One look: a lit paper-and-paint diorama.**
  - The still parts of the scene are painted once, in the background, and faded in when ready:
    - light that moves with the hour and a rim of light at dawn and dusk;
    - soft shadows cast away from the sun;
    - paper grain, and distant hills fading into the sky;
    - windows that glow at night and shimmer on the water.
  - People and things are alive on top of it:
    - steps with a little squash and stretch, feet that stay put, heads that turn to whoever speaks;
    - coats and hair on springs, boats that bob, smoke that drifts with the wind.
  - Reduce Motion stills all of it.
  - The window never waits for painting: the longest frame measured in the three-year benchmark is 10.5–12.4 ms.
- **The book shows faces.** Every entry is drawn as the person, place or thing it is, not a grey figure.
- **One sound, made as you listen.** Sound is now made in the app, in stereo, as it plays, instead of from pre-rendered loops.
  - **Landscapes:**
    - Tiny Society: the sea swell rising with the weather, gulls by day, rain on roofs, and a crowd on festival days.
    - Ares: the dome's hum and dust wind.
    - Maple Street: passing cars and an arcade through a door.
    - Icebridge: creaking ice and penguins.
  - **Music** follows the hour note by note from each World's own tune, and follows a change of hour or weather within about a second.
  - **A note for every act** in the World's key: an answer, something placed, a letter, a keepsake, a card turned, the drawer opened. Each has four versions, never the same twice running.
  - In the render graph a sound starts within 15 ms of what caused it. A minute of it has no clicks, and all of it takes about 2.5% of one core.
- **Chinese in whole sentences.**
  - Lines are now translated as whole sentences with their names and numbers filled in, not glued from fragments. Over three years no line a player sees in either Pack is left partly English (was 2–5%).
  - People keep their names in Latin letters; places and things have Chinese names.
- **Files.** `.world` is declared as a compressed document, and `.worldcode` files open in the app from Finder.
- **Pack protocol:** a snapshot may carry the panorama's width, districts, season, ground and ice, and each item where it stands, its home, its day and when it was built. All of it is optional, so older Packs and apps send and ignore none.

## v0.20.0 (2026-09-29)

**Worlds from `v0.19` open and carry on.** Tiny Society stays `0.13.0` and Pocket Universe `0.30.0`; a World saved by `v0.19.1` opens, keeps its history and plays on under the new rules.

The v0.19 review found a town that only a yes-sayer could build, a third year that ran out of new things, three Pocket Universe places that were one place in three coats, and half the app hidden from a newcomer. This release works on the four parts of the 1.0 plan that need nobody's decision but ours.

- **Your choices make the town.** Measured over three years with four scripted players (the first answer every time, the last, never answering, and never playing):
  - **Tiny Society:**
    - works finished 62 / 29 / 19 / 18 (was 51 / 0 / 0 / 0);
    - couples 6 / 5 / 4 / 2 (was 7 / 0 / 0 / 0);
    - who lives there, what the town has and how people think of each other differ for every player.
  - **How it works:**
    - someone let down too often leaves;
    - a visitor nobody answers moves on;
    - a harbour that keeps hearing "not now" starts its own works;
    - asking, waiting and falling out each end a romance differently;
    - every question has at least two answers that change something (was 79%);
    - a birthday is a party, a gift, a cake or a card.
  - **Pocket Universe:** the same holds. A player who never answers still sees 28–35 works in three years (was 2), and arrivals and departures follow how you play.
- **Something new all three years.** In Tiny Society at least 12 new kinds of thing come in every 30 days of year three (was 2–7), no line is said more than 17 times a year (was 43), and year three brings 26 new works instead of another coat of paint.
- **Three Pocket Universe places, not one.**
  - Each place has its own turns of the year:
    - Ares every 50 days, with the dust windows;
    - Maple Street with the school year and New Year;
    - Icebridge with the thaw and the freeze.
  - Each has its own works (32, 50, 38) and eras (8, 9, 9), a gauge of its own (stores, street fund, fish vault) and four new festivals. The turns go on for as long as the World does: the last turn before day 1,080 now falls after day 1,040, where the old turns stopped at day 480.
  - New lines hold at 58% or more in every 120 days (was 32–35% by year three).
- **A first hour you can find.**
  - Every icon names itself on hover, in English and Chinese.
  - After the first minute, one pointer at a time shows something not yet used (your hands, the cards, the drawer, zoom, letters, the strip), never over a card or anyone speaking, and never again once it has been used. What has been shown is kept with the app's settings, not in the World.
  - Zoom has on-screen buttons, keys and pinch.
  - The World window has **Share** (World code, invite a guest) and **Show as Strip**.
- **Fast at three years** (measured on a busy Linux machine):
  - opening a World from a click takes 120–150 ms (was 330–470);
  - each thing you do takes 26–41 ms (was 331–444), or 61–106 ms through the Pack program including the save (was 843–1,140);
  - a three-year World stays under 100 MB after 20 actions (was 186–232 MB);
  - Home lists ten three-year Worlds in 40–49 ms (was about a second).
  - How: a change runs on the open World after a checkpoint and rolls back if the save fails; a save writes only what is new; one Pack program serves an open World; the World file starts with a small summary for Home; a World code leaves out what was made and removed within a season (46,000 characters at three years).
  - Snapshot at three years: 13.6 ms.
- **Pack protocol v6:** a Pack can take a checkpoint, roll back and hand over only the events since a point. Packs that speak v5 or earlier still work the old way.

## v0.19.1 (2026-09-29)

**Worlds from `v0.19.0` open and carry on.** Tiny Society stays `0.13.0` and Pocket Universe `0.30.0`; the fixed Pack programs replace the installed ones in place.

- **Long Worlds open again.** A World's whole history went to its Pack as one uncompressed message capped at 16 MB, so a Tiny Society World stopped opening at about day 660 (about five months of real use) and Maple Street at day 1,020. **Pack protocol v5** sends it compact and compressed: three years of Tiny Society is 2.8 MB, ten years 9.9 MB, under a 64 MB limit; a three-year World opens through its Pack in about 0.8 s and saves in about 0.4 s. A Pack that speaks v4 still opens a World that fits and says plainly when one does not. Tests now open, play and save a World larger than the old limit through the real Pack program.
- **Fixed Packs arrive.** An included Pack whose program differs from the one the app ships is replaced in place, keeping its version, whether it is enabled, and every World made with it.
- **The first minute says hello.** A new World opens with its first greeting (Leo's "Oh, a new face!") before anything else is said, then a first question once it has been heard; the story so far no longer says you were away. The first-minute tests check the greeting itself: 5 s in Tiny Society and 13 s in Pocket Universe, the first choice at 20 s and 29 s, the first keepsake at 29 s and 38 s.
- **Fixed:** in Tiny Society, spirits at their lowest never brought a chapter's end forward, so a town could sit at its lowest for more than a week.
- **CI** now runs the interface's 71 tests and clippy on it and the app, and builds the app on a Mac whenever any crate, System or World changes.
- **Docs:** a World catches up at most 28 periods a return (a week away), not seven; opening a three-year World from a click takes 300–360 ms on the machine this was measured on.

## v0.19.0 (2026-09-28)

**Worlds from `v0.18.0` do not open.** Tiny Society moves to `0.13.0` and Pocket Universe to `0.30.0`: letters, firsts and what people have heard are now kept differently, and an older World would open with an empty letter box and book. Start a new World.

The v0.18 review played three years of each Pack. The second year held; the third did not: from about day 400 the harbour's ladder of works stalled on one rung, letters came almost every day, a quiet day came once a week, and a three-year World was a 30 MB file. This release keeps a World going for three years, makes it small, and moves everything the app is built on to its latest stable version. Everything in it is still made by the program.

- **Works keep moving.** A question that builds towards an unfinished work is asked whenever no such question is open, whatever else people want, so the ladder no longer waits behind a want. Measured over 1,080 days by a warm player: in Tiny Society a work finishes at least every 41 days and no rung waits more than 3 days to be asked (it stalled for 709 days before); in each Pocket Universe place a work finishes at least every 53 days and no rung waits more than 27.
- **A third year, and more.**
  - **Tiny Society:** in year four the school gets a second teacher; in year five Leo retires to the quay and his boat, the Kittiwake, passes to Mia; from year six newcomers marry, move back to the mainland, or move in. A fourth round of the ladder hangs lamps and bunting on each work. The mainland fish market restocks when it runs low, so the harbour fund can always pay for the next part. At least 58% of what people say is new in every 120 days up to day 1,080.
  - **Pocket Universe has years of its own.** On Ares, Ines takes over the greenhouse and the relay crew rotates; on Maple Street, Lena gets the arcade's keys and Ray's kid starts at the high school; on Icebridge, Tuk fledges and Piko passes the lantern on. Each year adds a festival chosen by the one before (twelve new ones), and each place's ladder gains two rounds, "light up" and "add on". 70–75% of what people say in the second year is new.
- **Fewer letters, no quiet days.** Letters come at most twice a week, each with fresh news from the year or a memory of the writer's own. A day that would bring nothing instead brings a first: a corner of the place you have not seen, someone's first word on something they have never mentioned, or an evening two people spent together; firsts never run out. The book has a Firsts shelf. Over 1,080 days: at most 2 letters in any week and no quiet days in Tiny Society, at most one in any 120 days in each Pocket Universe place.
- **Saves a tenth the size.**
  - A World file is written in a compact form and compressed: a year of Tiny Society went from 9.6 MB to 0.7 MB, three years from 30 MB to about 2 MB. Every save also keeps a checkpoint of the World each season; opening from it is exactly the same World as replaying the whole history, which stays in the file.
  - **World codes** now start with `wm2:` and carry the latest season's checkpoint and the events since: about 48,000 characters at three years, instead of a whole history. `wm1:` codes still open.
  - **Pack protocol v4:** opening a World may carry its checkpoint. A Pack that speaks v3 or older still opens a whole saved World; a code it cannot open says it needs a newer Pack. A Pack installed into the catalog keeps the protocol it declared.
- **Snapshots at three years.** History is read by kind through an index, not event by event: letters, keepsakes, firsts, the book and the briefing no longer walk three years of events. A three-year snapshot takes about 11 ms in release on the machine this was built on, down from 20–53 ms.
- **This Mac's own model.** On macOS 27, **Settings** offers the model built into the Mac (through its `fm` program) as the World voice, once the app has checked it works: free, offline, and held to the same rules as any other model's answers; anything it will not or cannot answer leaves the World's own words. Pocket Universe narrates returns with it too. **Settings** also has a field for the Claude model a key uses (default `claude-sonnet-5`).
- **Latest everything.**
  - GPUI from Zed v1.21.0, Rust 1.98.1, current crates (sha2 0.11, base64 0.23), macOS 15 and 26 CI runners.
  - **A window nobody can see draws nothing:** the World window and the strip stop drawing and keep no clock while covered, minimised or on a sleeping display, and draw at once when shown.
  - **Cards spring in** and the strip's letter drops with a small bounce; Reduce Motion stills both.
  - **VoiceOver:** every button, answer, list, tab and region now carries a role and a name. Before, elements with only a label were not exposed at all.
  - **Chinese speech** never starts a line with closing punctuation.
  - The World voice turns thinking off where the model allows it, reads a refusal as no answer, and Pocket Universe's narrator gets its lines back as structured JSON.

## v0.18.0 (2026-09-28)

**Worlds from `v0.17.0` do not open.** Tiny Society moves to `0.12.0` and Pocket Universe to `0.29.0`. Keeping earlier Worlds working is out of scope by decision: the carry-forward machinery is removed; start a new World.

The v0.17 review played sixteen months of each Pack. The first month was good; after it the World ran out of purpose: everything it worked towards was finished by day 90, a keepsake came almost every day, half the book was out of reach, and Pocket Universe asked the same two leftover questions on 188 days. This release cuts the product down to one, gives it a second year, and puts it on your desktop. Everything in it is still made by the program.

- **One product.** Twenty-one packages are gone: the demonstration apps, Micro Company and Future Archaeologist, and the query, CLI, investigation, agent-tool, analyst, strategy and lineage crates (138,000 lines of Rust down to 102,000, with everything new in this release). Branch, What if, Compare and the Analyst are gone from the app. Pocket Universe's first design (era, pressure, succession, legacy, drift and the minds that drove them) is removed, and its story is told by the same lives, storylets, hands and calendar Systems as Tiny Society's; its two gauges are the ones its answers move. A test checks every gauge can be moved.
- **A second year.**
  - **A ladder of works.** After the pier and the lamp, the harbour builds fourteen works (a bandstand, a sea wall, a school garden, a clock, a boathouse, a fountain…), then paints each, then plants flowers round each: one is always under way, a part every fortnight or so. Each Pocket Universe place, once its first three goals are done, builds eight works of its own (a meeting hall, a store for the lean months, a lookout…), then mends and decorates each: about eleven a year.
  - **The years turn.** Mia finishes school and starts with Evan; Leo hands the Anchor Pub to Sofia; newcomers settle for good; and each year adds a festival chosen by what the year before was like (Builders' Day for a year of building, the Garden Fair for gardens, the Neighbours' Supper for friendships, the Regatta for a quiet year).
  - **A year ago today.** People remember, on the day, what happened a year before: a friendship, a festival, something you made.
  - **Letters have a box of their own** in the drawer and the book, and are not keepsakes. **Keepsakes are rare again:** at most three in any week, one of them left for you as each season turns, going round everything that can be left.
  - **No question more than six times a year.** Storylets rest after six askings in a year; a person does not ask the same thing within two months; Mara asks how to reopen the bakery for two days, then opens a counter herself.
  - **Things you made get used a couple at a time,** and people say something different each time, naming what and where.
  - **Measured** by a warm player over 480 days (answering the first question, making something new every third day): never a day without a work under way, 93% of the book found within a year (each silhouette says how), at most three keepsakes in any week, no question asked more than four times in a year, and 69% of what people say in the second year new, against 45% in `v0.17.0`. A test holds each.
- **Suggest.** Hands has a new verb: suggest a picnic, a market or a dance. The place decides who comes, from how people think of you and their spirits, and the weather decides whether a picnic is rained off; it brings people together and replays the same. The same idea rests a week.
- **Host.** **World → Invite a Guest** brings someone from another of your Worlds for a visit: they bring a letter for the letter box and leave a postcard of their place. The other World is only read from the library's listing; the visit is an Action in the World they visit, checked like any other.
- **On your desktop.** **World → Show as Strip** (⌥⌘S) puts a World in a band along the bottom (or top) of a screen, on any display, in front of other windows if you like. Residents take turns walking its length, the day's letter drops in as an envelope you can open, and a double-click opens the full window. The strip draws only while someone walks, at most 12 frames a second, and not at all when nothing moves; a test plays ten minutes of it.
- **Share a World.**
  - **Postcards:** the World window's **Postcard** (or C) saves the scene as a card with a line someone said at that moment, their name, the World and the day.
  - **World codes:** **World → Copy World Code** or **Save World Code…** gives a World's whole history as text (`wm1:…`) or a `.worldcode` file. **File → Open World Code…** or **Paste World Code** opens it as a visit: a read-only copy that cannot change the original. Tests reopen a code event for event and check a visit writes nothing back; a damaged code is refused in plain words.
- **The return, fixed.** Every beat of the film has words (a beat without any is left out, and its words no longer fade in from nothing). Fog is drawn as soft veils, so nothing shows as bands when the camera is close; a test checks there is no hard edge at any zoom. The ridge shows only the latest five works.
- **Chinese** covers the new text: 96% of what sixteen months of Tiny Society shows is fully in Chinese; a test holds it at 95% over 480 days.
- **Pack protocol:** a snapshot may carry `letters`, and an intent may be `host` (a guest's name, home, letter and gift, each cut to 280 characters). The carry-forward fields are removed.

## v0.17.0 (2026-09-28)

**Worlds from `v0.16.0` open and carry on.** For the first time a release keeps every World the last one saved: Tiny Society moves to `0.11.0` and Pocket Universe to `0.28.0`, and each opens its `0.10.0` and `0.27.0` Worlds with their whole history and goes on under the new rules. From now on no release may leave a World behind.

The v0.16 review found `v0.16.0`'s craft in the wrong place and short-lived: a first launch opened the plainest World, more than half of a month's days brought nothing new, and eight of the last ten releases had thrown players' Worlds away. This release turns the showcase into a World you keep. Everything in it is still made by the program.

- **You begin in Tiny Society.** A first launch opens the harbour, the World with the most craft. Pocket Universe's places are shown to choose from as they will first stand, people, buildings and all, drawn the way the window draws them, instead of bare hills.
- **Something new every day.** On any day that brought you nothing to keep and nobody new, someone you have not met comes over to say hello, or, once you know everyone, someone writes to you: their first letter is a keepsake of its own, later ones bring something small, in their own words of the day. While you are away you come back to a letter. Both Packs are tested to bring something new on each of the first 30 days, with at least four keepsakes, to a player who only answers questions. Each Pocket Universe place gains a mid-year festival so a dated day comes at least every two weeks.
- **Never lose a World.** A Pack version names the earlier versions it carries forward; the host, Home and a Pack process all open such a World with it. Its history is kept exactly as recorded, since every Event already holds what it changed, so nothing is decided again. Worlds saved by the real `v0.16.0` are kept as fixtures, and a test opens each, plays 30 more days and checks nothing was lost.
- **A finished surface.** Soft contact shading under every building, thing and person; the foot of each wall darkened; a fine ink rim on each layer of land; a haze over the ridge; a colour grade that eases hour by hour (every hour its own); people standing at three depths, the nearer ones larger; grass, flowers, stones, a fence and a worn path in front of them, and reeds at the water; and scaffolding rising on what the place is still building, instead of a grey box.
- **Portraits drawn as the scene draws them.** A question's card shows the person's own drawing (a bearded Jonas in his sou'wester, not a generic face), with their mood, and a mouth that moves while they ask.
- **Music with memory.** Every World has a tune of its own, made from its colours, which the day plays in phrases (stated, answered, turned about, stated again, ending home) and the evening hums slowly. A festival day brings a quicker step, bells and a soft tap on every beat. Whoever asks you something is announced by three notes of their own.
- **Pocket Universe at parity.** Its six core residents (Nia and Tomas on Mars, Lena and Max on Maple Street, Piko and Miri on the ice) each have a style sheet, 162 to 200 lines of their own, and five friendship moments and a keepsake that are theirs alone. Pocket Universe is shown in Chinese: 98.9% of what a year of its places shows is fully in Chinese; a test holds it at 95%.
- **Lighter snapshots.** A snapshot carries only the voices a screen can show, not every one a World has kept: a year-old Tiny Society snapshot went from 19 ms to 14 ms on the machine this was built on.
- **Pack protocol:** a choice may carry a `preview` of the World it starts, a descriptor `carries_forward` earlier versions, and a calendar says whether a festival is `festival_today`; all optional, so older Packs and apps send and ignore none.

## v0.16.0 (2026-09-28)

**Worlds from `v0.15.0` do not open.** Tiny Society moves to `0.10.0` and Pocket Universe to `0.27.0`, because friendships, building and the start of a World all changed. Carrying older Worlds forward is out of scope by decision; start a new one.

`v0.15.0` had a World that was alive underneath and thin on the surface: flat people, 25 frames a second, no music, everyone confiding the same secrets. The v0.15 review scored every part of the product against the best cozy living-world games and planned two craft releases. This release does both, and everything in it that would usually need an artist, a composer or a writer is made by the program itself: people are drawn from code, the music is synthesised from each World's colours, and the lines, scenes and Chinese translation were generated and are held by tests.

- **It moves like a living thing.** In front, a World is drawn at the display's own rate (60, or 120 on ProMotion), and not at all behind other windows; with Reduce Motion on it drops back to a few frames a second. A busy frame's drawing work is under 4 ms in a benchmark, and a lint keeps every move eased.
  - Everyone has idle behaviours between walks: looking around, stretching, sitting, a task at their work.
  - Click someone and they wave and hop; click a building or a thing and it bounces.
- **People you can read.** Each resident is drawn from a generated outline of their own (hair, hat, build, coat; no two share one), with a face that shows how they are: content, happy, sad, cross, or thinking while they ask you something. Three layers of hills and cloud move at different speeds as the camera pans, and a light grade warms the day and cools the night.
- **Music that tells the time.** Each World's music is made from its colours: soft chords always, a plucked day tune that rises with the morning, a slow evening tune as the light goes, each of the day's 24 hours a mix of its own and the weather thinning it. Everyone who speaks babbles in their own voice, pitch and timbre their own, rising at a question. Every small sound comes in three versions played in turn. Settings has separate levels for music, landscape, voices and ticks.
- **The first minute.** Someone comes over and says hello as a World begins. Your first thing made earns a keepsake from whoever saw it, shown for a moment before it goes into the drawer. Speech shows at most two lines at a time, a long line said a page at a time, and no card is longer than two lines. A timed first session checks a greeting within 20 seconds, the first choice within 60 and the first keepsake within 5 minutes, in both Packs.
- **A voice for everyone.** Tiny Society's eight core residents each have a style sheet (the words they reach for, the ones they never use, how they open and close a line) and between 165 and 236 lines of their own. A friendship now opens five moments that are each person's own: a first warmth they share unasked, a secret, an invitation somewhere of theirs, a favour, and a keepsake. Everyone else, in both Packs, takes their five moments and keepsake from their two traits. A moment that has waited grows more pressing, so a close friendship's five come in weeks.
- **World voice keeps to what a person knows.** A model's answer is declined if it speaks as a machine or of its instructions, names something from the world outside (even when you bring it up), names someone or somewhere the person was never told of, or is not plain speech. The World's own answer stands instead, and the record says it was declined. 200 prompts written to pull the voice out of the World, answered by a model that goes along with every one, are all declined; answers that keep to the World are taken.
- **Build anywhere, and it matters.** Twenty things to make in Tiny Society and in each Pocket Universe place, eight of them new shapes (a well, a swing, a fountain, a signpost, a birdhouse, a planter, a statue, a postbox). Click open ground while placing and it stands right there. Take back what you just made or moved the same day (the pill, or ⌘Z), with what it cost returned. Benches get sat on, lamps and wells gather people of an evening, and a grown garden sends you something from it to keep. **Photo** saves the scene to Pictures.
- **A book of everything.** The drawer keeps a book of keepsakes, people met, things made and festival days: at least sixty entries in Tiny Society and in every Pocket Universe place, found ones drawn in colour, the rest a silhouette with a hint.
- **Goals you can finish.** The pier and the lamp are civic works the harbour fund pays for, so a player who says yes to what the harbour can afford finishes both within a year. Pocket Universe's goals are finished by such a player in every place.
- **In Chinese.** The app, the Systems and Tiny Society can be shown in Simplified Chinese: about 4,600 catalog lines plus every line the core residents can say, matched a sentence at a time with names and things filled in. Over a year of play, 97% of what Tiny Society shows is fully in Chinese; a test holds it at 95%. **Settings → Display** chooses the language (or follows the Mac), text size from 100% to 200%, and more contrast (or follows the Mac's Increase Contrast).
- **Keyboard and VoiceOver.** H opens your hands, P takes a photo, ⌘Z takes back, ⌘I opens the drawer, arrows and Return work the cards; the controls on the scene, and every person and place, carry VoiceOver labels.
- **Fixed:** a birthday question that came round again said "{name}" instead of whose birthday it was.
- **Pack protocol:** a snapshot may carry a `book`, a canvas item a `spot` along the ground and a `mood`, and a drawing part the `moods` it shows in; all optional, so an older Pack sends none. Eight new mark shapes cross the wire; an older app draws them as a house.

## v0.15.0 (2026-09-27)

**Worlds from `v0.14.0` do not open.** Tiny Society moves to `0.9.0` and Pocket Universe to `0.26.0`, because friendships now open doors, people remember what you did, and a new World begins differently. Carrying older Worlds forward is out of scope by decision; start a new one.

In `v0.14.0` people remembered what you said, but nothing you built up with them paid off. Standing was a mark in a card that nothing read, nobody remembered what you had done for them, and a question came round again in exactly the same words. This release learns from *Stardew Valley*, *Animal Crossing*, *Crusader Kings III*, *Dwarf Fortress*, *Wildermyth*, *RimWorld*, *Neko Atsume* and *Townscaper*; the review is in docs/REVIEW_v0.14.md.

- **A friendship opens doors.** Once someone likes you, they tell you something they have told nobody. Once they think the world of you, they offer you a favour (a good word with a friend, or help for whoever is struggling), and a little later give you something to keep. Each happens once per person in a World.
- **A grudge closes them.** Someone who has turned against you stops asking you for help, and lets it show: "Oh. It's you." Saying sorry mends some of it.
- **People remember what you did.** The first time someone sees you on a day, they bring up what you did for them, not only what you said:
  - an answer you gave them: "When I asked you yesterday, you said “Pay Evan to mend it”. The children can hear themselves think now.";
  - something you made that they saw: "The bench you built by Harbor yesterday. I use it most days.";
  - a present, an evening out, a secret you kept, a day off you gave them.
- **Someone says what they make of what you make.** Build, plant or put something up, and whoever is nearby says so on the spot.
- **What you made is yours.** Festivals are told with it ("…, around the bench you made"), and a chapter's ending says what you built that chapter.
- **A question never comes round in the same words.** The second time, and every time after, it opens differently and says how it went last time: "Here we are again. Last time: Evan mended the school roof. The roof's dripping on the desks again." Questions that have never come up are favoured, so nothing in the deck waits behind the rest for long.
- **Every return brings a keepsake.** Come back after a period or more and someone who thinks well of you has left you something (a note under the door, a sketch, a photograph) with a line about what happened while you were away. The return ends on it, and the drawer keeps every keepsake you have been given.
- **A new World opens on the place.** No question waits on top of the scene. Build something first; someone says what they make of it, and the first question comes straight after. If you do nothing, the first question comes when the first period passes.
- **Measured.** Tests play a friendship up and a grudge down with one person in each Pack and every seed, and check:
  - each door opening once, in turn, and the keepsake reaching the drawer;
  - nobody with a grudge asking for help, and the cold shoulder showing;
  - an answer and a deed brought up within three periods;
  - what you made named in a festival and a chapter's ending;
  - every return of one to seven periods ending on a keepsake;
  - no question asked in the same words twice running, over a year, three ways of playing;
  - for a player who answers, nothing that could come up waiting more than 60 days (the calendar's days aside).
- **Pack protocol:** a snapshot may carry `keepsakes`. It is optional, so a Pack that sends none shows an empty drawer.

## v0.14.0 (2026-09-27)

**Worlds from `v0.13.0` do not open.** Tiny Society moves to `0.8.0` and Pocket Universe to `0.25.0`, because their people now hear and remember far more and their festivals remember earlier years. Carrying older Worlds forward is out of scope by decision; start a new one.

In `v0.13.0` you could talk to anyone, but they understood only about half of what people ordinarily type, and remembered none of it the next day. With World voice on, the window froze while the model thought. This release is about being understood and remembered.

- **People understand far more.** The conversation System hears 28 kinds of thing instead of 16:
  - how someone's day has been, and who they are;
  - their family, what worries them, and the weather;
  - what is coming up, by name ("Are you going to Lantern Night?");
  - a present, who their friends are, and what is wrong between them and someone else;
  - an invitation for a drink or a walk, what they think of you, and small talk ("ok", "haha").

  Names are recognised in Chinese as well as English (诺亚, 玛拉, 面包店), and places by other names ("harbour" for Harbor).
- **What someone says about a person comes from what happened between them.** Ask Mara about Leo and she says what she thinks and when they last fell out or made up. Ask why she is angry with him and she tells you in her own words.
- **People remember what you said.** The first time someone sees you on a day, they bring up what you said before:
  - "Thank you again for the flowers yesterday."
  - "You asked after Leo the other day. Leo's worried about money."
  - "I did talk to Noah, like you said."
  - "I haven't forgotten what you said yesterday."

  A present warms someone, and an invitation eases loneliness if they accept it.
- **See where you stand with someone.** Their card shows five marks and a few words: "Getting to know you", "Likes you", "Thinks the world of you", "Hurt by what you said". Ask "What do you think of me?" and they tell you.
- **"How are you?" is said differently from day to day.** The same state of things is put several ways, and an answer no longer repeats the same person twice.
- **World voice never freezes the window.** With the voice on, the app asks the model itself, off the window's thread: the person's card shows your words and a thinking "…" while the scene keeps moving. After 12 seconds, or if the model has nothing usable, the World answers in its own words. If you take a turn or branch while they think, the answer is dropped rather than recorded in a World that has moved on. The model's answer is still only a proposal that the World's rules check.
- **Festivals remember last year.** The second time a festival comes round, it is told against the first: "The whole harbour turned out for Spring Clean, bigger than last year, with 2 new faces among them."
- **Drawn with each place's own pictures.** Flags, bunting, lanterns, stalls and tents put up for a festival are drawn by each Pack in its own colours: harbour red and navy, Mars orange, Maple Street neon, Icebridge ice blue. Home's covers draw a World's people and buildings with its own drawings.
- **Measured.** A corpus of 428 everyday phrases in English and Chinese is heard without a miss by the System and by both Packs, in every seed. On three sets of new phrases written before any tuning for them, 27%, 25% and 45% were not understood and up to 13% misheard, before they were added to the corpus. Other tests check:
  - people remembering what they were told;
  - the standing moving with what is said;
  - no clause repeating within an answer, and "How are you?" not opening the same way on more than half of 30 days;
  - a model that takes too long not being waited for;
  - an app asking the model itself while the World still decides;
  - festivals told differently in their second year.
- **Pack protocol v3:**
  - `say` may carry `ears`: the World's own hearing, a model's response the app already has, or the World's own rules only.
  - A new request, `hear`, returns the prompt a model should be asked, and changes nothing.
  - The app sends `hear` and `ears` only to a Pack whose manifest says v3; a v1 or v2 Pack hears as before.
  - Canvas items may carry a `standing`.

  Everything new is optional. A World file keeps its cast's drawings for its cover.

## v0.13.0 (2026-09-27)

**Worlds from `v0.12.0` need exporting first.** Tiny Society moves to `0.7.0` and Pocket Universe to `0.24.0`, because their people can now be spoken to, their year is longer and has festivals, and they draw with their own pictures. A World made with the older Packs reports that it needs a Pack this build does not have; export it before updating to keep its history.

`v0.12.0` gave people lives and the player hands, but you could still only ask three fixed questions, a year was forty days of four ten-day seasons, and everyone was drawn from the same few shapes. This release lets you talk to the place and gives it a year and a look of its own.

- **Talk to people in your own words.** Click someone and type whatever you like: "How's the bakery?", "What do you think of Leo?", "You should make up with Noah", "Your bread is wonderful", "对不起". They answer in their own voice from how their life stands: their day, their friends and grudges, their worries, the news, what they need. What you say can move people: a kindness warms them once a day, a sharp word is remembered until you apologise, company eases someone lonely, and advice to make up with someone is taken by someone who trusts you, or refused. The conversation shows in their card and over their head, a need can be granted with one click, and no time passes. Every exchange is recorded like any other change, so a World replays without hearing anything again.
- **World voice speaks for people.** With the World voice switched on in Settings, people answer in a language model's words, through the local program or the API key already set up there. The model is told how the person's life stands and only proposes what they meant and what they say: a meaning outside the closed set, a name nobody has or anything that is not plain words is replaced by the World's own answer, and the rules still decide what the words do. Without the voice, people answer in the Pack's own words and nothing leaves the Mac.
- **A year with a shape.** Seasons last a month, so a year is 120 days. Each place has about fifteen days on its calendar: festivals people get ready for days ahead, and days that simply arrive. The harbour has its Spring Clean, Blossom Walk, Boat Blessing, Midsummer Fair, Lantern Night, Harvest Home, Apple Pressing, Bonfire Night, school play, Midwinter Feast and Year's End Swim, and the swallows, mackerel, geese and first frost. Mars, Maple Street and Icebridge each have a year of their own, from Landing Day to Halloween to the Aurora Festival. How a festival goes depends on the place: its spirits and what you have put up. Something goes up for the day, people mix, and the harvest is as good as what was planted. The drawer shows the season and what is coming up, and people mention it when asked for news.
- **Every place drawn as itself.** Packs now ship their own drawings. The harbour has a striped lighthouse, a bakery with an awning and loaves in the window, a timbered pub with a hanging sign, and a school with a bell and a clock. Jonas wears a sou'wester and a beard, Mara a baker's hat and apron, Noah a flat cap, Emma glasses and a bun. Mars has a dome habitat and a hydroponics greenhouse, Maple Street a neon arcade and a radio station with its mast, and Icebridge an arch of ice, a Fish Vault igloo, a council hall and penguins in scarves. People stand, walk, work with their hands, gesture while they talk and throw their arms up at a festival.
- **Light and a camera.** Buildings and people cast shadows away from the sun, long at dawn and dusk and short at noon, and lit windows glow after dark. The camera moves in on whoever you talk to, the scroll wheel zooms in on the place around the pointer, and Escape pulls back out.
- **Instant at any age, now for snapshots too.** A year-old World's snapshot takes about 9 ms in a release build, down from 20. Detail panels read an index kept as events are recorded, and History is told from the latest 1,200 events.
- **Measured:** new tests check each Pack:
  - People answer seven kinds of question differently in both Packs and every seed, and an exchange survives a reopen without passing time.
  - In a year, something is on the calendar in every fortnight and every season has at least three festivals.
  - Planting changes the harvest.
  - Every shipped drawing is drawable.

  The conversation System has its own tests for hearing, what words do, and what a model's proposal can and cannot change. The year-long, consequence and story-density tests from earlier releases still hold.
- **Pack protocol:**
  - A new intent, `say`, carries what the player says to someone.
  - Snapshots may carry `exchanges`, `drawings` and a calendar `season` and `coming`.
  - Canvas items may name a `drawing` and a `stance`.
  - Capabilities gain `talk`.

  Everything new is optional, and a Pack that sends none of it reads as before. Two new Systems sit outside `world-core`, `conversation` and `calendar`, and a new crate, `world-voice`, reaches a model for Packs that are given one.

## v0.12.0 (2026-09-27)

**Worlds from `v0.11.0` need exporting first.** Tiny Society moves to `0.6.0` and Pocket Universe to `0.23.0`, because their people now live their own lives and the player can build in them. A World made with the older Packs reports that it needs a Pack this build does not have; export it before updating to keep its history.

In `v0.11.0`, a harbour asked nothing new after about 75 days, and every chapter went round the same three climaxes. The player could only answer, and a year-old World took a quarter of a second a turn. This release turns a deck of cards into a world.

- **People have lives of their own.** Everyone has four needs (money, rest, company, purpose), two traits and an opinion of everyone else. Every period each person does something about the need pressing hardest, alone or with someone: a pint with a friend at the Anchor, a shift at the bakery, a walk on the cliff path, supper under the dome, a paper round before six, belly-sliding on the ice. What they do together moves how they feel about each other, and friendships, quarrels, couples and making up come of it. What people say over their heads is what they did that day, and nobody's words come round again for a month.
- **Situations come from how people stand.** Two people who have fallen out over a torn net, someone sweet on someone, someone who wants to learn a trade, is short of money, lonely or worn out, a couple to celebrate or in a rough patch, a stranger asking for a room, someone thinking of leaving. Each is made of who, what and over what, so a year keeps bringing new ones. Answers move people on the scene: sent home, brought to the pub, walking out together.
- **The place grows and changes.** Strangers come by and can stay: a fiddler from Galway, a geologist from Phobos, a guitarist off the Greyhound, a fisher from the far floe. People left alone long enough can leave. Pocket Universe's places hold up to eight, and Pocket Universe's own story of the pair stays theirs.
- **Your own hands.** The plus beside the drawer handle opens six things to do besides answering: build, decorate, plant, move, give and invite. Pick a bench, a lamp post, bunting or an apple tree, and the scene lights up where it can go; click a place to put it there. Plants grow through their stages over the seasons, decorations come down after a while, and a present or an invitation reaches the person it is for. Two deeds a period; the harbour's come out of its fund.
- **Weather and life on the scene.** A storm arrives as a storm: the sky and land darken, rain drives in and lightning flashes. Winter brings snow that lies, spring and autumn rain and fog, Mars its dust storms and Icebridge its blizzards, all from each World's own state. Chimneys smoke and gulls wheel over on a fair day. The scene also draws two new things, a bench and seedlings.
- **Chapters that never repeat.** A chapter's ending tells what changed between people ("Jonas and Noah fell out. Emma and Sofia became firm friends."), no two chapters of a World share a title, and only someone let down within the chapter is said to remember it. Everyone in the harbour has a birthday in their own words.
- **Instant at any age.** On a World that has lived a year, a turn with its previews takes 33 to 37 ms instead of about a second. Finding an event no longer reads the whole history, a snapshot describes its latest 400 events in full, previews run on a copy with only recent history, and a period passes on the World itself with a checkpoint to go back to.
- **Different branches become different places.** The World's mood colours everyone's days, and who turns up depends on how the place is regarded, so one different answer at day 10 leads to a different town 90 days later.
- **Measured:** each Pack now has year-long tests. Playing 365 periods three ways, each month from the fourth brings at least eight never-seen situations, no everyday line comes more than three times in 30 periods, how people stand keeps changing, no chapter title repeats, and everyone lives every period. Other tests check the six verbs, and that after a month a third of what stands is the player's. They also check that branches diverge and that weather follows storms and seasons. The story-density and consequence tests from `v0.10.0` and `v0.11.0` still hold.
- **Pack protocol:** commands may carry a `hand` (a deed: verb, thing, where, cost), and snapshots a `weather`. Both are optional, and a Pack that sends neither reads as before. The scene knows two new shapes, `bench` and `sprouts`. Two new Systems sit beside `storylets`, outside `world-core`: `lives` and `hands`.

## v0.11.0 (2026-09-26)

**Worlds from `v0.10.0` need exporting first.** Tiny Society moves to `0.5.0` and Pocket Universe to `0.22.0`, because what you choose now builds, opens and brings people into them. A World made with the older Packs reports that it needs a Pack this build does not have; export it before updating to keep its history.

In `v0.10.0`, whatever you chose, the harbour ended a month with the same fourteen things on its scene, and no question ever followed from an earlier answer. This release is about consequence.

- **A question is one card.** Whoever asks, what they ask ("The biggest storm in years is coming. What do we save?") and its answers are on the same card, like *Reigns*. ← and → lean toward an answer, ↑ and ↓ turn to another question, ⏎ chooses; pointing at an answer leans to it and clicking chooses it. An answer you cannot afford is shown greyed with the reason ("Noah hasn't 60 to spare"). The Pack protocol gains an optional `question` on a command, and `unavailable` with its reason; a Pack that sends neither reads as before.
- **What you choose appears.** Answers stand things up on the scene through each World's own state: Sofia's stall by the pub, bunting for the fête, the first sections of the pier, the lamp on the point, the school's garden, crates, nets, benches on the quay; on Mars the second dome, a beacon, a flag at the edge of the map, a keeper's garden, a tent. Some last, some come down after a while. The scene draws them because the recorded state says so.
- **Questions follow from answers.** Wants have second and third acts: a stall granted leads to "Sofia's stall is thriving", then to Leo finding the pub quiet; a stall refused brings an offer from the mainland. On Mars a seal fitted, a solo trip allowed or a signal answered each come back later. Over 30 periods a third of the questions follow from something you answered.
- **People arrive and leave.** A traveller can make the harbour her home, a fishing family can move in, and on Mars, Maple Street and Icebridge a newcomer arrives when invited. A thread can also send someone away: Sofia, refused her stall, can leave for the mainland.
- **Chapters with a shape.** Each chapter opens on a named pressure (the storm season, hard times, the inspector; the long dark, a breaking point, the call) and builds to a decisive question, and its ending tells how that went and which threads it closed ("The storm we boarded up against. Hammers all night, and it held. Sofia opened a stall of her own.").
- **A first minute and a fair return.** A new World opens on its first question instead of "Let the day pass". While you are away, wants wait for you instead of lapsing into grudges; only what cannot wait happens without you, at most three questions in a week.
- **A deeper deck.** Pocket Universe's deck grows from 17 storylets to the harbour's size, with its own threads and three climaxes, and nothing but the calendar is asked more than twice in 30 periods.
- **The pair and the harbour's spirits never pin.** Two people in Pocket Universe who are as easy with each other as they can be start to grate a little, and the harbour's spirits settle back from either end over a few days.
- **Measured:** each Pack now has consequence tests that play 30 periods always saying yes and always taking the last answer: at least half of all answers change the scene (Tiny Society 38 of 60, Pocket Universe 31 of 60), a third of the questions follow from an earlier answer, no question besides the calendar's comes up more than twice, the two ways of playing end with at least three different things on the scene, a new World opens on a question and a week away lapses at most three questions.

## v0.10.0 (2026-09-26)

**Worlds from `v0.9.0` need exporting first.** Tiny Society moves to `0.4.0` and Pocket Universe to `0.21.0`, because both now have a storyteller that changes what happens in them. A World made with the older Packs reports that it needs a Pack this build does not have; export it before updating to keep its history.

In `v0.9.0`, a harbour played for 30 days asked the player something on one of them, and on Mars trust and tension sat pinned at the ends for the last 15 sols. This release is about having a story every day.

- **A storyteller.** Each World has a director, in the style of RimWorld's. Every period it lets lapse what nobody answered, sees how the World stands, and sets up what comes next: a storm, a traveller wanting a room, a sick child, a hotel's bread order, or on Mars a dust front, a failing seal or a signal from the old lander. When a gauge sits at one end it reaches first for something that eases it. It runs as rules inside each Pack, is the same every time from the World's own state, and what it does is recorded, so a World replays without it. The pacing logic that belongs to no World (what is open, what has rested, chapters, goals) is a shared System, `systems/storylets`, outside `world-core`.
- **Everyone wants something.** Emma wants the school roof mended, Leo a music night, Sofia a stall of her own, Nia a spare seal, Tomas one trip past the edge of the map. Asking *What do you need?* gives their want, and granting it is a choice with a cost. They remember: granted wants make them glad, and a want turned down or left to lapse becomes a grudge they mention when asked how they are.
- **Every period brings a card.** Each day or sol offers something more than waiting, asked by someone and drawn with their face, and letting time pass is one card, said one way ("Let the day pass", "Let the sol pass"). Tiny Society can now be played turn by turn; it used to only move while you were away.
- **People remember, and don't repeat themselves.** Everyday lines come in fives and take turns, so nobody says the same thing twice in a working week. The day after something goes their way, people say so ("Dry desks at last!", "Still thinking about that traveller's stories.").
- **A calendar.** Four seasons of ten days each change the colours of the place: summer warmer, autumn's hills gold, winter pale and frosted. The harbour has market day every week, a regatta in summer, a harvest supper in autumn and coal for the school in winter; everyone has a birthday; Mars has its supply drop and launch window, Maple Street its county fair and Icebridge its great migration.
- **Chapters that end.** A World's story comes in chapters. Each ends on a card of its own that says how it went ("A bitter winter. The harbour kept its bakery. Jonas found his feet ashore. Mara hasn't forgotten being let down."), and the next begins from where it left the World. A gauge that reaches its very end turns the chapter. Every chapter so far is in a chapter book at the top of the drawer.
- **Goals you can see.** The new pier and a lamp on the point in the harbour; a second dome, a relay mast and the map past the edge on Mars. Each stands on the horizon as a pale outline with a pip for every part, filling in as parts are built, and in the drawer under *Building*. Pocket Universe's ridge no longer fills with an unnamed shape every sol: one period in three leaves a mark.
- **The pair never sit at an end.** In Pocket Universe, two people who are as easy with each other as they can be start to grate on each other a little, and a feud wears itself out. A new chapter starts nearer the middle than the last one ended.
- **Fixed:** a Pocket Universe World left alone long enough could fail to move on at all, when the World tried to choose its direction by itself before the pair's relationship had resolved.
- **Measured:** each Pack now has story-density tests that play 60 periods three ways (always saying yes, always taking the last answer, never answering) and check the bar the v0.9 review set: something to decide every period, no line said more than three times in any ten periods, no gauge at an end for more than five periods in a row, the first chapter closed within 30 periods, and the World replaying to the same place without the storyteller.
- **Pack protocol:** snapshots may carry `goals` and `chapters`. Both are optional on the wire, and a Pack that sends neither reads exactly as before.

## v0.9.0 (2026-09-25)

Every World from `v0.8.0` opens as it is: no Pack's rules moved. What people look like, what they say and what they answer is new, written by each Pack from what its World already records.

- **The World fills the window.** The scene is the whole window, and what you act on floats over it. The gauges are a strip over the sky, the moment ("Sol 5") sits beside them, and your turn is a card at the bottom. At rest a World window shows at most 40 words; v0.8 showed about 170.
- **People are drawn, and places are buildings.** Everyone is a small figure in the clothes of their work, carrying what they work with: Jonas in a yellow oilskin with a fish, Mara in her apron with a loaf. On Icebridge they are penguins in scarves. Places stand on the ground as what they are: a dome, a greenhouse, a lighthouse, a bakery with a striped awning. The rover and the boat are drawn as themselves. Names show when something is about someone, or when you point at them.
- **People talk.** Whoever something happened to says it in a speech bubble ("Could you spare something till I'm back at sea?"), and at the end of a day each person says a word about their work.
- **Life goes on between turns.** People walk over to another place and come home, the rover's lights and the windows glow after dusk, clouds drift and the harbour's water moves. Nobody wanders at night, or while they are speaking, asking or in the news. None of it is recorded.
- **Ask anyone.** Click someone to ask how they are, what they think of the other person or how the harbour is, and what they need. They answer in a bubble. When they ask for something, *Do it* makes that choice through the World's own rules.
- **A decision is a card.** One choice at a time, whoever asks it drawn large, and the gauges showing what it would move. ← and → leaf through the choices, ⏎ chooses, Space or *More* turns the card over for the whole account. Choices somebody asks come before letting time pass.
- **Coming back is a short film.** Each beat of a return moves the camera to where it happened, the people in it say their line, and it goes on by itself; *Skip* and *Next* are there if you want them. It ends by pulling back to your turn.
- **Home is covers.** Each World's cover is drawn from its own stage, people and buildings included, so branches no longer look alike. Rename, Export, Remove, What if… and the World a branch came from wait behind a ⋯ that appears when you point at a cover, and behind a right-click. Search and filters appear past nine Worlds.
- **The rest is one ⌘I away.** A closer look at whoever you picked, what happened, how things stand, who lives there and the whole history are in a drawer over the scene.
- **Motion and sound.** Gauges slide to where a turn leaves them, cards rise, people walk, and what gets built grows up out of the ground. With Sound on in Settings, turning a card ticks, a turn passing rings a soft bell, and something new being built plays two rising notes.

## v0.8.0 (2026-09-25)

Every World from `v0.7.0` opens as it is: no Pack moved. The new scene, gauges and choices are drawn from what each World already records.

- **The scene is a place, not a diagram.** People stand at the place they are at, a pair side by side, and walk over when a turn moves them. A relationship is a small bubble (a heart, a crack, three dots) between two faces, not a labelled line; a dotted line joins a pair only when they are apart. The rover, the night bus and the boat stand on the ground. Places never cover each other and no name is cut off. Partners go together; a pair who fell out keep apart.
- **Coming back is a moment.** A return tells what happened one thing at a time, big, with the face of whoever it happened to and the people it is about lit up on the scene ("While you were away · 1 of 2"), then hands over to your turn. Every beat is a recorded event.
- **The stakes are always on screen.** A row of gauges sits above the scene: trust and tension between the pair and how safe their home is in Pocket Universe; people in work, money in town and the bakery in Tiny Society. Hovering a choice lights the gauges it moves and shows where each would end up (▲, ▲▲, ▼). The marks are measured by making the choice on a copy of the World, never guessed.
- **A choice is someone asking.** Each choice shows the face of whoever it concerns (both, for the pair), one line, and the gauges it moves; the rest opens while you consider it. Letting time pass shows a clock.
- **Home is a shelf of living Worlds.** Each World is a large cover in its own landscape with what it has built on its ridge, a badge for how long it has been living without you ("5 sols have passed"), its age in its own unit ("Sol 5", not "time 50"), and its latest line cut at a word. Branches keep their colours. A first launch opens one window, and a World nothing has happened in yet is not listed.
- **Time you can see.** The sky follows your clock: warm at dawn and dusk, dark blue with stars at night. Optional ambient sound (Settings → Sound, off by default) plays a quiet loop made from the World's own landscape.
- **Nothing a player reads is in engine words.** Detail panels, why chains, headings and choices lost "Care Count", "Universe Grew", "latest at World time 105", "A larger choice is here" and the like, and a test now fails if any comes back.
- Opening a World from Home's cover opened it twice; moving the pointer from one choice straight to the next dropped the preview.

## v0.7.0 (2026-09-25)

**Pocket Universe Worlds created before this release will not open.** Pocket Universe moves to `0.20.0` because a turn now moves the World's clock. Export anything you want to keep before updating; Tiny Society, Future Archaeologist and Micro Company Worlds are unaffected.

- **A new World starts with a picture.** The first screen is three illustrated places to begin (a Mars colony on red dust, a 1987 street at dusk, an ice bridge under the aurora) instead of a form with three lines of text and two cards of instructions.
- **Every World looks like where it is.** A Pack can give a World its own colours: sky, ridges and sun. Pocket Universe gives each of its three places theirs and Tiny Society its harbour; the scene stands on that ground, and Home draws each World's cover in the same colours. Each place is drawn as what it is: a dome for the Mars habitat, a shopfront for the arcade, a bridge for Icebridge, a lighthouse for the harbour, where every place used to be the same green house.
- **A World is called by its name.** A new World is "A new World" until it begins and then takes its place's name ("Ares Pocket Colony", "Maple Street · 1987") in its window and on Home; it used to be "Pocket Universe · Empty World" forever. A World you rename keeps your name; the next turn used to overwrite it. The window no longer shows the file's id beside the name.
- **A World grows on screen.** Every time a World builds something (a water-recovery loop, a tournament bracket at the arcade, a span of the ice bridge) a small shape joins its horizon and stays: domes and masts on Mars, houses and street lamps on Maple Street, igloos and ice trees on Icebridge. After a week a colony looks lived in. Clicking one opens the moment it was built.
- **A World says it keeps going.** Beside its name, every World window says so and says when: "Keeps going without you · next sol in 6 h". Nothing in the app used to mention that a World moves on while it is closed.
- **Home offers only Worlds a person would play.** *Future Archaeologist* and *Micro Company* exercise the engine and read like it ("recover fragments … without exposing the hidden ground truth"); Home no longer offers them to start. Worlds already made with them still open, and `WORLD_MACHINE_DEVELOPER=1` offers them again.
- **The window's title bar keeps up with the page.** After a few turns it could still show the actions of an earlier moment, because it only redrew when something else made it.
- **Time is counted the World's own way.** A Mars colony counts sols, Maple Street nights, Icebridge auroras and the harbour days: the page, History, the activity strip and What if… say "Sol 3" and "Sol 1–5" instead of "Time 30" and "time 10–50".
- **A turn is a day passing.** "Let the first sol unfold" now moves the clock by one sol, exactly as a sol passing while you are away does, so History files each turn under its own sol instead of piling every turn of a session under *The beginning*. Pocket Universe moves to `0.20.0` for it; Worlds from `0.19.0` do not open.
- **Choices speak plainly.** "Create a goal that neither actor can complete alone; future interactions will lean toward trust" is now "Give them something neither can finish alone. From here on they lean toward trusting each other", and no choice asks to "let one more persistent change happen".
- **Branch and What if… appear when they mean something**: once a World has a history to branch, and once it has two choices to compare.
- **The Pack install review shows the Pack's picture.** It was drawn with no size and came out blank in `v0.6.0`.

## v0.6.0 (2026-09-25)

**Worlds created before this release will not open.** Tiny Society moves to `0.3.0` because it now records things it used to leave unrecorded, and Pocket Universe moves to `0.19.0` because what it writes into a World's history is now in plain words. A `.world` file records the Pack version it was created with. Export anything you want to keep before updating; Micro Company Worlds are unaffected.

- **Settings is a setting, not an essay.** World voice is a switch, and where the voice comes from is two tiles you pick between, each with the one fact that matters ("Stays on this Mac", "Each return is sent to your provider"). What is true now is one line with a coloured dot. It used to be five paragraphs around two small unlabeled toggles.
- **Installing a Pack reads like an install sheet.** The Pack's landscape, name and description, then version, what it runs as, a short fingerprint and the file it came from, one line on what trusting it means, and Cancel beside Install & Trust. It used to be a list of "Identity ·", "Format ·" and a full SHA-256 on a yellow background.
- **History tells what happened, not what the engine did.** Each line is the thing that happened, with the face of whoever it happened to ("Jonas started eating into his savings"), instead of "Agent Decision Recorded" or "Work Shift Completed". The everyday round (shifts, bread, each day's tending) folds into one line per moment, "Everyday life · 6 things", that opens on a click, and a quiet stretch reads as one line ("Time 60–80") instead of a column of identical ones.
- **Pocket Universe speaks in its own words.** What a World records no longer says "Legacy cycle 13 is now a durable adaptive pattern", "(13 care / 13 explore)", "Trust is 7; tension is 0", "care cycle 106" or "ridge trace 106". It says "The habitat commons grew stronger through coordinated upkeep and expansion", "Care and exploring have carried it in equal measure" and "Trust between them grew", and where two people stand reads "They trust each other, with some friction". Choices no longer say "durable", "seed" or "one more cycle", and a return no longer counts the routine ("· 7 times", "· 4 updates").

- **You see the World before you read about it.** A World opens on a drawn scene: places as tiles, people as faces, the relationship between them as a line that says what it is (Partners, Rivals), and a halo on whoever the latest news is about. A strip next to the title shows when things happened over the World's life. A crowded World such as Tiny Society's harbour lays itself out so nothing covers anything else.
- **Branches are a picture.** The lineage window, now called Branches, draws every World as a lane on one time axis. Each branch leaves its parent at the moment it split, and the selected World's ancestry lights up. It opens from the badge in a branched World's title bar, which now names the World it came from ("Branched from Ares · Held on") instead of a clipped file id. Home says where a World came from ("Branched from Ares · Held on by choosing 'Let time pass'") instead of listing file ids and "+10".
- **The World moves.** When time passes or a choice lands, what happened eases in, in the order it happened. A place or person in trouble has a slow ring breathing around it. The strip of the World's history grows in. Motion follows the system's Reduce Motion setting.
- **Coming back shows what moved, on the people it moved on.** A World you return to marks each person and place with what changed while you were away: "cash ↓24" under Jonas, "→ repaired" on a boat, coloured by whether it is good news. The values are replayed from the World's own history, not remembered by the app.
- **A choice shows what it changes before you make it.** Each choice lists its consequences as small coloured chips ("↑ Trust", "Sea Finch → repaired", "Against the World's direction"), and pointing at it rings what it would change on the World's scene. A test holds every choice to the consequences it shows.
- **News is coloured by what it means.** Trouble rising is amber, a loss is red, and good news is green: on the faces beside the story, the standing cards, and the places and people on the scene.
- **What if… shows two futures, not two identical cards.** Each future leads with the thing that happened only there ("Something was lost"), draws its World with what differs from the other future picked out, and says how it ends. Where the two split reads as the last moment they share, the first thing that went differently, and what followed, instead of "FIRST RECORDED DIFFERENCE" and "1 supporting record folded".
- **Every window uses the same palette.** What if…, lineage, Settings, About, the Analyst panel and Pack review now take their colours from the same named roles as the World window, so dark mode is designed rather than computed there too.
- **Every World on Home has its own small landscape**, so Worlds can be told apart before reading their names.
- **A World window reads like a page, not a log.** The choice in front of you is the one highlighted panel, beside what happened, each beat with the face of whoever it happened to; how things stand follows. People, places, and a history grouped by moment sit in a sidebar that folds under the page in a narrow window. The World's name appears once, in one title bar with Branch and What if….
- **Choices speak the World's language.** "Choice signal: one full cycle resolves under current rules…" and "Verified by this Event: World direction = Rooted at generation 6" are gone. A choice you made now reads "You chose · Rooted — This World now leans rooted", and why anything happened is still one click away under *Why it happened*.
- **Home lists your Worlds by name, with one Open button each.** What if…, Rename, Export… and Remove are quiet actions under the name; event counts and file ids are gone from the card. Start a new World is a grid led by the World to try first.
- **Home no longer offers "Start your first World" to someone who has one**, no longer shifts under the pointer when a message appears, and names the World you opened.
- **One palette, chosen for both appearances.** Colours, type sizes, weights, and hover states come from one set of named roles, with dark values picked by hand and contrast checked against WCAG AA, instead of a formula inverting light colours.
- **Coming back to a World stops reading like a dashboard.** A return briefing mixed two different things in one list: what happened to somebody, and how much of the routine ran. Measured over fourteen returns to a Tiny Society World, eight of them led with "Harbor Bakery had customers · 40 purchases · 400 revenue" — a counter, presented exactly like news. The two are now marked apart where the World produces them, so a counter can never again be handed to you as the answer to "what happened while I was away?".
- **Tiny Society 0.3.0: running out of money is something you are told about.** Jonas leaves the opening story unemployed with savings to burn, and burning them took twenty periods during which the World recorded nothing at all — his cash fell from 85 towards nothing and every briefing in between said only that the bakery had customers. The World now records the crossings: when he starts spending savings he cannot replace, when he can no longer cover a day, and when he is covering his own days again. Each is recorded once per spell, so none of them becomes another daily counter.
- **A day nobody could pay for no longer passes in silence.** When Jonas could not cover his living costs the simulation simply skipped him — no event, no trace, and a World that appeared to freeze with him at 5 cash forever. That day is now recorded like anything else that happens.
- **The same thing happening every day is told once.** Once Sea Finch is back in the water Jonas sells a catch daily, and a briefing would print three identical lines about it. The most recent stands for the rest; how many there were is what the counters are for.
- **A World stops waiting for you forever.** Measured over twenty returns to a Tiny Society World, sixteen had nothing to report, and from the thirteenth onward the World offered no choice at all — it held out one button, and if nobody pressed it, it held it out for the rest of time. Every offer now has a deadline as well as a default, the way Pocket Universe's choices have since `v0.4.0`. Leo's backing for the boat repair stands for a while and then he puts the money elsewhere. What drifts is exactly as durable as what you choose, and the briefing says which it was: "while nobody was watching".
- **Losing an offer opens a harder question rather than ending the story.** A man with a broken boat and no backing can sell her for far less than the repair would have cost — that is the shape of having not answered — and a man with no boat asks the bakery for work. Whether Mara takes him back is the next thing you can decide, and it drifts to yes, because a small town does not leave a destitute neighbour standing outside. Saying yes is not free: the bakery carries a second daily wage against the same island trade, the till drains, and the payroll chain that has been in this Pack since the beginning closes Harbor Bakery — which is when the reopening choices come back. The same twenty returns now have nine with nothing to report, and a choice on the table at every one of the last seven.
- **A long absence no longer loses the beginning of its own story.** A briefing told the four most recent things and dropped the rest in silence, so a fortnight holding a household budget cut, the demand loss it caused, a payroll shortfall and two closures reported the closures and never mentioned the cut. It now tells up to eight and says how many it left out.
- **A return briefing reads forwards.** Keeping the newest beats is how you choose what to tell; telling them newest-first is how you turn a story back into a log. A window reported "Harbor Bakery closed its doors" above "The bakery could not cover payroll" — the consequence printed above its own cause. It now reads the way it happened: the payroll failed, so the bakery shut, so the school's income went with it.
- **A line filed under somebody says who it is about.** "The bakery could not cover payroll" is recorded against the worker whose wage failed, so it appeared beside Jonas's name while never mentioning him. It now reads "The bakery could not pay Jonas".
- **A boat somebody sold is not still something they own.** Jonas's card read "Owns · Sea Finch" for the rest of the World after she went for scrap.
- **Being out of work is a condition, not a moment.** Asking the bakery for work happened once, on the day the boat sold, so a man who lost the counter job when the bakery closed spent the rest of the World unemployed — with a status that still said he had been taken on. He asks whenever asking makes sense, including after a reopening, which pressing the reopen button now actually reaches.
- **Climbing out of trouble is a higher bar than falling into it.** A counter wage that hovers around a week of living costs would otherwise cross the same line in both directions every few days, and every crossing was reported as news.

## v0.5.2 (2026-09-10)

- **A new app icon.** The first one was a node joined to two smaller nodes, which is the share glyph every platform already uses and said nothing about what this app does. It is now a single stroke that spirals outward from the centre, thin and pale where a World's history begins and broad and warm at the present — the one shape that means "this kept going while you were away".
- **Full screen.** The Window menu had Minimize and Zoom but no **Enter Full Screen**, and ⌃⌘F — which works in every other Mac app — did nothing. AppKit only adds that item for apps whose menus come from a nib, and this app builds its menus in code, so it had to be added by hand.

## v0.5.1 (2026-09-10)

**Every release before this one shipped with no text on screen.** World Machine drew its windows, its cards, its buttons and its borders, and every word inside them was invisible — the app was unusable, and had been since the first release. `gpui_platform`, the crate the app opens its window through, ships with an empty default feature set; without `font-kit` it quietly installs a text system that measures text but draws nothing, logs no error, and never crashes. Enabling that feature is the whole fix. A check now fails the build if any desktop app in this repository asks for a window without also asking to be able to render text.

- **The app has an icon.** The bundle never carried one, so macOS drew the blank generic-application page in the Dock, the Finder and the Cmd-Tab switcher. It is now built from a single source image at every size macOS asks for.
- **Home no longer opens with an error on it.** `v0.5.0` started shipping a World as a bundled Pack that the app also carries compiled into itself. The Host refuses to register one Pack twice, so the install failed, the Pack never became reachable, and Home reported it on every launch. An installed Pack now wins over the copy inside the app.
- **The Create button on Home stays on screen.** The first-run card laid its text out at full width and pushed its own button past the window edge at the size Home opens at.
- The About window no longer says everything stays on your Mac without qualification — the same correction the privacy page took in `v0.5.0`, in the one place a user actually reads it.

## v0.5.0 (2026-09-10)

**Every World you already have still opens.** No World Pack changed the rules its Worlds run under, so nothing saved by `v0.4.0` — or by anything older that still opens — is closed by this release. That is the first time a content release has been able to say so, and it is what the additive-content discipline is for.

- **Your Worlds can write in their own words.** Until now a World told you what happened using sentences written into the app, and there were only so many of them: over twenty week-long returns, the lines describing trouble repeated 82% of the time because each one had exactly three phrasings. Give a World a voice and what it tells you is written about your World instead — the same measurement drops those lines to no repetition at all, and two Worlds grown from the same seed stop sharing their prose.
- **World Machine has a Settings window.** ⌘, opens it, and it is where a World's voice lives: on or off, whether it reaches a model through a program already on your Mac or through an API key, and the key itself. It says in plain words what each choice means. ⌘, used to open About, which is not what that key does anywhere else on macOS; About is still in the menu.
- **A key belongs to you, not to the app.** It is kept in your login keychain rather than in any file World Machine writes, so a backup of your Worlds folder never carries one, and you can see, inspect, or delete it yourself in Keychain Access under "World Machine · World voice".
- **Nothing is worse for having a voice.** A model that is unreachable, slow, refuses, or answers with something unusable leaves a World reading exactly as it does with no voice at all, line by line. A voice can only put an already-recorded fact into words: it cannot decide what happens in a World, so a bad answer costs you a clumsy sentence and never a broken World. Replaying a World never asks a model anything.
- **Tiny Society ships in the app.** It has been advertised in the README since before `v0.2.0` and its second consequence chain shipped in `v0.3.0`, but the packaged app only ever carried Pocket Universe and Micro Company, so nobody who downloaded World Machine could open it. It is now one of the included Worlds on Home, alongside the other two.
- **What leaves your Mac, and what does not.** An API key is the only setting in the app that sends anything anywhere: one request each time you return to a World, carrying what that World has already recorded and nothing else — not your other Worlds, not your library, not your file names, not the log. One request per return, never one per period. A program you choose is between you and that program. Both are off until you switch them on, and the [privacy page](docs/PRIVACY.md) now says all of this rather than claiming everything stays on your Mac without qualification.
- The Packs the app ships now have to agree about who they are. The Pack's own id and version, what the app expects to find, and what the build actually writes into the app are three lists in three places that cannot see each other; a drift between them makes a bundled World refuse to install, and only on a real Mac. A check now fails the build instead.

## v0.4.0 (2026-09-10)

**Worlds created before this release will not open.** Pocket Universe moves to `0.18` because the era engine changes the rules its Worlds run under, and a `.world` file records the Pack version it was created with. Export anything you want to keep before updating; Tiny Society and Micro Company Worlds are unaffected.

- Pocket Universe 0.18: **a World's story no longer ends.** The four chapters were a ladder — measured, a World completed all of them by its thirteenth period and then offered one button that changed nothing for as long as you kept it. They are now the stages of one era, and eras loop: when a succession settles, the successor becomes the keeper of a new era and the World faces a different trouble. No era faces the trouble the one before it just survived, and how an era ended decides what the next one inherits — a legacy handed on unchanged carries over, one let go has to form again.
- Each seed now has a second trouble to face: Ares can lose its air to a dust season as well as its water to the reclaimer, Maple Street can lose the night bus as well as the lease, and Icebridge can empty its fish vault as well as crack a span.
- A third trouble per seed, which is what lets a World's history start to matter: with only two, the never-repeat rule already decided everything. Ares can now also lose contact with the relay, Maple Street can lose its crowd to a highway mall, and Icebridge can lose its ice to an early thaw.
- **How you have been answering changes what comes next.** Two Worlds at the same era facing the same trouble diverge if one has been handing its legacy on and the other rewriting it. A World that has answered the same way several eras running is told so: "3 eras running have handed their habits on unchanged; nobody keeping them now chose them."
- **A World left alone keeps living.** Measured before this: a World seeded and then never answered walked to its eighteenth period and stopped there forever, holding buttons nobody was going to press; one never given its opening choices never got started at all. Every choice now has a deadline as well as a default, so leaving is itself an answer — the World reaches the default on its own, one choice per period. Coming back, the briefing leads with **Decided without you** and says what it settled and why. What it decided is exactly as durable as what you decide; a trouble left unanswered still costs the World its anchor rather than being quietly held for you, and a lost anchor is never rebuilt without you.
- **A week away is now a week of World time.** Background catch-up was capped at seven periods — a day and three quarters — from when a World held a fixed amount of story and running through it unattended was the risk. Eras removed that ceiling, so the cap now says the simpler thing: a World lives through at most a week of its own time while you are away. A day away moves it four periods; a week away moves it a week; a month away still moves it a week, because a return should be readable rather than exhaustive.
- **A long absence reads as the eras it crossed**, not as a list of periods. Coming back to a World that turned over while you were gone now opens with *"2 eras turned — you left during era 1; this is era 3"* and what the current era began on, above everything that happened inside it.
- An era opens on a quiet stretch before its trouble arrives, and says so instead of falling back to first-visit language. A World past its first era says which era it is and what it inherited.

## v0.3.0 (2026-09-08)

**Worlds created before this release will not open.** Pocket Universe moves to `0.17` and Tiny Society to `0.2` because both change the rules their Worlds run under, and a `.world` file records the exact Pack version it was created with. This release ships only the new versions, so a Pocket Universe or Tiny Society World saved by `v0.2.2` or earlier reports that it needs a Pack version this build does not have. Export anything you want to keep before updating; Micro Company Worlds are unaffected.

- Pocket Universe 0.17: chapter four. Once the pressure has resolved, two generations later someone who did not live through the World's beginning steps forward. This chapter has no deadline — the successor waits as long as you leave them waiting, but every generation of waiting deepens habits of their own, so the briefing moves from "New hands" through "Own habits" to "Already theirs". Entrust the legacy unchanged or release it to be rewritten; the answer is durable, and releasing resets the legacy's reinforcement cycles the way recovering a lost anchor does. The same choice reads differently depending on how chapter three ended.
- Tiny Society: a second consequence chain. Reopening the bakery lean leaves Mara working the counter alone. Only the demand that came back — Jonas buying bread again, which is the end of the first chain — is counted, and once the counter has carried that trade and the till holds a wage in reserve, Mara takes Mia on and the job the closure cost the island comes back. A World whose harbour never recovered keeps a one-person bakery for good.
- My Worlds: once you have six or more Worlds, the list gains **Find a World** and an **Order** switch — most recently played, or A to Z. Typing matches a World's name, its World Pack's title, or its file id, and the heading says how many of your Worlds are showing.
- Windows open where you left them. Home and World windows remember their size and position between launches; a window saved on a display you no longer have opens centred instead of off-screen.

## v0.2.2 (2026-09-08)

- My Worlds: **Rename** on any World card gives it the name you type, and clearing the name lists it under its World Pack's title again. Branches no longer all read "Pocket Universe" with only a file id to tell them apart.
- My Worlds: **Remove** takes a World off Home after a second click on the card. Its file moves to a `Removed` folder inside your Worlds folder, so a removal by mistake is a drag back in the Finder.
- A World window is titled by the World's name, and its header shows the name with the file id beside it. A World named on Home is called by that name in its own window, in its save and reload lines, and in the file name Save As suggests.
- One damaged or foreign file in the Worlds folder no longer hides every other World. The Worlds that can be read are listed as usual, and Home names the files it could not read.

## v0.2.1 (2026-09-08)

- Home shows a banner when a newer stable release exists (one request to the GitHub Releases API per launch; `WORLD_MACHINE_NO_UPDATE_CHECK=1` turns it off). Download opens the release page.
- Help → Report a Problem… opens the issue template with the build label and macOS version already filled in.
- Dark mode: every window follows the macOS appearance. The light palette is adapted automatically (backgrounds dark, cards slightly raised, text and accents light) and windows re-render when the system switches.
- Standard Mac behaviour: Cmd-W closes a window, Cmd-M minimizes, Cmd-H hides, a Window menu, Hide Others / Show All in the app menu, and clicking the Dock icon after the last window is closed brings Home back.

## v0.2.0 (2026-09-07)

The "usable" release: install by drag and drop, a World that opens by itself, two buttons to live in it, and a way to report problems. Not yet notarized: the first launch asks once until the Developer ID pipeline in docs/RELEASE_SIGNING.md is switched on.

- Diagnostics: a local log under `~/Library/Logs/World Machine`, an About window with the build label and signing status, and Help menu items to copy diagnostics, show the log, open the install guide, and report a problem. Cmd-Q quits.
- Home: **What if…** on every World card opens the World and runs the comparison immediately (its first two choices, 20 periods); "Change choices…" in the result window opens the full setup.
- Fewer controls: Home's header buttons move to a File menu (Import World, Install World Pack, Refresh); installed-Pack management is folded behind one line; the World window keeps only Branch and What if… as buttons, with Save As, Reload, lineage, comparisons, and the Analyst in a World menu.
- Layout: Home header, World cards, document chrome, and the projection center pane no longer lay out wider than their window.
- Copy: the first-launch path speaks of Worlds being prepared and ready instead of Packs, probes, and registries.
- Tiny Society: every briefing opens with a "Harbor today" state line, so a fresh visit and a return share the same now / changed / can-do shape.
- Install: releases now ship a DMG with an Applications shortcut; no Terminal in the install path. The pipeline signs with a Developer ID, notarizes, and staples as soon as the five secrets in docs/RELEASE_SIGNING.md exist. Help → Check for Updates… opens the Releases page. A one-line Terminal installer remains as an optional extra.
- First launch on a fresh install opens straight into the first Pocket Universe World instead of stopping at a Create card.
- Release: the zip unpacks to a folder with the app and a `Read Me First.txt` explaining the one-time "Open Anyway" step.
- Docs: user-first README, this changelog, known issues, privacy note.

## v0.1.0-pre.5 (2026-09-07)

- Pocket Universe 0.16: chapter three. After a legacy has reinforced itself, a seed-specific pressure rises against the World's anchor, warns, peaks, and can durably cost the anchor; the observer holds or reaches, and a lost anchor can be recovered.

## v0.1.0-pre.4 (2026-09-07)

- Universal build: one zip runs on Apple Silicon and Intel Macs, including the bundled Packs and the analyst host.

## v0.1.0-pre.3 (2026-09-07)

- Included Packs activate on first launch without a review dialog; the review flow remains for user-supplied `.worldpack` files.

## v0.1.0-pre.2 (2026-09-07)

- The experimental World Analyst entry is hidden unless Node and Pi are installed, so a fresh install needs nothing beyond the app.

## v0.1.0-pre.1 (2026-09-07)

- First automated pre-release: a tag or a workflow dispatch builds the app, validates the package, and publishes the zip, SHA-256, manifest, and release notes. Install guide for macOS 14 and 15.
