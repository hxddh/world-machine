# Runtime overview

What the workspace implements today, one boundary at a time. This is the developer-facing companion to [ARCHITECTURE.md](../ARCHITECTURE.md); the user-facing summary lives in the [README](../README.md).

The repository implements:

`Entity / Relation -> Action -> Event -> State -> Scheduler / Behavior / Agent -> Replay -> Projection`

The renderer boundary is explicit:

`World -> ProjectionSnapshot -> GPUI`

- `world-projection` defines headless Collection / Timeline / Inspector / Semantic Canvas read models.
- World Packs produce their own projection data without introducing domain concepts into the renderer.
- `world-gpui` consumes only projection models; it does not own World truth and does not depend on `world-core` or a specific Pack.
- The generic GPUI renderer treats Briefing + Commands as the current focus: the next available continuation/choice appears before Canvas and Inspector, while `Explore the world` keeps the semantic state inspectable underneath.
- Projection layout uses three independent vertical scroll regions for Collection, Focus/Explore, and Timeline, so long worlds remain inspectable without moving the fixed World header or hiding current actions.
- Projection selection defaults to semantic Collection entities and preserves explicit user selection across snapshot updates when it remains valid; Timeline events become the fallback or an explicit investigation path rather than an automatic post-command focus.
- Empty/unseeded Worlds render as a focus-only Briefing/Commands surface: empty Collection, Timeline, Canvas, and Inspector chrome stay hidden until the Pack exposes semantic content.
- `world-machine-desktop` hosts durable `.world` documents, external Pack installation, durable activation probing, and generic World creation.
- Tiny Society and Pocket Universe exercise the same public Host/Pack boundaries.
- **Tiny Society runs inside the app** (`world-builtins`, since v1.0.0): a turn is a function call, no bundle of it is shipped (since v1.1.0), and Home features it for New with no Pack to install or probe.
- The app bundle carries **Pocket Universe** as an **included external Pack**: on first launch Home installs it through the same content-pin, durable-probe, and activation path as any other Pack, without a review dialog, because the bundle is one code-signed unit. Its Worlds open; New no longer offers it. User-supplied `.worldpack` files still require an explicit Review & Install action before any Pack code runs.
- Pocket Universe 0.10 turns its opening generations into a guided first story: observe the first cycle, notice the central relationship forming, then choose whether to steer it or leave the World alone. Larger interventions are presented as optional branches rather than required progress.
- Pocket Universe 0.18 replaces the chapter ladder with an era engine. The four chapters are the stages of one era, driven in order by `era::resolve_period` rather than by each chapter calling the next, and a settled succession begins the next era instead of ending the World. Each seed has a pool of troubles; the next era's is chosen by a deterministic function of the era number, how many times the World has let its legacy be rewritten, and the trouble just survived — never a random draw, so replay stays exact and two Worlds with the same history face the same era. An era that inherits a released legacy starts with `legacy = forming`; one that inherits an entrusted legacy carries it. A new era opens on `CALM_GENERATIONS` of quiet before its trouble can rise. With two troubles per seed the no-repeat rule fully determines the sequence, so the history term only starts to matter when a seed has three.
- Tiny Society 0.2 adds a second consequence chain, on employment rather than trust. A lean reopening puts Mara alone behind an owner-run counter; only bread bought by a Jonas whose local spending has resumed is counted, so the counter measures recovered demand rather than the island's baseline trade. Once that trade passes a threshold and the bakery's till holds a wage in reserve, Mara hires Mia, durably restoring the job the closure cost. A World whose harbour never recovered keeps a one-person counter.
- Pocket Universe 0.17 adds a fourth chapter. Once the pressure has resolved any way at all, two generations later someone who did not live through the World's beginning steps forward. This chapter has no deadline: the successor waits as long as the observer leaves them waiting, but every generation of waiting deepens habits of their own, so the briefing moves from "New hands" to "Own habits" to "Already theirs". The observer entrusts the legacy unchanged or releases it to be rewritten, recorded durably as continued or renewed; releasing resets the legacy's reinforcement cycles the way chapter three's recovery does. Chapter four never writes the anchor's status, so a World that lost its anchor keeps saying so after somebody inherits it.
- Pocket Universe 0.16 adds a third chapter. Once a World's legacy has reinforced itself, a seed-specific pressure rises against the World's anchor (the reclaimer, the arcade lease, the bridge span), warns for two generations, peaks, and after three more generations durably costs the anchor. The observer can hold with what the World has or reach beyond it; the answer is recorded as aligned or strained against the World's direction. A lost anchor can be recovered, at the cost of the legacy's reinforcement cycles.
- Portable `.worldpack` files are registered as a native macOS file type. Double-clicking a Pack, using Open With, or opening it through the app routes the file into the same static review surface; the open event itself never installs or executes Pack code.
- After a newly installed Pack passes the durable probe and becomes active, Home offers an explicit `Create <World>` handoff. The probe still does not create a user World automatically; the CTA is ephemeral and only remains valid while that exact Pack version is enabled, active, content-valid, and registered.
- Pi remains an optional out-of-process `world-pi-rpc` AgentRuntime adapter.
