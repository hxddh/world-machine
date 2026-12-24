# Art direction: a lit paper-and-paint diorama

This is the art bible for World Machine's places. The code is the brush, and these are the rules it paints by. Every rule is meant to be testable, either by a test or by a contact sheet the art director signs off.

## The picture we are making

A small place seen as a diorama: cut paper and gouache on a table, lit by a window. It should feel calm, legible and warm, and it should change because of the player.
- **Reference points:**
  - Townscaper: one continuous, sculpted place.
  - Tiny Glade: paths and walls that grow out of use.
  - Animal Crossing: every object at human scale, beside a person.
  - The dusk and night of our own v0.25: windows that tell you who is home.
- **A screenshot should read in one second as:**
  - a place;
  - where people are;
  - what changed.

## 1. A place, not a catalogue

**A spine.** Each place has one spine running across the lower-middle band, and people stand and walk on it:
- Tiny Society: the quay road along the water.
- Maple Street: the street.
- Ares: the airlock path.
- Icebridge: the ice causeway.

**Clusters.** Works and homes join the spine in clusters, never one by one on a lawn.
- A cluster holds 3–6 things that share a ground patch: cobbles, a garden, a yard, a plaza or packed snow.
- Each cluster has a name in the code (the Harbour Front, the Green, Chapel Hill…), so the story can say "on the Green".
- Clusters join the spine by paths. A path is a soft painted strip, worn lighter where it is walked.

**Ground between clusters** is intended, never leftover lawn: fields with rows, hedgerows, kitchen gardens, drying greens, rock and tussock at the edges. An empty screen-width of plain meadow is a defect.

**A town on its hill (2.0).** A harbour on the water stands on a stone street, not a lawn. Behind it an old town climbs in four terraces, each paler with the air before it, and where the hill dips the sea shows to its horizon. The hill's houses are backdrop: nobody lives in them and nothing is recorded of them. What the World built stands before them, bigger and unveiled.

**The ground is one painted wash.**
- It varies softly in tone, with no tile edges and no visible joins between bands or panels.
- A seam a player can see is a defect.

## 2. Everything stands where it belongs

The siting zones, from water to sky:

| Zone | What may stand there |
|---|---|
| Water line | Pier, jetty, slipway, boathouse, moorings, boats, the lighthouse on the point |
| Quay | Stalls, carts, crates, nets, benches facing the water, lamp posts |
| Lanes | Homes, shops, the pub, the school, gardens |
| Green | Fair, maypole, bandstand, well, fountain, benches facing each other |
| Edges and hill | Windmill, telescope, chapel, orchard, beehives, lookout |
| Back row | Distant silhouettes only |

- **The back row** is the same drawings as the front, smaller, lighter and cooler: atmospheric perspective toward the sky colour. Never use flat blocks or shapes that read as something else (an arch on a hilltop reads as a bridge to nowhere).
- **Water works are never off the water.** No pier on a hill, no jetty in a meadow.
- **The Pocket Universe places** map the same zones onto their own ground:

| Zone | Ares | Maple Street | Icebridge |
|---|---|---|---|
| Water line | crater rim | kerb | floe edge |
| Quay | airlock apron | pavement | the causeway |
| Lanes | habitat ring | houses | igloo rows |
| Green | dome garden | park | ice plaza |
| Edges | ridge | hill | — |

## 3. One scale for everything

Heights are given in **P**, the height of a standing adult resident.

| Thing | Height |
|---|---|
| Child | 0.65 P |
| Bench seat / back | 0.45 / 0.8 P |
| Handcart | 0.7 P |
| Postbox | 0.75 P |
| Well, fountain | 1.0 P |
| Door | 1.15 P |
| Telescope on its tripod | 1.3 P |
| Market stall | 1.3 P |
| Lamp post | 1.8 P |
| Cottage (eaves / ridge) | 1.8 / 2.75 P |
| Shop | 3.0 P |
| Pub | 3.3 P |
| Maypole | 3.5 P |
| Windmill | 5 P |
| Lighthouse | 6 P |
| Rowing boat (hull) | 0.5 P |

- **Distance shrinks things:** the second band is ×0.75, the third ×0.55 and the back row ×0.4 of the front.
- **Footprints follow heights:** a cottage is about 2.2 P wide and a stall about 1.4 P.

## 4. Value, colour and light

**Three value bands.**
- The sky is lightest, the land is mid, the water is darkest.
- People, doors and windows are the darkest accents on the land, so the eye finds them.
- Nothing on the land is lighter than the sky by day, but in a town on its hill, where limewashed walls stand before roofs and not the sky.

**Each place has a palette** of five base colours and two accent hues:
- Tiny Society: sea-green, sand, slate blue, warm stone, harbour-red and lamp-gold.
- Ares: rust, dust, bone, teal and signal-white.
- Maple Street: brick, asphalt, lawn, teal and magenta.
- Icebridge: snow, ice-blue, slate, fish-orange and lantern-gold.

**An accent budget.**
- At most three saturated accent marks per screen-width: flags, the postbox, awnings, a quilt.
- By day the player's designs are shown 15–20% toward the base palette, so they sit in the place. At night they glow in lit windows.

**The key light** comes from the upper left.
- Shadows are cool and always attached: every standing thing has a soft contact shadow (an ellipse, 20–30% opacity, blurred) on the ground beneath it.
- Nothing floats.

**Time is light:**
- **Dawn:** a pink sky and long blue shadows.
- **Noon:** neutral, with short shadows.
- **Dusk:** gold, long warm shadows, the first lamps lit. Over a town on its hill (2.0): violet high up, rose, and apricot at the horizon, with only the windows and lamps gold.
- **Night:** warm windows with silhouettes in them, lamps along the spine, and their reflections broken on the water. Night is our best picture; spend detail there.

**Weather** never greys the whole picture.
- Rain is fine, sparse streaks, plus darker wet ground near the water.
- Snow settles on roofs.

## 5. Paper and paint

- Outlines wobble slightly and fills sit a little off their line, as built in v0.25. Keep it subtle: the wobble must never read as a mistake.
- One paper grain lies over everything, at one scale.
- Edges are soft where paint meets paint and crisp where paper is cut (roofs, signs).
- No gradient banding, and no pure black or pure white anywhere.

## 6. Composing each screen

The camera has two framings (v0.30 S1c):
- **At rest**, the World window's own view and its first screen: far enough back that the place is the picture: a grown-up on the quay stands about 80 px tall (68–92 px), a tenth of the window. It frames the hill or the horizon with a little sky, the street, the people's line at no lower than 0.72 of the window (above the card's band) and the water's edge. Until 2.0 people stood 140 px tall, and neither sky nor sea was ever in the frame.
- **The overview**, one scroll out: the whole window's width of the place, as every screen was before v0.30. The sky rule below applies to it, and to the postcard, the strip and the key art.

Each overview screen is composed from front to back:
1. **A foreground framing strip** at the bottom of the land band: grass tufts, a fence, flowers, the quay edge.
2. **One focal cluster** near a third line.
3. **Mid-ground clusters**, smaller.
4. **The back row.**
5. **Sky,** at least 25% of the frame.

A screen at rest keeps 1–3 of these: the framing strip, the focal cluster whole (its building whole in the frame), and a mid-ground cluster where there is room.

**People:**
- People are drawn on one jointed rig (`crates/world-gpui/src/rig.rs`, 2.0): about five heads tall, an ink edge round each shape, cloth a shade quieter than its Pack's colour, the side away from the light in shade. A Pack draws only what is someone's own (hair, hat, beard, apron) over `person_base`. In 2.0 the eight main residents are to be redrawn by an illustrator.
- People gather in twos and threes, facing each other, on the spine, porches and benches.
- Never more than three people stand in a row at rest (four on the overview).
- At rest, people stand at three or four depths, and are turned every way a body turns: to the camera, three-quarter, in profile and from behind. Most pairs are not both facing the camera.
- Someone is always in view on the first screen; by day, at least six where six are out of doors; of an evening (7 to 9 pm), at least six by lamplight where six are not abed, gathered in front of the pub or the hall, or round a lamp (v0.30 S1c round 2). At noon the Packs' bar (no stretch over 60% of the town) caps a small town's first screen.
- Four or more gathered at a hub stand in a ring open to the viewer: an arc whose ends are a step nearer and whose back is well behind the line, and from five one more in front, seen from behind, in a gap of the arc. Whoever speaks first stands at the back in the middle; if they stay at what they work at, the ring forms in front of them (v0.30 S1d).
- In a gathering one talks at a time with a hand up and the rest listen; pairs face each other and stand a little apart in depth; every second pair of four or more sits down to talk. Nobody stands on or in a thing: a keeper stands behind a counter only, and beside anything else kept as a stall.

**Overlays:**
- A card never covers the person it speaks for.
- Name labels appear on hover, or for the person speaking; they never stack.
- Nothing is labelled before it is painted.

## 7. What the player did is visible

- A build shows scaffolding within a second of the answer, and the work appears on its own site, never on top of an existing building.
- A story that happens leaves a mark: a burnt chimney patched, bunting after a party, a new boat after a launch, a closed shutter after a quarrel. Marks last days, not forever.
- The first screen changes often in the first two weeks: something new on at least 8 of the first 14 days.

## 8. Key art

The key art is rendered by the engine itself, from a fixed seed, at 3840×2160.
- **Scene:** the harbour at dusk in its second year.
- **Composition:**
  - the lighthouse on the point on the right third;
  - the quay curving in from the lower left;
  - the pub lit, bunting across the lane, two boats, the first lamps lit;
  - a group of three residents talking on the quay;
  - clear sky in the upper left for the title.
- **Pocket Universe** gets a key art per place, from the same rules.

## Sign-off

Each release that changes the look ships a contact sheet: 12 frames covering each place at noon, dusk and night, day 1 and year three, and the first screen. The art director checks every rule above against it.

From v0.29 the sheet comes from scripted free play, not frames chosen by the team:
- it covers day 1's first 90 seconds, days 5, 13 in rain and 21 at dusk, a return film, Find, Esc, each Pocket Universe place opening, and Chinese and Japanese;
- it includes frames 0.3, 1.0 and 2.5 s after every camera move, not only settled ones;
- the harness picks at least a third of the frames at random;
- every store-page shot must match the frame the player sees at that moment.
- every frame judged comes from binaries built from the commit being signed, and the art director checks that before judging (added in v0.29, when the team's binaries in three of four rounds were not all built from their commit).

(The v0.28 sign-off below was given on settled, harness-picked frames, and was withdrawn in the [v0.28 review](archive/REVIEW_v0.28.md#what-the-art-director-found).)

## v0.27 sign-off

Signed off by the art director on 2026-10-07 after three rounds.
- Key art: [harbour](art/v0.27-keyart-harbour.jpg), [Ares](art/v0.27-keyart-ares.jpg), [Maple Street](art/v0.27-keyart-maple.jpg), [Icebridge](art/v0.27-keyart-icebridge.jpg). Re-render at 3840×2160 with `cargo run -p world-gpui --example key_art -- <dir>`.
- [Contact sheet](art/v0.27-contact-sheet.jpg): the harbour on day 1 and in year three, each at noon, dusk and night; the three Pocket Universe places at noon and at night.
- Accepted deviations:
  - The Point is the east end of the stage, so in the harbour key art the lighthouse sits at about 0.76 of the width. That is inside the right third, not on the line.
  - In year three, three residents by the lifeboat station overlap its front and read as standing on it. Fix in v0.28.

## v0.28 sign-off

Signed off by the art director on 2026-10-08 after three rounds, on real-window screenshots from a release build (`scripts/release-shots.sh`). **Withdrawn on review** (2026-10-08): in free play the rough stand-in stays on the subject of a moment for about 2.5 s, each Pocket Universe place opens on the harbour's meadow, and the lighthouse's shadow box is still there; see the [v0.28 review](archive/REVIEW_v0.28.md#what-the-art-director-found).
- [Contact sheet](art/v0.28-contact-sheet.jpg): the harbour on day 1, in year two and zoomed in at year three, at dusk and at night; Ares at noon and night; Maple Street at noon, dusk and night; Icebridge at noon and night. The v0.27 key art stands.
- Round 1 was not signed off: fog in the first one to two seconds, Maple Street empty at night, a home cut at the edge on day 1, and people overlapping the quay's buildings in year two. Round 2 fixed all four. Round 3 fixed a regression round 2 showed: a hard-edged dark slab at the lighthouse's base and under the Anchor Pub, where the rough painting showed through a fading sharp picture and shadows were drawn twice during a look change. Tests now hold that the rough never shows where a sharp picture is, and that a look change never darkens a frame.
- Accepted deviations, to fix in v0.29:
  - Each Pocket Universe place opens on its one keeper beside a whole building; the four-residents rule is waived there, since the places start with one keeper.
  - The year-two first screen cuts a building at its left edge.
  - A speech bubble can leave one short word alone on a line ("the"); the bubble's width should be balanced.
  - During the welcome the buildings read slightly softer than on day 1, though they are drawn 1:1. Cause not found.
  - The frame bar (8 ms in 10 of 10 runs) is not met locally; this is a measurement, not a look, but a hitch on a pan is seen.

## v0.29 sign-off

Signed off by the art director on 2026-10-09 after four rounds of scripted free play, on frames captured from the director's own release build of each commit. Final at `8b0e994`: **Tiny Society, Ares, Maple Street and Icebridge YES with deviations**, no blockers.
- **Round 1:** Maple Street YES with deviations; the harbour, Ares and Icebridge NO. The return film's camera never moved in Chinese and Japanese, Find landed on the rough with its card off the window, cards covered speakers, dusk was not gold, people stood in rows, and the three Pocket Universe places were one template.
- **Round 2** (`ca532e3`): Maple Street YES with deviations; the harbour, Ares and Icebridge NO. The return film dropped beats in 3 of 4 runs, scaffolding stood on other buildings, Find's card opened before Leo was on screen, Ares had a hard-edged glow box at night and a garden cut at the edge, and Icebridge's noon did not read as water and ice.
- **Round 3** (`f76389d`): the harbour, Ares and Maple Street YES with deviations; Icebridge NO. Its noon had lost the nests, and its night, on the Protect list, cut the nest and the bridge at the edges.
- **Round 4** (`8b0e994`): Icebridge holds its nests, vault, plaza, bridge and keeper whole at noon, dusk and night on one framing, its lead reads as dark water, and nothing on the Protect list regressed.
- **The rule added:** every sign-off capture comes from binaries built from the signed commit. In round 4 the team's desktop binary predated their commit, so the director judged nothing from their frames and captured everything again; in rounds 2 and 3, too, some of the team's binaries were not built from the commit.
- The 19 accepted deviations are listed in [KNOWN_ISSUES](KNOWN_ISSUES.md#the-look-accepted-v029-deviations): the harbour's flat dusk sky and grey-green water, the milky veil at noon, rough painting mid-glide on long pans, cards clipping people beside the speaker, people overlapping in groups, the Pocket Universe template of lamps in a row and two roped plots, Maple Street's noon haze, Ares's rust-lit night land, the first-day "Make something" offer, and Icebridge's bubble over the bridge, tight left margin and pale arch at night, among others.
- **Protect (updated):**
  - **Places and pictures:** the day-21 cluster; Maple Street at night; Ares's night windows and its soft glow; Icebridge at dusk; Icebridge at noon and night as round 4 has them, one framing with nests, vault, plaza, bridge and keeper whole and the lead as dark water with lamps on its lip; the lighthouse on its rocks; deep-blue harbour water, the paper grain and the edge-tab portrait bubbles.
  - **Cards and film:** docked cards beside groups, and distinct keeper lines per place; the return film with the camera first, words on landing, and words at once when the subject is already in view; the Find card waiting for the landing.
  - **Siting and framing:** scaffolds on clear sites, on the quay edge and never in the water; no unpainted joining slabs; Ares and Icebridge on a single framing at every hour, held by `the_ice_place_opens_on_its_nests_and_its_bridge_at_every_hour`, which must stay.
  - **Releases:** every sign-off capture from binaries built from the signed commit.
- Not signed: the demo build on its own (its ending was judged only in round 1), and the store shots, which are still v0.28's and do not yet match frames players see.

## v0.30 sign-offs

v0.30 was judged slice by slice, each slice merged on the art director's YES, rather than in one free-play round at the end. Every verdict was given on frames from a release build under Xvfb, not on the real Mac or PC the owner's answer 3 asked for. The verdicts do not record whether each frame came from a binary built from the commit judged, as the v0.29 rule asks.
- **S0, the spike:** yes at noon and dusk and no at night in round 1. Yes at noon, dusk and night in round 2.
- **S1a:** NO in round 1, because the stone landing swallowed people. YES in round 2.
- **S2d:** NO in rounds 1 and 2: the keeper stood in front of the counter, and people stood on a building and on the pool's rail. YES in round 3.
- **S3c and S3d, the scenes:** NO in rounds 1 and 2. YES in round 3 (`72d11d2`), when all seven kinds passed the director's stranger test (arrival, quarrel, festival, build, birth, farewell and storm).
- **S1c, the camera at rest:** NO in round 1. The first screen was empty, people stood in rows and inside props, there was no night at 21:00, and a pale ghost sat by the clock post. YES in round 2 (`050560c`): 6–10 people in every rest frame, night at 21:00, and harbour day 1,082 at 19:00 and 21:00 the first frames that feel lived in.
- **S1d, the ring, the roofline, kerbs and the pier:** NO in round 1. The speaker's name landed on listeners, and the raised camera cut back-row people at the top edge. YES in round 2, with no regressions. Round 3's changes, from the code review, came after the YES. Its frames were captured, but no verdict on them is recorded.
- **S4, one day a day:** NO in rounds 1 and 2, on copy only. In round 1 the title bar said "Keeps going without you", the Home badge said "1 day has passed", the labels said "Today's question" and "Tended overnight", and the asleep note was low contrast. In round 2 Home still promised a World that lives while you are away, the letter said "news" twice, and the title bar said "Asleep" before Goodnight. YES in round 3, on frames and on the docs at `ef22713`. Rounds 4 to 6 came after the YES: a held hour per window, the wake at midnight, Save As and import, and the morning in the reader's language. Their pictures (`r6`, the morning in Chinese and Japanese) have no recorded verdict.
- **The leftovers** are in [KNOWN_ISSUES](KNOWN_ISSUES.md#the-look-v030-leftovers).
- **Protect (added):**
  - the asleep World at 23:00, lit windows with figures in them on dark water, which the director called the best new frame;
  - the morning card, four labelled parts and one button;
  - rings at rest, open to the viewer, with the in-front figure seen from behind;
  - harbour day 1,082 at 19:00 and 21:00 at rest;
  - the seven scenes as round 3 of S3 has them;
  - the roofline over the quay at rest, with nobody cut by the top edge.
- **Retired by the owner's answer 2:** the return film after time away, which was on v0.29's Protect list, gives way to the morning in the full app. It still plays in the demo, now as scenes.
- **Not signed:** any frame on a real device, the demo on its own, and the store shots, which are still v0.28's.
